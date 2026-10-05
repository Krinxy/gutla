// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { DockerChecker } from "./docker_checker.mjs";
import { JavaExecutableResolver } from "./java_executable_resolver.mjs";
import { JavaInstaller } from "./java_installer.mjs";
import { PythonExecutableResolver } from "./python_executable_resolver.mjs";
import { RustToolchainInstaller } from "./rust_toolchain_installer.mjs";
import { UvExecutableResolver } from "./uv_executable_resolver.mjs";
import { UvInstaller } from "./uv_installer.mjs";

export class GutlaInstallRunner {
  constructor() {
    this.toolsDir = dirname(fileURLToPath(import.meta.url));
    this.repoRoot = join(this.toolsDir, "..");
    this.javaResolver = new JavaExecutableResolver();
    this.javaInstaller = new JavaInstaller();
    this.uvResolver = new UvExecutableResolver();
    this.uvInstaller = new UvInstaller();
    this.pythonResolver = new PythonExecutableResolver();
    this.rustToolchainInstaller = new RustToolchainInstaller();
    this.dockerChecker = new DockerChecker();
  }

  _checkCommitHookPython() {
    if (this.pythonResolver.resolve() !== null) {
      console.log("[ok] a working Python is on PATH (needed by the pre-commit header-stamper hook)");
      return;
    }
    console.warn(
      "[warn] no working Python found on PATH (only a broken Windows Store stub, or none at all) - " +
        "the pre-commit header-stamper hook needs one. Install Python (conda works fine) and make sure it is on PATH.",
    );
  }

  _ensureJava() {
    if (this.javaResolver.resolve("javac") !== null) {
      console.log("[ok] JDK 21+ already available");
      return true;
    }
    console.log("[install] JDK 21+ not found, installing Temurin 21...");
    if (!this.javaInstaller.install()) {
      console.error("[fail] automatic JDK install failed, install Temurin 21 manually and re-run");
      return false;
    }
    if (this.javaResolver.resolve("javac") === null) {
      console.error("[fail] JDK installed but not resolvable yet on this PATH, open a new terminal and re-run gutla:install");
      return false;
    }
    console.log("[ok] JDK 21+ installed");
    return true;
  }

  _ensureUv() {
    if (this.uvResolver.resolve() !== null) {
      console.log("[ok] uv already available");
      return true;
    }
    console.log("[install] uv not found, installing via astral.sh's standalone installer...");
    if (!this.uvInstaller.install()) {
      console.error("[fail] automatic uv install failed, install it manually: https://docs.astral.sh/uv/getting-started/installation/");
      return false;
    }
    if (this.uvResolver.resolve() === null) {
      console.error("[fail] uv installed but not resolvable yet on this PATH, open a new terminal and re-run gutla:install");
      return false;
    }
    console.log("[ok] uv installed");
    return true;
  }

  _syncPythonWorkspace() {
    const uv = this.uvResolver.resolve();
    console.log("[sync] uv sync --all-packages (every Python workspace member)...");
    const result = spawnSync(uv, ["sync", "--all-packages"], { stdio: "inherit", cwd: this.repoRoot });
    if (result.error || result.status !== 0) {
      console.error("[fail] uv sync failed");
      return false;
    }
    console.log("[ok] python workspace synced");
    return true;
  }

  run() {
    this._checkCommitHookPython();
    const javaOk = this._ensureJava();
    const uvOk = this._ensureUv();
    const syncOk = uvOk && this._syncPythonWorkspace();
    const rustOk = this.rustToolchainInstaller.ensure();
    const dockerOk = this.dockerChecker.ready();
    const success = javaOk && uvOk && syncOk && rustOk && dockerOk;
    console.log(success ? "[done] gutla:install finished, everything gutla:up needs is ready" : "[done] gutla:install finished with failures, see above");
    return success;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exit(new GutlaInstallRunner().run() ? 0 : 1);
}
