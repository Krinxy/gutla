import { Settings } from "./settings.js";
import { Application } from "./app.js";

class Main {
  private readonly settings: Settings;
  private readonly application: Application;

  constructor() {
    this.settings = new Settings();
    this.application = new Application(this.settings);
  }

  run(): void {
    this.application.server.listen(this.settings.port, this.settings.host, () => {
      console.log(`gutla-api-ts listening on ${this.settings.host}:${this.settings.port}`);
    });
  }
}

new Main().run();
