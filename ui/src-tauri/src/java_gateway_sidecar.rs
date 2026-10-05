// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

pub struct JavaGatewaySidecar {
    repo_root: PathBuf,
    child: Option<Child>,
}

impl JavaGatewaySidecar {
    const MINIMUM_JAVA_MAJOR_VERSION: u32 = 21;

    pub fn new() -> Self {
        Self {
            repo_root: Self::resolve_repo_root(),
            child: None,
        }
    }

    fn resolve_repo_root() -> PathBuf {
        if let Ok(value) = std::env::var("GUTLA_APP_ROOT") {
            return PathBuf::from(value);
        }
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|path| path.parent())
            .map(|path| path.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    }

    fn classes_dir(&self) -> PathBuf {
        self.repo_root.join("api").join("java").join("out")
    }

    #[cfg(target_os = "windows")]
    fn configure_silent(command: &mut Command) {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    #[cfg(not(target_os = "windows"))]
    fn configure_silent(_command: &mut Command) {}

    fn parse_major_version(text: &str) -> Option<u32> {
        let start = text.find("version \"")? + "version \"".len();
        let rest = &text[start..];
        let end = rest.find('"')?;
        let mut parts = rest[..end].split('.');
        let first: u32 = parts.next()?.parse().ok()?;
        if first == 1 {
            return parts.next()?.parse().ok();
        }
        Some(first)
    }

    fn probe_java(executable: &Path) -> bool {
        let Ok(output) = Command::new(executable).arg("-version").output() else {
            return false;
        };
        if !output.status.success() {
            return false;
        }
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        Self::parse_major_version(&text)
            .map(|major| major >= Self::MINIMUM_JAVA_MAJOR_VERSION)
            .unwrap_or(false)
    }

    fn java_binary_path(java_home: &Path) -> PathBuf {
        let binary_name = if cfg!(target_os = "windows") {
            "java.exe"
        } else {
            "java"
        };
        java_home.join("bin").join(binary_name)
    }

    fn jdk_candidates_under(root: &Path, binary_name: &str) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(root) else {
            return Vec::new();
        };
        let mut jdk_dirs: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.to_lowercase().contains("jdk"))
                    .unwrap_or(false)
            })
            .collect();
        jdk_dirs.sort();
        jdk_dirs.reverse();
        jdk_dirs
            .into_iter()
            .map(|dir| dir.join("bin").join(binary_name))
            .filter(|path| path.exists())
            .collect()
    }

    #[cfg(target_os = "windows")]
    fn installed_jdk_candidates() -> Vec<PathBuf> {
        Self::jdk_candidates_under(Path::new("C:\\Program Files\\Eclipse Adoptium"), "java.exe")
    }

    #[cfg(target_os = "linux")]
    fn installed_jdk_candidates() -> Vec<PathBuf> {
        Self::jdk_candidates_under(Path::new("/usr/lib/jvm"), "java")
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    fn installed_jdk_candidates() -> Vec<PathBuf> {
        Vec::new()
    }

    fn resolve_java_executable(&self) -> PathBuf {
        if Self::probe_java(Path::new("java")) {
            return PathBuf::from("java");
        }
        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let candidate = Self::java_binary_path(Path::new(&java_home));
            if Self::probe_java(&candidate) {
                return candidate;
            }
        }
        for candidate in Self::installed_jdk_candidates() {
            if Self::probe_java(&candidate) {
                return candidate;
            }
        }
        PathBuf::from("java")
    }

    pub fn start(&mut self) {
        let classes_dir = self.classes_dir();
        if !classes_dir.exists() {
            eprintln!(
                "gutla: skipping Java gateway sidecar, {} does not exist yet (compile api/java first)",
                classes_dir.display()
            );
            return;
        }
        let java_executable = self.resolve_java_executable();
        let mut command = Command::new(&java_executable);
        command
            .arg("-cp")
            .arg(&classes_dir)
            .arg("gutla.Main")
            .env("GUTLA_APP_ROOT", &self.repo_root);
        Self::configure_silent(&mut command);
        match command.spawn() {
            Ok(child) => {
                println!(
                    "gutla: started Java gateway sidecar (pid {}) via {}",
                    child.id(),
                    java_executable.display()
                );
                self.child = Some(child);
            }
            Err(error) => {
                eprintln!("gutla: failed to start Java gateway sidecar: {error}");
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            println!("gutla: stopped Java gateway sidecar");
        }
    }
}
