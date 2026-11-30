//! Write commands for the Terminal page.
//!
//! The read-only terminal in `ara-tools` cannot change anything, so it needs no
//! approval. These commands can, so the rule here is different: a line is first
//! turned into an exact argument list, the app shows that list to the user, and
//! nothing runs until they confirm. Every path must resolve inside the workspace
//! folder, flags are refused (no `-r`, no `-f`), and no shell is involved.

use ara_core_api::{AraError, AraResult};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The write commands, in the order the help line lists them.
pub const COMMANDS: &[&str] = &["mkdir", "rmdir", "rm", "cp", "mv", "touch"];

/// Characters that mean shell syntax and are refused outright.
const FORBIDDEN: &[char] = &[';', '&', '|', '<', '>', '`', '$', '\\', '(', ')', '{', '}', '*', '?'];

/// What the user is being asked to approve: the exact argv, and the folder it
/// will run in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub argv: Vec<String>,
    pub root: PathBuf,
}

impl Plan {
    /// The line as it will run, for the confirmation panel.
    pub fn describe(&self) -> String {
        self.argv.join(" ")
    }
}

fn invalid(m: impl Into<String>) -> AraError {
    AraError::InvalidInput(m.into())
}

/// Whether this line starts with one of the write commands.
pub fn is_write_command(line: &str) -> bool {
    line.split_whitespace()
        .next()
        .is_some_and(|c| COMMANDS.contains(&c))
}

/// Turn a line into an exact plan, or refuse it. Nothing is executed here.
pub fn plan(line: &str, root: &Path) -> AraResult<Plan> {
    // The workspace folder is ARA's own; create it so the real-path check below
    // has something to canonicalise on the very first command.
    let _ = fs::create_dir_all(root);
    if line.chars().any(|c| FORBIDDEN.contains(&c)) {
        return Err(invalid("shell syntax is not allowed"));
    }
    let words: Vec<String> = line.split_whitespace().map(|w| w.to_string()).collect();
    let (cmd, args) = words.split_first().ok_or_else(|| invalid("empty command"))?;
    if !COMMANDS.contains(&cmd.as_str()) {
        return Err(invalid(format!(
            "'{cmd}' is not a write command. Allowed: {}",
            COMMANDS.join(", ")
        )));
    }
    if args.is_empty() {
        return Err(invalid("a path is required"));
    }
    if args.iter().any(|a| a.starts_with('-')) {
        return Err(invalid("flags are not allowed"));
    }
    let expected = if cmd == "cp" || cmd == "mv" { 2 } else { 1 };
    if args.len() != expected {
        return Err(invalid(format!("'{cmd}' takes {expected} path(s)")));
    }
    let mut argv = vec![cmd.clone()];
    for arg in args {
        argv.push(inside_root(root, arg)?);
    }
    Ok(Plan { argv, root: root.to_path_buf() })
}

/// Resolve one argument inside the root, refusing absolute paths and `..`.
fn inside_root(root: &Path, arg: &str) -> AraResult<String> {
    let path = Path::new(arg);
    if path.is_absolute() {
        return Err(invalid("paths must be relative to the workspace folder"));
    }
    for c in path.components() {
        match c {
            Component::Normal(_) => {}
            _ => return Err(invalid("path must stay inside the workspace folder")),
        }
    }
    let full = root.join(path);
    // Compare real paths on both sides. On Windows a canonical path carries a
    // \\?\ prefix and may be in a different short/long form than the folder the
    // app holds, so comparing a canonical parent against a plain root would
    // refuse every command; comparing two canonical paths is also what keeps the
    // confinement honest, because a parent that resolves outside is refused even
    // when the text of the path looks fine.
    let real_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if let Some(parent) = full.parent() {
        if let Ok(real_parent) = parent.canonicalize() {
            if !real_parent.starts_with(&real_root) {
                return Err(invalid("path must stay inside the workspace folder"));
            }
        }
    }
    Ok(full.to_string_lossy().into_owned())
}

