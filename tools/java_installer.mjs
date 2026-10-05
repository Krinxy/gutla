// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";

export class JavaInstaller {
  constructor() {
    this.windowsWingetId = "EclipseAdoptium.Temurin.21.JDK";
    this.linuxPacmanPackage = "jdk21-openjdk";
  }

  _installViaWinget() {
    console.log(`Installing JDK via winget (${this.windowsWingetId})...`);
    const result = spawnSync(
      "winget",
      ["install", "--id", this.windowsWingetId, "-e", "--accept-package-agreements", "--accept-source-agreements"],
      { stdio: "inherit" },
    );
    return !result.error && result.status === 0;
  }

  _installViaPacman() {
    console.log(`Installing JDK via pacman (${this.linuxPacmanPackage}), this may prompt for your sudo password...`);
    const result = spawnSync("sudo", ["pacman", "-S", "--noconfirm", this.linuxPacmanPackage], { stdio: "inherit" });
    return !result.error && result.status === 0;
  }

  install() {
    if (process.platform === "win32") {
      return this._installViaWinget();
    }
    if (process.platform === "linux") {
      return this._installViaPacman();
    }
    console.error(`No automatic JDK installer for platform "${process.platform}". Install a JDK 21+ (e.g. Temurin) manually and re-run.`);
    return false;
  }
}
