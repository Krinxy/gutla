// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
package com.gutla.api;

import com.gutla.api.v1.health.HealthRouter;
import com.gutla.api.v1.markets.search.MarketSearchRouter;
import com.sun.net.httpserver.HttpServer;

import java.io.IOException;
import java.net.InetSocketAddress;

public class Application {
    private final Settings settings;
    private final HttpServer server;
    private final HealthRouter health;
    private final MarketSearchRouter marketSearch;

    public Application(Settings settings) throws IOException {
        this.settings = settings;
        this.server = HttpServer.create(new InetSocketAddress(settings.host, settings.port), 0);
        this.health = new HealthRouter(settings);
        this.marketSearch = new MarketSearchRouter(settings);
        CorsFilter corsFilter = new CorsFilter(settings.corsOrigins);
        health.register(server).getFilters().add(corsFilter);
        marketSearch.register(server).getFilters().add(corsFilter);
    }

    public void run() {
        server.start();
        System.out.println("gutla-api-java listening on " + settings.host + ":" + settings.port);
    }
}
