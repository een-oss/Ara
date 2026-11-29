//! A tiny read-only "terminal" that is **not a shell**.
//!
//! Nothing here starts a process, talks to the network or interprets shell
//! syntax. A command line is split into words and the first word must be one
//! of a fixed allow-list implemented in Rust below. Every path is resolved
//! inside one workspace folder (the app's private storage): absolute paths,
//! `..`, and symlinks that point outside are refused. Output, file size,
//! directory walk size and line length are capped.
//!
//! Confinement is by design and by the unit tests in this file. The outer
//! wall is still the Android app sandbox, which this crate cannot verify.

use ara_core_api::{AraError, AraResult};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// Caps applied to every command.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Longest accepted command line, in characters.
    pub max_line: usize,
    /// Longest output returned, in bytes (cut on a char boundary).
    pub max_output: usize,
    /// Most bytes ever read from one file.
    pub max_file_bytes: u64,
    /// Most directory entries looked at by one `find`/`ls`.
    pub max_entries: usize,
    /// Deepest directory level `find` descends.
    pub max_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_line: 400,
            max_output: 8 * 1024,
            max_file_bytes: 256 * 1024,
            max_entries: 1000,
            max_depth: 8,
        }
    }
}

/// Characters that mean "shell syntax" and are refused outright, even inside
/// quotes: command chaining, pipes, redirects, substitution, escapes, groups.
const FORBIDDEN: &[char] = &[';', '&', '|', '<', '>', '`', '$', '\\', '(', ')', '{', '}'];

/// The allow-listed commands, for `help` and for the tool description.
pub const COMMANDS: &[&str] = &[
    "help", "pwd", "echo", "ls", "cat", "head", "tail", "wc", "grep", "find",
];

pub struct Terminal {
    root: PathBuf,
    limits: Limits,
}

fn invalid(m: impl Into<String>) -> AraError {
    AraError::InvalidInput(m.into())
}

impl Terminal {
    /// `root` is created if missing and canonicalized once; every later path
    /// must stay below this canonical root.
    pub fn new(root: &Path, limits: Limits) -> AraResult<Self> {
        fs::create_dir_all(root).map_err(|e| invalid(format!("workspace: {e}")))?;
        let root = root
            .canonicalize()
            .map_err(|e| invalid(format!("workspace: {e}")))?;
        Ok(Self { root, limits })
    }

    /// Runs one command line and returns its (capped) output.
    pub fn run(&self, line: &str) -> AraResult<String> {
        let words = tokenize(line, self.limits.max_line)?;
        let (cmd, args) = words.split_first().ok_or_else(|| invalid("empty command"))?;
        let out = match cmd.as_str() {
            "help" => format!("Commands: {}. Read-only, inside the ARA workspace folder.\n", COMMANDS.join(", ")),
            "pwd" => "/\n".to_string(),
            "echo" => format!("{}\n", args.join(" ")),
            "ls" => self.ls(args)?,
            "cat" => self.cat(args)?,
            "head" => self.head_tail(args, true)?,
            "tail" => self.head_tail(args, false)?,
            "wc" => self.wc(args)?,
            "grep" => self.grep(args)?,
            "find" => self.find(args)?,
            other => {
                return Err(invalid(format!(
                    "'{other}' is not available. Allowed: {}",
                    COMMANDS.join(", ")
                )))
            }
        };
        Ok(self.cap(out))
    }

    fn cap(&self, mut s: String) -> String {
        if s.len() > self.limits.max_output {
            let mut end = self.limits.max_output;
            while !s.is_char_boundary(end) {
                end -= 1;
            }
            s.truncate(end);
            s.push_str("\n[output truncated]\n");
        }
        s
    }

    /// Resolves a user path inside the root. Rejects absolute paths and `..`
    /// up front, then canonicalizes (which follows symlinks) and checks the
    /// real location is still under the root.
    fn resolve(&self, p: &str) -> AraResult<PathBuf> {
        if p.is_empty() {
            return Err(invalid("empty path"));
        }
        let rel = Path::new(p);
        for c in rel.components() {
            match c {
                Component::Normal(_) | Component::CurDir => {}
                _ => return Err(invalid("path must stay inside the workspace folder")),
            }
        }
        let real = self
            .root
            .join(rel)
            .canonicalize()
            .map_err(|_| invalid(format!("no such file or folder: {p}")))?;
        if !real.starts_with(&self.root) {
            return Err(invalid("path leaves the workspace folder"));
        }
        Ok(real)
    }

