// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-05
// ---
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";

class ElasticsearchStarter {
  constructor() {
    this.containerName = "gutla-elasticsearch";
    this.image = "docker.elastic.co/elasticsearch/elasticsearch:8.15.0";
  }

  _isRunning() {
    const result = spawnSync("docker", ["ps", "--filter", `name=${this.containerName}`, "--format", "{{.Names}}"], { encoding: "utf8" });
    return !result.error && result.stdout.split("\n").some((line) => line.trim() === this.containerName);
  }

  start() {
    if (this._isRunning()) {
      console.log(`[ok] ${this.containerName} already running`);
      return true;
    }
    console.log(`[start] ${this.containerName}...`);
    const args = [
      "run",
      "-d",
      "--rm",
      "-p",
      "9200:9200",
      "-v",
      "gutla-es-data:/usr/share/elasticsearch/data",
      "--name",
      this.containerName,
      "-e",
      "discovery.type=single-node",
      "-e",
      "xpack.security.enabled=false",
      "-e",
      "ES_JAVA_OPTS=-Xms512m -Xmx512m",
      this.image,
    ];
    const result = spawnSync("docker", args, { stdio: "inherit" });
    if (result.error || result.status !== 0) {
      console.error(`[fail] could not start ${this.containerName}`);
      return false;
    }
    return true;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exit(new ElasticsearchStarter().start() ? 0 : 1);
}
