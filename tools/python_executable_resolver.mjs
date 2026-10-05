// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";

export class PythonExecutableResolver {
  constructor() {
    this.candidates = process.platform === "win32" ? ["python", "py"] : ["python3", "python"];
    this.versionPattern = /Python \d+\.\d+\.\d+/;
  }

  resolve() {
    for (const candidate of this.candidates) {
      const probe = spawnSync(candidate, ["--version"], { encoding: "utf8" });
      if (probe.error || probe.status !== 0) {
        continue;
      }
      if (this.versionPattern.test(`${probe.stdout}${probe.stderr}`)) {
        return candidate;
      }
    }
    return null;
  }
}
