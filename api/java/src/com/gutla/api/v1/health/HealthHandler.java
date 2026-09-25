package com.gutla.api.v1.health;

import com.gutla.api.Settings;
import com.gutla.api.v1.dto.HealthResponse;
import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpHandler;

import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

public class HealthHandler implements HttpHandler {
    private final Settings settings;

    public HealthHandler(Settings settings) {
        this.settings = settings;
    }

    @Override
    public void handle(HttpExchange exchange) throws IOException {
        HealthResponse response = new HealthResponse(
                settings.serviceName,
                "ok",
                settings.apiVersion,
                settings.environment,
                settings.mode
        );
        byte[] body = response.toJson().getBytes(StandardCharsets.UTF_8);
        exchange.getResponseHeaders().add("Content-Type", "application/json");
        exchange.sendResponseHeaders(200, body.length);
        try (OutputStream output = exchange.getResponseBody()) {
            output.write(body);
        }
    }
}