    fn display(&self, p: &Path) -> String {
        let r = p.strip_prefix(&self.root).unwrap_or(p);
        let s = r.to_string_lossy();
        if s.is_empty() { ".".into() } else { s.into_owned() }
    }

    fn read_file(&self, p: &str) -> AraResult<(String, bool)> {
        let real = self.resolve(p)?;
        let meta = fs::metadata(&real).map_err(|e| invalid(e.to_string()))?;
        if !meta.is_file() {
            return Err(invalid(format!("{p} is not a regular file")));
        }
        let mut buf = Vec::new();
        fs::File::open(&real)
            .map_err(|e| invalid(e.to_string()))?
            .take(self.limits.max_file_bytes)
            .read_to_end(&mut buf)
            .map_err(|e| invalid(e.to_string()))?;
        let truncated = meta.len() > self.limits.max_file_bytes;
        Ok((String::from_utf8_lossy(&buf).into_owned(), truncated))
    }

    fn ls(&self, args: &[String]) -> AraResult<String> {
        let target = match args {
            [] => ".".to_string(),
            [p] => p.clone(),
            _ => return Err(invalid("ls takes at most one path")),
        };
        let real = self.resolve(&target)?;
        let meta = fs::metadata(&real).map_err(|e| invalid(e.to_string()))?;
        if meta.is_file() {
            return Ok(format!("{}\n", self.display(&real)));
        }
        let mut names = Vec::new();
        for (i, e) in fs::read_dir(&real).map_err(|e| invalid(e.to_string()))?.enumerate() {
            if i >= self.limits.max_entries {
                names.push("[more entries not shown]".to_string());
                break;
            }
            let e = e.map_err(|e| invalid(e.to_string()))?;
            let ft = e.file_type().map_err(|e| invalid(e.to_string()))?;
            let mut n = e.file_name().to_string_lossy().into_owned();
            if ft.is_symlink() {
                n.push_str(" (link)");
            } else if ft.is_dir() {
                n.push('/');
            }
            names.push(n);
        }
        names.sort();
        Ok(names.join("\n") + if names.is_empty() { "" } else { "\n" })
    }

    fn cat(&self, args: &[String]) -> AraResult<String> {
        if args.is_empty() {
            return Err(invalid("cat needs a file"));
        }
        let mut out = String::new();
        for a in args {
            let (text, cut) = self.read_file(a)?;
            out.push_str(&text);
            if cut {
                out.push_str("\n[file truncated]\n");
            }
        }
        Ok(out)
    }

    fn head_tail(&self, args: &[String], head: bool) -> AraResult<String> {
        let (n, file) = parse_n(args)?;
        let (text, _) = self.read_file(file)?;
        let lines: Vec<&str> = text.lines().collect();
        let n = n.min(lines.len());
        let pick = if head { &lines[..n] } else { &lines[lines.len() - n..] };
        Ok(pick.iter().map(|l| format!("{l}\n")).collect())
    }

    fn wc(&self, args: &[String]) -> AraResult<String> {
        if args.len() != 1 {
            return Err(invalid("wc takes exactly one file"));
        }
        let (text, _) = self.read_file(&args[0])?;
        Ok(format!(
            "{} lines {} words {} bytes\n",
            text.lines().count(),
            text.split_whitespace().count(),
            text.len()
        ))
    }

    /// Literal substring search (no regex engine, so no pattern tricks).
    fn grep(&self, args: &[String]) -> AraResult<String> {
        let mut icase = false;
        let mut number = false;
        let mut rest = args;
        while let Some(f) = rest.first() {
            match f.as_str() {
                "-i" => icase = true,
                "-n" => number = true,
                "-in" | "-ni" => {
                    icase = true;
                    number = true
                }
                _ => break,
            }
            rest = &rest[1..];
        }
        let [pat, file] = rest else {
            return Err(invalid("usage: grep [-i] [-n] text file"));
        };
        let (text, _) = self.read_file(file)?;
        let needle = if icase { pat.to_lowercase() } else { pat.clone() };
        let mut out = String::new();
        for (i, l) in text.lines().enumerate() {
            let hay = if icase { l.to_lowercase() } else { l.to_string() };
            if hay.contains(&needle) {
                if number {
                    out.push_str(&format!("{}:", i + 1));
                }
                out.push_str(l);
                out.push('\n');
            }
        }
        Ok(out)
    }

