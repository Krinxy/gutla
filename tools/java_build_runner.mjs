// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
import { spawnSync } from "node:child_process";
import { readdirSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

class JavaBuildRunner {
  constructor() {
    this.toolsDir = dirname(fileURLToPath(import.meta.url));
    this.javaDir = join(this.toolsDir, "..", "api", "java");
    this.srcDir = join(this.javaDir, "src");
    this.outDir = join(this.javaDir, "out");
  }

  _collectJavaFiles(dir) {
    const files = [];
    for (const entry of readdirSync(dir)) {
      const fullPath = join(dir, entry);
      if (statSync(fullPath).isDirectory()) {
        files.push(...this._collectJavaFiles(fullPath));
      } else if (entry.endsWith(".java")) {
        files.push(fullPath);
      }
    }
    return files;
  }

  run() {
    const sourceFiles = this._collectJavaFiles(this.srcDir);
    const result = spawnSync("javac", ["-d", this.outDir, ...sourceFiles], { stdio: "inherit" });
    process.exit(result.status ?? 1);
  }
}

new JavaBuildRunner().run();
