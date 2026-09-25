// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api.v1.markets.search;

import com.gutla.api.Settings;
import com.sun.net.httpserver.HttpServer;

public class MarketSearchRouter {
    private final Settings settings;
    private final MarketSearchHandler handler;

    public MarketSearchRouter(Settings settings) {
        this.settings = settings;
        this.handler = new MarketSearchHandler(settings);
    }

    public void register(HttpServer server) {
        server.createContext(settings.apiPrefix + "/v1/markets/search", handler);
    }
}