    /// `find [path] [-name text]`: walks without following symlinks.
    fn find(&self, args: &[String]) -> AraResult<String> {
        let mut start = ".".to_string();
        let mut name: Option<String> = None;
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a == "-name" {
                name = Some(it.next().ok_or_else(|| invalid("-name needs text"))?.clone());
            } else if start == "." && !a.starts_with('-') {
                start = a.clone();
            } else {
                return Err(invalid("usage: find [path] [-name text]"));
            }
        }
        let real = self.resolve(&start)?;
        let mut out = Vec::new();
        let mut seen = 0usize;
        self.walk(&real, 0, &name, &mut out, &mut seen);
        out.sort();
        Ok(out.iter().map(|l| format!("{l}\n")).collect())
    }

    fn walk(&self, dir: &Path, depth: usize, name: &Option<String>, out: &mut Vec<String>, seen: &mut usize) {
        if depth > self.limits.max_depth || *seen >= self.limits.max_entries {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            if *seen >= self.limits.max_entries {
                return;
            }
            *seen += 1;
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue; // never followed
            }
            let p = e.path();
            let fname = e.file_name().to_string_lossy().into_owned();
            if name.as_ref().map_or(true, |n| fname.contains(n.as_str())) {
                out.push(self.display(&p));
            }
            if ft.is_dir() {
                self.walk(&p, depth + 1, name, out, seen);
            }
        }
    }
}

fn parse_n(args: &[String]) -> AraResult<(usize, &String)> {
    match args {
        [f] => Ok((10, f)),
        [flag, n, f] if flag == "-n" => {
            let n: usize = n.parse().map_err(|_| invalid("-n needs a number"))?;
            Ok((n.min(1000), f))
        }
        _ => Err(invalid("usage: head|tail [-n N] file")),
    }
}

