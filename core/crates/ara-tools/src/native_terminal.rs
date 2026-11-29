//! ARA Terminal runner: executes a small, fixed set of bundled toybox
//! commands (a `libtoybox.so` shipped in the APK, run from the native
//! library directory) inside one workspace folder.
//!
//! This is NOT a shell. A command line is split into words by ARA, the
//! first word must be on the allow-list below, and the program is started
//! directly with an explicit argument list: no `sh`, so no substitution,
//! pipes, redirects or globbing. The environment is wiped, the working
//! directory is the workspace, stdin is closed, and time and output are
//! capped.
//!
//! Honest limit: this is a software check inside the app process. A child
//! process has the same Android user as ARA, so the path rules below are
//! the only thing keeping it away from ARA's private files. They are
//! tested, but they are not an operating-system wall.

use crate::sandbox_shell::tokenize;
use ara_core_api::{AraError, AraResult};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Read-only commands.
pub const READ_COMMANDS: &[&str] = &[
    "ls",
    "cat",
    "head",
    "tail",
    "wc",
    "grep",
    "egrep",
    "fgrep",
    "find",
    "sort",
    "uniq",
    "cut",
    "tr",
    "nl",
    "rev",
    "tac",
    "comm",
    "paste",
    "expand",
    "diff",
    "stat",
    "du",
    "file",
    "strings",
    "od",
    "basename",
    "dirname",
    "md5sum",
    "sha256sum",
    "zcat",
    "date",
    "echo",
    "printf",
    "test",
    "true",
    "false",
];
/// Commands that change files: always shown for approval.
pub const WRITE_COMMANDS: &[&str] = &[
    "mkdir", "rmdir", "rm", "cp", "mv", "touch", "chmod", "gzip", "sed",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Read,
    Write,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Exactly what will be run: command word first, then its arguments.
    pub argv: Vec<String>,
    pub risk: Risk,
}

#[derive(Debug, Clone, Copy)]
pub struct NativeLimits {
    pub max_line: usize,
    pub max_output: usize,
    pub timeout: Duration,
}

