// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { readdirSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { JavaExecutableResolver } from "./java_executable_resolver.mjs";

class JavaBuildRunner {
  constructor() {
    this.toolsDir = dirname(fileURLToPath(import.meta.url));
    this.javaDir = join(this.toolsDir, "..", "api", "java");
    this.srcDir = join(this.javaDir, "src");
    this.outDir = join(this.javaDir, "out");
    this.resolver = new JavaExecutableResolver();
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
    const javac = this.resolver.resolve("javac");
    if (javac === null) {
      console.error(
        "No javac found on PATH, JAVA_HOME, or a known Eclipse Adoptium install directory. " +
          "Install a JDK (21+) and open a new terminal so PATH picks it up, or set JAVA_HOME.",
      );
      process.exit(1);
    }
    const sourceFiles = this._collectJavaFiles(this.srcDir);
    const result = spawnSync(javac, ["-d", this.outDir, ...sourceFiles], { stdio: "inherit" });
    if (result.error) {
      console.error(`Failed to run ${javac}: ${result.error.message}`);
      process.exit(1);
    }
    process.exit(result.status ?? 1);
  }
}

new JavaBuildRunner().run();
