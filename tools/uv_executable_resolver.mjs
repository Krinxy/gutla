// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

export class UvExecutableResolver {
  constructor() {
    const binName = process.platform === "win32" ? "uv.exe" : "uv";
    this.candidates = ["uv", join(homedir(), ".local", "bin", binName)];
  }

  resolve() {
    for (const candidate of this.candidates) {
      if (candidate !== "uv" && !existsSync(candidate)) {
        continue;
      }
      const probe = spawnSync(candidate, ["--version"], { encoding: "utf8" });
      if (!probe.error && probe.status === 0) {
        return candidate;
      }
    }
    return null;
  }
}
