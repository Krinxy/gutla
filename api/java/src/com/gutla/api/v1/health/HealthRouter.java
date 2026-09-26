// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
package com.gutla.api.v1.health;

import com.gutla.api.Settings;
import com.sun.net.httpserver.HttpContext;
import com.sun.net.httpserver.HttpServer;

public class HealthRouter {
    private final Settings settings;
    private final HealthHandler handler;

    public HealthRouter(Settings settings) {
        this.settings = settings;
        this.handler = new HealthHandler(settings);
    }

    public HttpContext register(HttpServer server) {
        return server.createContext(settings.apiPrefix + "/v1/health", handler);
    }
}
