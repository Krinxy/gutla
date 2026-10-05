// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

export class JavaExecutableResolver {
  constructor() {
    this.windowsAdoptiumRoot = "C:\\Program Files\\Eclipse Adoptium";
    this.linuxJvmRoot = "/usr/lib/jvm";
    this.minimumMajorVersion = 21;
  }

  _candidates(executableName) {
    const isWindows = process.platform === "win32";
    const binName = isWindows ? `${executableName}.exe` : executableName;
    const candidates = [executableName];
    if (process.env.JAVA_HOME) {
      candidates.push(join(process.env.JAVA_HOME, "bin", binName));
    }
    if (isWindows && existsSync(this.windowsAdoptiumRoot)) {
      const jdkDirs = readdirSync(this.windowsAdoptiumRoot)
        .filter((name) => name.toLowerCase().includes("jdk"))
        .sort()
        .reverse();
      for (const dir of jdkDirs) {
        candidates.push(join(this.windowsAdoptiumRoot, dir, "bin", binName));
      }
    }
    if (!isWindows && existsSync(this.linuxJvmRoot)) {
      const jdkDirs = readdirSync(this.linuxJvmRoot)
        .filter((name) => name.toLowerCase().includes("jdk"))
        .sort()
        .reverse();
      for (const dir of jdkDirs) {
        candidates.push(join(this.linuxJvmRoot, dir, "bin", binName));
      }
    }
    return candidates;
  }

  _majorVersion(versionOutput) {
    const quoted = versionOutput.match(/version\s+"([0-9.]+)/);
    if (quoted) {
      const parts = quoted[1].split(".").map(Number);
      if (parts[0] === 1 && parts.length > 1) {
        return parts[1];
      }
      return parts[0];
    }
    const bare = versionOutput.match(/\b(\d+)\.\d+\.\d+(?:\.\d+)?\b/);
    if (bare) {
      return Number(bare[1]);
    }
    return null;
  }

  resolve(executableName) {
    for (const candidate of this._candidates(executableName)) {
      const probe = spawnSync(candidate, ["-version"], { encoding: "utf8" });
      if (probe.error) {
        continue;
      }
      const majorVersion = this._majorVersion(`${probe.stdout}${probe.stderr}`);
      if (majorVersion !== null && majorVersion >= this.minimumMajorVersion) {
        return candidate;
      }
    }
    return null;
  }
}
