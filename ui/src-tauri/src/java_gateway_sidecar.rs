// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use std::path::PathBuf;
use std::process::{Child, Command};

pub struct JavaGatewaySidecar {
    repo_root: PathBuf,
    child: Option<Child>,
}

impl JavaGatewaySidecar {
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

    pub fn start(&mut self) {
        let classes_dir = self.classes_dir();
        if !classes_dir.exists() {
            eprintln!(
                "gutla: skipping Java gateway sidecar, {} does not exist yet (compile api/java first)",
                classes_dir.display()
            );
            return;
        }
        let mut command = Command::new("java");
        command
            .arg("-cp")
            .arg(&classes_dir)
            .arg("com.gutla.api.Main")
            .env("GUTLA_APP_ROOT", &self.repo_root);
        Self::configure_silent(&mut command);
        match command.spawn() {
            Ok(child) => {
                println!("gutla: started Java gateway sidecar (pid {})", child.id());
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
