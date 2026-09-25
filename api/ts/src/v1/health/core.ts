import type { IncomingMessage, ServerResponse } from "node:http";
import type { Settings } from "../../settings.js";
import type { HealthResponse } from "../dto/healthResponse.js";

export class HealthHandler {
  private readonly settings: Settings;

  constructor(settings: Settings) {
    this.settings = settings;
  }

  handle(_req: IncomingMessage, res: ServerResponse): void {
    const body: HealthResponse = {
      service: this.settings.serviceName,
      status: "ok",
      version: this.settings.apiVersion,
      environment: this.settings.environment,
      mode: this.settings.mode,
    };
    res.writeHead(200, { "Content-Type": "application/json" });
    res.end(JSON.stringify(body));
  }
}
