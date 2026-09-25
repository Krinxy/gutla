import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import yaml from "js-yaml";

type DepartmentConfig = {
  service_name?: string;
  api_prefix?: string;
  api_version?: string;
  host?: string;
  port?: number;
};

type RootConfig = {
  environment?: string;
  mode?: string;
};

export class Settings {
  repoRoot: string;
  serviceName: string;
  apiPrefix: string;
  apiVersion: string;
  host: string;
  port: number;
  environment: string;
  mode: string;

  constructor() {
    this.repoRoot = this.resolveRepoRoot();
    const department = this.load<DepartmentConfig>(join(this.repoRoot, "api/ts/config/config.yaml"));
    const root = this.load<RootConfig>(join(this.repoRoot, "config/config.yaml"));

    this.serviceName = department.service_name ?? "gutla-api-ts";
    this.apiPrefix = department.api_prefix ?? "/ts/api";
    this.apiVersion = department.api_version ?? "v1";
    this.host = department.host ?? "0.0.0.0";
    this.port = department.port ?? 8096;
    this.environment = root.environment ?? "dev";
    this.mode = root.mode ?? "mock";
  }

  private resolveRepoRoot(): string {
    const appRoot = process.env.GUTLA_APP_ROOT;
    if (appRoot) return appRoot;
    const moduleDir = fileURLToPath(new URL(".", import.meta.url));
    return join(moduleDir, "..", "..", "..");
  }

  private load<T>(path: string): T {
    if (!existsSync(path)) return {} as T;
    return (yaml.load(readFileSync(path, "utf-8")) ?? {}) as T;
  }
}
