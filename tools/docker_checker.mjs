// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";

export class DockerChecker {
  _commandSucceeds(args) {
    const result = spawnSync("docker", args, { encoding: "utf8" });
    return !result.error && result.status === 0;
  }

  ready() {
    if (!this._commandSucceeds(["--version"])) {
      console.error(
        "[fail] docker not found. gutla:up needs it for Elasticsearch. Install Docker Desktop (Windows/Mac) or Docker Engine (Linux) manually - " +
          "a container runtime install is too invasive for gutla:install to do for you.",
      );
      return false;
    }
    if (!this._commandSucceeds(["info"])) {
      console.error("[fail] docker is installed but its daemon is not running. Start Docker Desktop (or `sudo systemctl start docker` on Linux) and re-run.");
      return false;
    }
    console.log("[ok] docker daemon is running");
    return true;
  }
}
