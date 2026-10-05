// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
pub struct IpcCommands;

impl IpcCommands {
    pub fn ping(message: String) -> String {
        eprintln!("gutla: ipc ping received: {message}");
        format!("pong: {message}")
    }
}
