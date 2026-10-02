// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-02
// ---
const { spawnSync } = require("node:child_process");

class TailwindBuild {
    constructor() {
        this.command = "pnpm";
        this.args = ["dlx", "@tailwindcss/cli", "-i", "styles/globals.css", "-o", "styles/tailwind.css"];
    }

    run() {
        const result = spawnSync(this.command, this.args, { stdio: "inherit", shell: true });
        process.exit(result.status === null ? 1 : result.status);
    }
}

new TailwindBuild().run();
