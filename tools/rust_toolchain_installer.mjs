// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";

export class RustToolchainInstaller {
  constructor() {
    this.tauriCliVersionRequirement = "^2";
  }

  _commandSucceeds(command, args) {
    const result = spawnSync(command, args, { encoding: "utf8" });
    return !result.error && result.status === 0;
  }

  _ensureWasmTarget() {
    if (!this._commandSucceeds("rustup", ["--version"])) {
      console.error(
        "[fail] rustup not found, even though cargo is. This is the Arch `pacman -S rust` case: it ships cargo/rustc " +
          "without rustup, so there is no `rustup target add` to run. Install rustup separately (https://rustup.rs) " +
          "and let it manage the toolchain, or add the wasm32-unknown-unknown target through whatever mechanism your " +
          "distro's rust package uses - not guessed here.",
      );
      return false;
    }
    if (this._commandSucceeds("rustup", ["target", "add", "wasm32-unknown-unknown"])) {
      console.log("[ok] rustup target wasm32-unknown-unknown");
      return true;
    }
    console.error("[fail] `rustup target add wasm32-unknown-unknown` failed");
    return false;
  }

  _ensureTrunk() {
    if (this._commandSucceeds("trunk", ["--version"])) {
      console.log("[ok] trunk already available");
      return true;
    }
    console.log("[install] trunk not found, running `cargo install --locked trunk`...");
    const result = spawnSync("cargo", ["install", "--locked", "trunk"], { stdio: "inherit" });
    if (result.error || result.status !== 0) {
      console.error("[fail] `cargo install --locked trunk` failed");
      return false;
    }
    console.log("[ok] trunk installed");
    return true;
  }

  _ensureTauriCli() {
    if (this._commandSucceeds("cargo", ["tauri", "--version"])) {
      console.log("[ok] tauri-cli already available");
      return true;
    }
    console.log(`[install] tauri-cli not found, running \`cargo install --locked tauri-cli --version "${this.tauriCliVersionRequirement}"\`...`);
    const result = spawnSync("cargo", ["install", "--locked", "tauri-cli", "--version", this.tauriCliVersionRequirement], { stdio: "inherit" });
    if (result.error || result.status !== 0) {
      console.error("[fail] `cargo install --locked tauri-cli` failed");
      return false;
    }
    console.log("[ok] tauri-cli installed");
    return true;
  }

  _checkLinuxSystemLibraries() {
    if (process.platform !== "linux") {
      return true;
    }
    if (this._commandSucceeds("pkg-config", ["--exists", "webkit2gtk-4.1"])) {
      console.log("[ok] webkit2gtk-4.1 (Tauri's Linux webview dependency) found via pkg-config");
      return true;
    }
    console.error(
      "[fail] webkit2gtk-4.1 not found via pkg-config. `cargo tauri dev`/`build` will fail to compile on Linux without it " +
        "and the rest of Tauri's system dependencies. On Arch, per Tauri's own prerequisites page " +
        "(https://v2.tauri.app/start/prerequisites/):\n" +
        "    sudo pacman -Syu\n" +
        "    sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg xdotool",
    );
    return false;
  }

  ensure() {
    if (!this._commandSucceeds("cargo", ["--version"])) {
      console.error(
        "[fail] no Rust toolchain found (cargo missing). Install it from https://rustup.rs manually - " +
          "this is a large, user-initiated install, not something gutla:install does for you.",
      );
      return false;
    }
    console.log("[ok] cargo already available");
    const wasmOk = this._ensureWasmTarget();
    const trunkOk = this._ensureTrunk();
    const tauriCliOk = this._ensureTauriCli();
    const systemLibsOk = this._checkLinuxSystemLibraries();
    return wasmOk && trunkOk && tauriCliOk && systemLibsOk;
  }
}