/// Splits on spaces; a double-quoted run is one word. No escapes, no
/// expansion. Shell syntax characters and control characters are refused.
pub(crate) fn tokenize(line: &str, max_line: usize) -> AraResult<Vec<String>> {
    if line.chars().count() > max_line {
        return Err(invalid("command line too long"));
    }
    if let Some(c) = line.chars().find(|c| FORBIDDEN.contains(c) || c.is_control()) {
        return Err(invalid(format!(
            "'{}' is not allowed: this is not a shell (no pipes, redirects, chaining or substitution)",
            c.escape_default()
        )));
    }
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut started = false;
    for c in line.chars() {
        match c {
            '"' => {
                in_q = !in_q;
                started = true;
            }
            ' ' | '\t' if !in_q => {
                if started {
                    words.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            _ => {
                cur.push(c);
                started = true;
            }
        }
    }
    if in_q {
        return Err(invalid("unclosed quote"));
    }
    if started {
        words.push(cur);
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    /// Fresh workspace folder with a sibling "outside" folder holding a secret.
    fn setup() -> (Terminal, PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!(
            "ara-term-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let work = base.join("work");
        let outside = base.join("outside");
        fs::create_dir_all(work.join("notes")).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "TOP SECRET\n").unwrap();
        fs::write(work.join("a.txt"), "one\ntwo Hello\nthree\n").unwrap();
        fs::write(work.join("notes/b.txt"), "alpha\nbeta\n").unwrap();
        let t = Terminal::new(&work, Limits::default()).unwrap();
        (t, work, outside)
    }

    #[test]
    fn basic_commands_work() {
        let (t, _, _) = setup();
        assert_eq!(t.run("pwd").unwrap(), "/\n");
        assert_eq!(t.run("echo hi there").unwrap(), "hi there\n");
        assert_eq!(t.run("ls").unwrap(), "a.txt\nnotes/\n");
        assert_eq!(t.run("cat a.txt").unwrap(), "one\ntwo Hello\nthree\n");
        assert_eq!(t.run("head -n 1 a.txt").unwrap(), "one\n");
        assert_eq!(t.run("tail -n 1 a.txt").unwrap(), "three\n");
        assert_eq!(t.run("wc a.txt").unwrap(), "3 lines 4 words 20 bytes\n");
        assert_eq!(t.run("grep -in hello a.txt").unwrap(), "2:two Hello\n");
        assert_eq!(t.run("grep \"two Hello\" a.txt").unwrap(), "two Hello\n");
        assert_eq!(t.run("find -name b.txt").unwrap(), "notes/b.txt\n");
        assert!(t.run("help").unwrap().contains("grep"));
    }

    #[test]
    fn shell_syntax_is_refused_not_interpreted() {
        let (t, work, _) = setup();
        for bad in [
            "cat a.txt; ls",
            "cat a.txt && ls",
            "cat a.txt | wc a.txt",
            "echo hi > x.txt",
            "echo hi >> x.txt",
            "cat < a.txt",
            "echo $(ls)",
            "echo `ls`",
            "echo $HOME",
            "echo \\n",
            "cat a.txt\nls",
            "echo (x)",
            "echo {a,b}",
            "echo \"a;b\"",
        ] {
            assert!(t.run(bad).is_err(), "should refuse: {bad:?}");
        }
        assert!(!work.join("x.txt").exists(), "nothing may be written");
    }

    #[test]
    fn only_allow_listed_commands_run() {
        let (t, _, _) = setup();
        for bad in ["sh -c ls", "bash", "rm a.txt", "curl http://x", "python3", "chmod 777 a.txt", "mv a.txt b.txt", "cp a.txt c.txt", "touch z", "env", "su", "/bin/ls", "./a.txt"] {
            assert!(t.run(bad).is_err(), "should refuse: {bad}");
        }
        assert!(t.run("").is_err());
        assert!(t.run("   ").is_err());
    }

    #[test]
    fn paths_cannot_leave_the_workspace() {
        let (t, _, outside) = setup();
        let abs = outside.join("secret.txt");
        for bad in [
            "cat ../outside/secret.txt".to_string(),
            "cat notes/../../outside/secret.txt".to_string(),
            "cat ..".to_string(),
            "ls ..".to_string(),
            "find ..".to_string(),
            format!("cat {}", abs.display()),
            "cat /etc/passwd".to_string(),
            "ls /".to_string(),
            "grep x /etc/hosts".to_string(),
            "head -n 1 /etc/passwd".to_string(),
        ] {
            let r = t.run(&bad);
            assert!(r.is_err(), "should refuse: {bad}");
            assert!(!format!("{r:?}").contains("TOP SECRET"));
        }
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_pointing_outside_are_refused() {
        use std::os::unix::fs::symlink;
        let (t, work, outside) = setup();
        symlink(outside.join("secret.txt"), work.join("link.txt")).unwrap();
        symlink(&outside, work.join("linkdir")).unwrap();
        for bad in ["cat link.txt", "ls linkdir", "cat linkdir/secret.txt", "grep TOP link.txt", "wc link.txt", "find linkdir"] {
            let r = t.run(bad);
            assert!(r.is_err(), "should refuse: {bad}");
            assert!(!format!("{r:?}").contains("TOP SECRET"));
        }
        // find never follows links, so nothing from outside is listed.
        let all = t.run("find").unwrap();
        assert!(!all.contains("secret"), "find leaked: {all}");
        // ls shows the link itself without following it.
        assert!(t.run("ls").unwrap().contains("link.txt (link)"));
    }

    #[cfg(unix)]
    #[test]
    fn symlink_inside_the_workspace_is_allowed() {
        use std::os::unix::fs::symlink;
        let (t, work, _) = setup();
        symlink(work.join("a.txt"), work.join("inner.txt")).unwrap();
        assert_eq!(t.run("cat inner.txt").unwrap(), "one\ntwo Hello\nthree\n");
    }

    #[test]
    fn output_file_and_line_limits_hold() {
        let (_, work, _) = setup();
        let lim = Limits { max_output: 50, max_file_bytes: 100, max_line: 30, max_entries: 5, max_depth: 1 };
        let t = Terminal::new(&work, lim).unwrap();
        fs::write(work.join("big.txt"), "x".repeat(10_000)).unwrap();
        let out = t.run("cat big.txt").unwrap();
        assert!(out.len() <= 50 + 25, "capped, got {}", out.len());
        assert!(out.contains("[output truncated]"));
        assert!(t.run(&format!("echo {}", "a".repeat(100))).is_err());
        for i in 0..20 {
            fs::write(work.join(format!("f{i}.txt")), "x").unwrap();
        }
        assert!(t.run("find").unwrap().lines().count() <= 5);
        assert!(t.run("ls").unwrap().contains("[more entries not shown]"));
    }

    #[test]
    fn unicode_output_is_cut_on_a_char_boundary() {
        let (_, work, _) = setup();
        let lim = Limits { max_output: 7, ..Limits::default() };
        let t = Terminal::new(&work, lim).unwrap();
        fs::write(work.join("ar.txt"), "مرحبا بالعالم").unwrap();
        assert!(t.run("cat ar.txt").unwrap().contains("[output truncated]"));
    }

    #[test]
    fn bad_arguments_are_errors_not_panics() {
        let (t, _, _) = setup();
        for bad in ["cat", "head", "head -n x a.txt", "head -n 5", "wc", "wc a.txt b.txt", "grep", "grep x", "find -name", "find a b", "ls a b", "cat nope.txt", "cat notes", "echo \"open"] {
            assert!(t.run(bad).is_err(), "should error: {bad}");
        }
    }
}
