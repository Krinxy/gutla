// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { JavaExecutableResolver } from "./java_executable_resolver.mjs";

class JavaRunRunner {
  constructor(mainClass) {
    this.mainClass = mainClass;
    this.toolsDir = dirname(fileURLToPath(import.meta.url));
    this.repoRoot = join(this.toolsDir, "..");
    this.javaDir = join(this.repoRoot, "api", "java");
    this.outDir = join(this.javaDir, "out");
    this.resolver = new JavaExecutableResolver();
  }

  run() {
    const java = this.resolver.resolve("java");
    if (java === null) {
      console.error(
        "No java runtime found on PATH, JAVA_HOME, or a known Eclipse Adoptium install directory. " +
          "Install a JDK (21+) and open a new terminal so PATH picks it up, or set JAVA_HOME.",
      );
      process.exit(1);
    }
    const result = spawnSync(java, ["-cp", this.outDir, this.mainClass], {
      stdio: "inherit",
      cwd: this.javaDir,
      env: { ...process.env, GUTLA_APP_ROOT: this.repoRoot },
    });
    if (result.error) {
      console.error(`Failed to run ${java}: ${result.error.message}`);
      process.exit(1);
    }
    process.exit(result.status ?? 1);
  }
}

new JavaRunRunner(process.argv[2]).run();
