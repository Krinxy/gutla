// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { GutlaInstallRunner } from "./gutla_install_runner.mjs";
import { JavaExecutableResolver } from "./java_executable_resolver.mjs";
import { UvExecutableResolver } from "./uv_executable_resolver.mjs";

export class GutlaPreflightRunner {
  constructor() {
    this.javaResolver = new JavaExecutableResolver();
    this.uvResolver = new UvExecutableResolver();
  }

  _commandSucceeds(command, args) {
    const result = spawnSync(command, args, { encoding: "utf8" });
    return !result.error && result.status === 0;
  }

  _linuxSystemLibrariesPresent() {
    return process.platform !== "linux" || this._commandSucceeds("pkg-config", ["--exists", "webkit2gtk-4.1"]);
  }

  _preconditionsMet() {
    return (
      this.javaResolver.resolve("javac") !== null &&
      this.uvResolver.resolve() !== null &&
      this._commandSucceeds("cargo", ["--version"]) &&
      this._commandSucceeds("trunk", ["--version"]) &&
      this._commandSucceeds("cargo", ["tauri", "--version"]) &&
      this._commandSucceeds("docker", ["info"]) &&
      this._linuxSystemLibrariesPresent()
    );
  }

  run() {
    if (this._preconditionsMet()) {
      console.log("[gutla:up] prerequisites already present (JDK 21+, uv, cargo, trunk, tauri-cli, docker)");
      return true;
    }
    console.log("[gutla:up] missing prerequisites, falling back to gutla:install...");
    new GutlaInstallRunner().run();
    if (!this._preconditionsMet()) {
      console.error("[gutla:up] prerequisites still missing after gutla:install, aborting");
      return false;
    }
    console.log("[gutla:up] prerequisites now satisfied, continuing");
    return true;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exit(new GutlaPreflightRunner().run() ? 0 : 1);
}