/// Run a plan the user has approved.
pub fn execute(plan: &Plan) -> AraResult<String> {
    let argv = &plan.argv;
    let cmd = argv[0].as_str();
    let a = argv.get(1).cloned().unwrap_or_default();
    let b = argv.get(2).cloned();
    match cmd {
        "mkdir" => {
            fs::create_dir(&a).map_err(|e| AraError::Io(e.kind().to_string()))?;
            Ok(format!("created {a}"))
        }
        "rmdir" => {
            fs::remove_dir(&a).map_err(|e| AraError::Io(e.kind().to_string()))?;
            Ok(format!("removed folder {a}"))
        }
        "rm" => {
            let meta = fs::metadata(&a).map_err(|e| AraError::Io(e.kind().to_string()))?;
            if meta.is_dir() {
                return Err(invalid("rm only removes files here"));
            }
            fs::remove_file(&a).map_err(|e| AraError::Io(e.kind().to_string()))?;
            Ok(format!("removed {a}"))
        }
        "touch" => {
            fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&a)
                .map_err(|e| AraError::Io(e.kind().to_string()))?;
            Ok(format!("touched {a}"))
        }
        "cp" => {
            let to = b.ok_or_else(|| invalid("cp needs two paths"))?;
            fs::copy(&a, &to).map_err(|e| AraError::Io(e.kind().to_string()))?;
            Ok(format!("copied {a} to {to}"))
        }
        "mv" => {
            let to = b.ok_or_else(|| invalid("mv needs two paths"))?;
            fs::rename(&a, &to).map_err(|e| AraError::Io(e.kind().to_string()))?;
            Ok(format!("moved {a} to {to}"))
        }
        other => Err(invalid(format!("'{other}' is not a write command"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for each test.
    ///
    /// Tests run in parallel in one process, so a shared folder meant one test
    /// could delete the folder another was still using. Each call gets its own.
    fn temp_root() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("ara-term-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp root");
        dir
    }

    #[test]
    fn a_plan_is_the_exact_argv_with_full_paths() {
        let root = temp_root();
        let p = plan("mkdir notes", &root).expect("plan");
        assert_eq!(p.argv.len(), 2);
        assert_eq!(p.argv[0], "mkdir");
        assert!(p.argv[1].ends_with("notes"));
        assert!(p.describe().starts_with("mkdir "));
    }

    #[test]
    fn escaping_the_folder_is_refused() {
        let root = temp_root();
        assert!(plan("rm ../secret", &root).is_err());
        assert!(plan("cat /etc/passwd", &root).is_err());
        assert!(plan("rm -rf notes", &root).is_err());
        assert!(plan("rm notes; rm other", &root).is_err());
    }

    #[test]
    fn unknown_commands_and_wrong_arity_are_refused() {
        let root = temp_root();
        assert!(plan("ls notes", &root).is_err());
        assert!(plan("cp one", &root).is_err());
        assert!(plan("mkdir", &root).is_err());
    }

    #[test]
    fn only_write_commands_are_recognised() {
        assert!(is_write_command("rm notes.txt"));
        assert!(!is_write_command("ls notes"));
    }

    #[test]
    fn execute_makes_and_removes_files_inside_the_root() {
        let root = temp_root();
        let made = execute(&plan("touch a.txt", &root).expect("plan")).expect("touch");
        assert!(made.contains("a.txt"));
        assert!(root.join("a.txt").exists());
        let copied = execute(&plan("cp a.txt b.txt", &root).expect("plan")).expect("cp");
        assert!(copied.contains("b.txt"));
        assert!(root.join("b.txt").exists());
        execute(&plan("rm a.txt", &root).expect("plan")).expect("rm");
        assert!(!root.join("a.txt").exists());
    }

    #[test]
    fn a_non_canonical_root_still_plans() {
        // Windows hands out short and long forms of the same folder, and a
        // canonical path carries a \\?\ prefix; the confinement must compare real
        // paths so an equivalent root is accepted rather than refused.
        let root = temp_root();
        let odd_root = root.join(".");
        let p = plan("touch a.txt", &odd_root).expect("an equivalent root is accepted");
        assert!(p.argv[1].contains("a.txt"));
    }

    #[test]
    fn a_root_that_does_not_exist_yet_still_plans() {
        let root = temp_root().join("fresh");
        let _ = fs::remove_dir_all(&root);
        assert!(plan("touch a.txt", &root).is_ok());
        assert!(root.exists(), "the workspace folder is created");
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_parent_cannot_escape_the_root() {
        let root = temp_root();
        let outside = temp_root().join("outside");
        let _ = fs::remove_dir_all(&outside);
        fs::create_dir_all(&outside).expect("outside dir");
        let link = root.join("escape");
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(&outside, &link).expect("symlink");
        assert!(plan("touch escape/planted.txt", &root).is_err());
    }

    #[test]
    fn one_command_touches_at_most_its_own_paths() {
        // No globbing, no flags, no lists: a single-path command takes exactly
        // one path, and cp/mv take exactly a source and a destination.
        let root = temp_root();
        assert!(plan("rm a.txt b.txt", &root).is_err());
        assert!(plan("mkdir one two", &root).is_err());
        assert!(plan("touch a.txt b.txt", &root).is_err());
        assert!(plan("cp a.txt b.txt c.txt", &root).is_err());
        assert!(plan("cp a.txt b.txt", &root).is_ok());
    }

    #[test]
    fn rm_does_not_remove_folders() {
        let root = temp_root();
        execute(&plan("mkdir sub", &root).expect("plan")).expect("mkdir");
        assert!(execute(&plan("rm sub", &root).expect("plan")).is_err());
    }
}