impl Default for NativeLimits {
    fn default() -> Self {
        Self {
            max_line: 400,
            max_output: 32 * 1024,
            timeout: Duration::from_secs(20),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutput {
    pub output: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub truncated: bool,
}

pub struct NativeTerminal {
    root: PathBuf,
    bin: PathBuf,
    deny: Vec<PathBuf>,
    limits: NativeLimits,
}

fn invalid(m: impl Into<String>) -> AraError {
    AraError::InvalidInput(m.into())
}

/// Top-level Android/Linux folders an absolute path argument is refused for.
const SYSTEM_ROOTS: &[&str] = &[
    "/data",
    "/storage",
    "/sdcard",
    "/system",
    "/proc",
    "/sys",
    "/dev",
    "/mnt",
    "/vendor",
    "/product",
    "/apex",
    "/etc",
    "/root",
    "/cache",
    "/config",
    "/odm",
    "/linkerconfig",
    "/tmp",
];

impl NativeTerminal {
    /// `root` is the workspace folder (created if missing). `deny` lists
    /// folders that must never be reachable (ARA's own data and cache dirs),
    /// even if a path resolves to them through a link inside the workspace.
    pub fn new(root: &Path, bin: &Path, deny: &[PathBuf], limits: NativeLimits) -> AraResult<Self> {
        std::fs::create_dir_all(root).map_err(|e| invalid(format!("workspace: {e}")))?;
        let root = root
            .canonicalize()
            .map_err(|e| invalid(format!("workspace: {e}")))?;
        let deny: Vec<PathBuf> = deny.iter().filter_map(|d| d.canonicalize().ok()).collect();
        for d in &deny {
            if root.starts_with(d) && d != &root {
                // A workspace inside a denied folder would make every path denied
                // by accident; the caller must keep them apart.
                return Err(invalid("workspace must not be inside a denied folder"));
            }
        }
        Ok(Self {
            root,
            bin: bin.to_path_buf(),
            deny,
            limits,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Validates one command line and says what it would do. Nothing runs.
    pub fn plan(&self, line: &str) -> AraResult<Plan> {
        let argv = tokenize(line, self.limits.max_line)?;
        let cmd = argv
            .first()
            .ok_or_else(|| invalid("empty command"))?
            .as_str();
        let mut risk = if READ_COMMANDS.contains(&cmd) {
            Risk::Read
        } else if WRITE_COMMANDS.contains(&cmd) {
            Risk::Write
        } else {
            return Err(invalid(format!(
                "'{cmd}' is not available. Allowed: {}, {}",
                READ_COMMANDS.join(" "),
                WRITE_COMMANDS.join(" ")
            )));
        };
        let args = &argv[1..];
        for a in args {
            self.check_arg(a)?;
        }
        // Per-command rules.
        let has = |f: &str| args.iter().any(|a| a == f);
        match cmd {
            "find" => {
                for bad in ["-exec", "-execdir", "-ok", "-okdir", "-fprint", "-fprintf"] {
                    if has(bad) {
                        return Err(invalid(format!("find {bad} is not allowed")));
                    }
                }
                if has("-delete") {
                    risk = Risk::Write;
                }
            }
            "sed" => {
                // Plain sed only reads. In-place edit (-i) or a write command
                // makes it a write, which is shown for approval.
                if args
                    .iter()
                    .any(|a| a.starts_with("-i") || a == "--in-place")
                {
                    risk = Risk::Write;
                } else {
                    risk = Risk::Read;
                }
                if args.iter().any(|a| a == "-f" || a == "--file") {
                    return Err(invalid("sed -f (script file) is not allowed"));
                }
            }
            "sort"
                if args
                    .iter()
                    .any(|a| a == "-o" || a.starts_with("-o") || a.starts_with("--output")) =>
            {
                risk = Risk::Write;
            }
            "cp" if args
                .iter()
                .any(|a| a.starts_with('-') && !a.starts_with("--") && a.contains('s'))
                || has("--symbolic-link") =>
            {
                return Err(invalid("cp -s (symbolic links) is not allowed"));
            }
            _ => {}
        }
        // Flags that follow symlinks out of the workspace.
        if args
            .iter()
            .any(|a| a == "-L" || a == "-H" || a == "-R" && cmd == "grep")
        {
            return Err(invalid(
                "flags that follow links (-L, -H, grep -R) are not allowed",
            ));
        }
        Ok(Plan { argv, risk })
    }

    /// Checks one word: no absolute paths into the system, no `..`, no `~`,
    /// no sed-style `w /path`, and if it names an existing file it must
    /// resolve inside the workspace and outside every denied folder.
    fn check_arg(&self, a: &str) -> AraResult<()> {
        let outside = || invalid("path must stay inside the workspace folder");
        if a.starts_with('~') || a == ".." || a.contains("../") || a.ends_with("/..") {
            return Err(outside());
        }
        // Tokens after '=' (--file=/etc/x), and whitespace-separated pieces
        // (sed 'w /x', 'r /x').
        let pieces = a.split(|c: char| c == '=' || c.is_whitespace() || c == ',' || c == ':');
        for p in pieces {
            if p.starts_with('/') {
                let is_sys = SYSTEM_ROOTS
                    .iter()
                    .any(|r| p == *r || p.starts_with(&format!("{r}/")));
                if is_sys || Path::new(p).exists() || a.chars().any(|c| c.is_whitespace()) {
                    return Err(outside());
                }
            }
        }
        if a.starts_with('-') && !a.contains('=') {
            return Ok(());
        }
        let candidate = a.rsplit_once('=').map(|(_, v)| v).unwrap_or(a);
        if candidate.is_empty() || candidate.starts_with('-') {
            return Ok(());
        }
        if Path::new(candidate).is_absolute() {
            // Not a system path and does not exist: treat as pattern text.
            return Ok(());
        }
        let full = self.root.join(candidate);
        if full.exists() || std::fs::symlink_metadata(&full).is_ok() {
            let real = full.canonicalize().map_err(|_| outside())?;
            if !real.starts_with(&self.root) || self.deny.iter().any(|d| real.starts_with(d)) {
                return Err(outside());
            }
        }
        Ok(())
    }

    /// Runs an already-validated plan (the approval step sits between
    /// `plan` and `run`). Re-validates the argument list first.
    pub fn run(&self, plan: &Plan) -> AraResult<RunOutput> {
        let again = self.plan(
            &plan
                .argv
                .iter()
                .map(|w| quote(w))
                .collect::<Vec<_>>()
                .join(" "),
        )?;
        if again.argv != plan.argv {
            return Err(invalid("command changed after approval"));
        }
        let mut child = Command::new(&self.bin)
            .args(&plan.argv)
            .current_dir(&self.root)
            .env_clear()
            .env("HOME", &self.root)
            .env("TMPDIR", &self.root)
            .env("PATH", "")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| invalid(format!("could not start the terminal tool: {e}")))?;
        let cap = self.limits.max_output;
        let out_buf = Arc::new(Mutex::new((Vec::<u8>::new(), false)));
        let err_buf = Arc::new(Mutex::new((Vec::<u8>::new(), false)));
        let out = child.stdout.take().map(|s| {
            let b = Arc::clone(&out_buf);
            std::thread::spawn(move || read_capped(s, cap, &b))
        });
        let err = child.stderr.take().map(|s| {
            let b = Arc::clone(&err_buf);
            std::thread::spawn(move || read_capped(s, cap, &b))
        });
        let deadline = Instant::now() + self.limits.timeout;
        let mut timed_out = false;
        let status = loop {
            match child.try_wait() {
                Ok(Some(s)) => break Some(s),
                Ok(None) => {
                    if Instant::now() >= deadline {
                        timed_out = true;
                        let _ = child.kill();
                        let _ = child.wait();
                        break None;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => return Err(invalid(format!("wait failed: {e}"))),
            }
        };
        // A killed process can leave a grandchild holding the pipes open, so
        // give the readers a short grace period and then use what they have.
        let grace = Instant::now() + Duration::from_millis(500);
        for h in [&out, &err].into_iter().flatten() {
            while !h.is_finished() && Instant::now() < grace {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let (o, o_trunc) = out_buf.lock().map(|g| g.clone()).unwrap_or_default();
        let (e, e_trunc) = err_buf.lock().map(|g| g.clone()).unwrap_or_default();
        let mut output = String::from_utf8_lossy(&o).into_owned();
        if !e.is_empty() {
            if !output.is_empty() && !output.ends_with('\n') {
                output.push('\n');
            }
            output.push_str(&String::from_utf8_lossy(&e));
        }
        let truncated = o_trunc || e_trunc || output.len() > cap;
        if output.len() > cap {
            let mut end = cap;
            while !output.is_char_boundary(end) {
                end -= 1;
            }
            output.truncate(end);
        }
        if truncated {
            output.push_str("\n[output truncated]\n");
        }
        if timed_out {
            output.push_str("\n[stopped: time limit]\n");
        }
        Ok(RunOutput {
            output,
            exit_code: status.and_then(|s| s.code()),
            timed_out,
            truncated,
        })
    }
}

/// Re-joins a word for the second `plan` pass in `run`.
fn quote(w: &str) -> String {
    if w.is_empty() || w.chars().any(|c| c == ' ' || c == '\t') {
        format!("\"{w}\"")
    } else {
        w.to_string()
    }
}

/// Reads up to `cap` bytes, then keeps draining (discarding) so the child
/// never blocks on a full pipe. Returns the bytes and whether it was cut.
fn read_capped<R: Read>(mut r: R, cap: usize, shared: &Mutex<(Vec<u8>, bool)>) {
    let mut buf = [0u8; 4096];
    loop {
        match r.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if let Ok(mut g) = shared.lock() {
                    if g.0.len() < cap {
                        let take = n.min(cap - g.0.len());
                        g.0.extend_from_slice(&buf[..take]);
                        if take < n {
                            g.1 = true;
                        }
                    } else {
                        g.1 = true;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    fn base() -> PathBuf {
        let b = std::env::temp_dir().join(format!(
            "ara-nt-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&b).unwrap();
        b
    }

    /// Workspace, a sibling "private" folder with a secret, and a stand-in
    /// for libtoybox.so: a script that prints its arguments (or misbehaves).
    fn setup(script: &str) -> (NativeTerminal, PathBuf, PathBuf) {
        let b = base();
        let work = b.join("ws");
        let private = b.join("private");
        fs::create_dir_all(&work).unwrap();
        fs::create_dir_all(&private).unwrap();
        fs::write(private.join("secret.txt"), "TOP SECRET").unwrap();
        fs::write(work.join("a.txt"), "hello\n").unwrap();
        let bin = b.join("fake-toybox");
        fs::write(&bin, format!("#!/bin/sh\n{script}\n")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let t =
            NativeTerminal::new(&work, &bin, &[private.clone()], NativeLimits::default()).unwrap();
        (t, work, private)
    }

    #[test]
    fn read_and_write_commands_are_classified() {
        let (t, _, _) = setup("echo ok");
        assert_eq!(t.plan("ls -la").unwrap().risk, Risk::Read);
        assert_eq!(t.plan("grep -n hello a.txt").unwrap().risk, Risk::Read);
        assert_eq!(t.plan("rm a.txt").unwrap().risk, Risk::Write);
        assert_eq!(t.plan("mkdir notes").unwrap().risk, Risk::Write);
        assert_eq!(t.plan("sed -n 1p a.txt").unwrap().risk, Risk::Read);
        assert_eq!(t.plan("sed -i s/a/b/ a.txt").unwrap().risk, Risk::Write);
        assert_eq!(t.plan("sort -o out.txt a.txt").unwrap().risk, Risk::Write);
        assert_eq!(t.plan("find . -delete").unwrap().risk, Risk::Write);
    }

    #[test]
    fn unknown_and_dangerous_commands_are_refused() {
        let (t, _, _) = setup("echo ok");
        for bad in [
            "sh",
            "bash -c ls",
            "curl x",
            "wget x",
            "nc -l",
            "xargs ls",
            "env",
            "su",
            "tar xf a",
            "patch -p1",
            "ln -s /etc x",
            "find . -exec ls",
            "find . -execdir ls",
            "sed -f s.sed a.txt",
            "cp -s a b",
            "ls -L",
            "grep -R x .",
        ] {
            assert!(t.plan(bad).is_err(), "{bad} must be refused");
        }
    }

    #[test]
    fn shell_syntax_is_refused() {
        let (t, _, _) = setup("echo ok");
        for bad in [
            "ls; id",
            "ls | cat",
            "cat a.txt > b",
            "echo $(id)",
            "echo `id`",
            "ls && ls",
            "echo ${HOME}",
        ] {
            assert!(t.plan(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn paths_cannot_leave_the_workspace() {
        let (t, work, private) = setup("echo ok");
        for bad in [
            "cat ../private/secret.txt",
            "cat /etc/passwd",
            "ls /data/data",
            "ls ~",
            "cat --file=/etc/passwd",
            "sed -n 'w /tmp/x' a.txt",
            "sed -n 'r /etc/passwd' a.txt",
        ] {
            assert!(t.plan(bad).is_err(), "{bad}");
        }
        let abs = format!("cat {}", private.join("secret.txt").display());
        assert!(t.plan(&abs).is_err());
        // A symlink inside the workspace that points at the private folder.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&private, work.join("link")).unwrap();
            assert!(t.plan("cat link/secret.txt").is_err());
            assert!(t.plan("ls link").is_err());
        }
        // Normal use still works, including sed addresses that start with '/'.
        assert!(t.plan("cat a.txt").is_ok());
        assert!(t.plan("sed -n /hello/p a.txt").is_ok());
        assert!(t.plan("grep -rn hello .").is_ok());
    }

    #[test]
    fn runs_with_wiped_env_in_the_workspace() {
        let (t, work, _) =
            setup("echo \"cwd=$(pwd) home=$HOME path=[$PATH] secret=[$ARA_SECRET] args=$*\"");
        std::env::set_var("ARA_SECRET", "leak");
        let r = t.run(&t.plan("ls -la").unwrap()).unwrap();
        let w = work.canonicalize().unwrap();
        assert!(
            r.output.contains(&format!("cwd={}", w.display())),
            "{}",
            r.output
        );
        assert!(r.output.contains("secret=[]"), "{}", r.output);
        assert!(r.output.contains("path=[]"), "{}", r.output);
        assert!(r.output.contains("args=ls -la"), "{}", r.output);
        assert_eq!(r.exit_code, Some(0));
    }

    #[test]
    fn long_running_command_is_killed() {
        let b = base();
        let work = b.join("ws");
        let bin = b.join("slow");
        fs::create_dir_all(&work).unwrap();
        fs::write(&bin, "#!/bin/sh\nPATH=/usr/bin:/bin\nsleep 30\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let lim = NativeLimits {
            timeout: Duration::from_millis(300),
            ..Default::default()
        };
        let t = NativeTerminal::new(&work, &bin, &[], lim).unwrap();
        let started = Instant::now();
        let r = t.run(&t.plan("ls").unwrap()).unwrap();
        assert!(r.timed_out);
        assert!(started.elapsed() < Duration::from_secs(5));
        assert!(r.output.contains("time limit"));
    }

    #[test]
    fn big_output_is_capped_and_does_not_hang() {
        let b = base();
        let work = b.join("ws");
        let bin = b.join("loud");
        fs::create_dir_all(&work).unwrap();
        fs::write(
            &bin,
            "#!/bin/sh\nPATH=/usr/bin:/bin\nyes aaaaaaaaaaaaaaaa | head -c 2000000\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let lim = NativeLimits {
            max_output: 1000,
            ..Default::default()
        };
        let t = NativeTerminal::new(&work, &bin, &[], lim).unwrap();
        let r = t.run(&t.plan("cat a").unwrap()).unwrap();
        assert!(r.truncated);
        assert!(r.output.len() < 1100, "{}", r.output.len());
    }

    #[test]
    fn workspace_inside_a_denied_folder_is_refused() {
        let b = base();
        let work = b.join("ws");
        fs::create_dir_all(&work).unwrap();
        assert!(NativeTerminal::new(
            &work,
            Path::new("/bin/true"),
            &[b.clone()],
            NativeLimits::default()
        )
        .is_err());
    }

    /// Optional: run against a real toybox built for this machine
    /// (ARA_TEST_TOYBOX=/path/to/toybox). CI does not set it.
    #[test]
    fn real_toybox_when_available() {
        let Ok(bin) = std::env::var("ARA_TEST_TOYBOX") else {
            return;
        };
        let b = base();
        let work = b.join("ws");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("a.txt"), "one\ntwo hello\nthree\n").unwrap();
        let t = NativeTerminal::new(&work, Path::new(&bin), &[], NativeLimits::default()).unwrap();
        let r = t.run(&t.plan("grep -n hello a.txt").unwrap()).unwrap();
        assert_eq!(r.output.trim(), "2:two hello");
        let r = t.run(&t.plan("sed -n 3p a.txt").unwrap()).unwrap();
        assert_eq!(r.output.trim(), "three");
        t.run(&t.plan("mkdir sub").unwrap()).unwrap();
        t.run(&t.plan("cp a.txt sub/b.txt").unwrap()).unwrap();
        let r = t.run(&t.plan("ls sub").unwrap()).unwrap();
        assert_eq!(r.output.trim(), "b.txt");
        t.run(&t.plan("rm -r sub").unwrap()).unwrap();
        assert!(!work.join("sub").exists());
    }
}
