// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api.v1.markets.search;

import com.gutla.api.Settings;
import com.gutla.api.json.SimpleJsonWriter;
import com.gutla.api.search.ElasticsearchConnector;
import com.gutla.api.v1.dto.MarketSearchResponse;
import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpHandler;

import java.io.IOException;
import java.io.OutputStream;
import java.net.URLDecoder;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;

public class MarketSearchHandler implements HttpHandler {
    private final ElasticsearchConnector connector;
    private final SimpleJsonWriter jsonWriter;
    private MarketCatalogRepository repository;

    public MarketSearchHandler(Settings settings) {
        this.connector = new ElasticsearchConnector(settings.elasticsearchUrl);
        this.jsonWriter = new SimpleJsonWriter();
        this.repository = null;
    }

    private Map<String, String> parseQueryParams(String rawQuery) {
        Map<String, String> params = new HashMap<>();
        if (rawQuery == null || rawQuery.isBlank()) {
            return params;
        }
        for (String pair : rawQuery.split("&")) {
            int separatorIndex = pair.indexOf('=');
            if (separatorIndex < 0) {
                continue;
            }
            String key = URLDecoder.decode(pair.substring(0, separatorIndex), StandardCharsets.UTF_8);
            String value = URLDecoder.decode(pair.substring(separatorIndex + 1), StandardCharsets.UTF_8);
            params.put(key, value);
        }
        return params;
    }

    private MarketCatalogRepository resolveRepository() throws IOException, InterruptedException {
        if (repository == null) {
            connector.connect(3, 1);
            repository = new MarketCatalogRepository(connector);
        }
        return repository;
    }

    private String describe(Throwable error) {
        String message = error.getMessage();
        return message != null ? message : error.getClass().getSimpleName();
    }

    private void writeResponse(HttpExchange exchange, int statusCode, String body) throws IOException {
        byte[] bytes = body.getBytes(StandardCharsets.UTF_8);
        exchange.getResponseHeaders().add("Content-Type", "application/json");
        exchange.sendResponseHeaders(statusCode, bytes.length);
        try (OutputStream output = exchange.getResponseBody()) {
            output.write(bytes);
        }
    }

    @Override
    public void handle(HttpExchange exchange) throws IOException {
        Map<String, String> params = parseQueryParams(exchange.getRequestURI().getRawQuery());
        String query = params.get("q");
        String category = params.get("category");

        try {
            MarketCatalogRepository catalog = resolveRepository();
            MarketSearchResponse response = new MarketSearchResponse(
                    catalog.getInstruments(query, category, 50),
                    catalog.getCategories()
            );
            writeResponse(exchange, 200, response.toJson());
        } catch (InterruptedException error) {
            Thread.currentThread().interrupt();
            writeResponse(exchange, 503, jsonWriter.write(Map.of("detail", "elasticsearch unavailable")));
        } catch (IOException error) {
            writeResponse(exchange, 503, jsonWriter.write(Map.of("detail", describe(error))));
        } catch (RuntimeException error) {
            writeResponse(exchange, 500, jsonWriter.write(Map.of("detail", describe(error))));
        }
    }
}
