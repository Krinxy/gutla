// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
package com.gutla.api.v1.markets.search;

import com.gutla.api.Settings;
import com.sun.net.httpserver.HttpContext;
import com.sun.net.httpserver.HttpServer;

public class MarketSearchRouter {
    private final Settings settings;
    private final MarketSearchHandler handler;

    public MarketSearchRouter(Settings settings) {
        this.settings = settings;
        this.handler = new MarketSearchHandler(settings);
    }

    public HttpContext register(HttpServer server) {
        return server.createContext(settings.apiPrefix + "/v1/markets/search", handler);
    }
}
