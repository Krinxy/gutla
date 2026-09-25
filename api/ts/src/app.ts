import { createServer, type Server, type IncomingMessage, type ServerResponse } from "node:http";
import { Settings } from "./settings.js";
import { HealthHandler } from "./v1/health/core.js";

export class Application {
  private readonly settings: Settings;
  private readonly healthHandler: HealthHandler;
  readonly server: Server;

  constructor(settings: Settings) {
    this.settings = settings;
    this.healthHandler = new HealthHandler(settings);
    this.server = createServer((req, res) => this.route(req, res));
  }

  private route(req: IncomingMessage, res: ServerResponse): void {
    if (req.url === `${this.settings.apiPrefix}/v1/health` && req.method === "GET") {
      this.healthHandler.handle(req, res);
      return;
    }
    res.writeHead(404, { "Content-Type": "application/json" });
    res.end(JSON.stringify({ error: "not found" }));
  }
}
