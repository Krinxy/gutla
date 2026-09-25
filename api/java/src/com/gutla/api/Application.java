package com.gutla.api;

import com.gutla.api.v1.health.HealthHandler;
import com.sun.net.httpserver.HttpServer;

import java.io.IOException;
import java.net.InetSocketAddress;

public class Application {
    private final Settings settings;
    private final HttpServer server;

    public Application(Settings settings) throws IOException {
        this.settings = settings;
        this.server = HttpServer.create(new InetSocketAddress(settings.host, settings.port), 0);
        this.server.createContext(settings.apiPrefix + "/v1/health", new HealthHandler(settings));
    }

    public void run() {
        server.start();
        System.out.println("gutla-api-java listening on " + settings.host + ":" + settings.port);
    }
}
