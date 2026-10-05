// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { UvExecutableResolver } from "./uv_executable_resolver.mjs";

class UvProjectRunner {
  constructor(projectDir, scriptArgs) {
    this.projectDir = projectDir;
    this.scriptArgs = scriptArgs;
    this.toolsDir = dirname(fileURLToPath(import.meta.url));
    this.repoRoot = join(this.toolsDir, "..");
    this.resolver = new UvExecutableResolver();
  }

  run() {
    const uv = this.resolver.resolve();
    if (uv === null) {
      console.error("No uv executable found on PATH or in ~/.local/bin. Run `pnpm gutla:install` first, or open a new terminal so PATH picks up a just-installed uv.");
      process.exit(1);
    }
    const result = spawnSync(uv, ["run", "--project", this.projectDir, ...this.scriptArgs], { stdio: "inherit", cwd: this.repoRoot });
    if (result.error) {
      console.error(`Failed to run ${uv}: ${result.error.message}`);
      process.exit(1);
    }
    process.exit(result.status ?? 1);
  }
}

new UvProjectRunner(process.argv[2], process.argv.slice(3)).run();
