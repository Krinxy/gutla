// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";

export class UvInstaller {
  _installViaPowerShell() {
    console.log("Installing uv via astral.sh's official PowerShell installer...");
    const result = spawnSync("powershell", ["-ExecutionPolicy", "ByPass", "-c", "irm https://astral.sh/uv/install.ps1 | iex"], { stdio: "inherit" });
    return !result.error && result.status === 0;
  }

  _installViaShellScript() {
    console.log("Installing uv via astral.sh's official shell installer...");
    const result = spawnSync("sh", ["-c", "curl -LsSf https://astral.sh/uv/install.sh | sh"], { stdio: "inherit" });
    return !result.error && result.status === 0;
  }

  install() {
    return process.platform === "win32" ? this._installViaPowerShell() : this._installViaShellScript();
  }
}
