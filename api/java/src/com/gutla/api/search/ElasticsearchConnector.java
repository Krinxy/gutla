// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api.search;

import com.gutla.api.json.SimpleJsonReader;
import com.gutla.api.json.SimpleJsonWriter;

import java.io.IOException;
import java.net.URI;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.Map;

public class ElasticsearchConnector {
    private final String baseUrl;
    private final HttpClient client;
    private final SimpleJsonReader jsonReader;
    private final SimpleJsonWriter jsonWriter;

    public ElasticsearchConnector(String baseUrl) {
        this.baseUrl = baseUrl;
        this.client = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(5)).build();
        this.jsonReader = new SimpleJsonReader();
        this.jsonWriter = new SimpleJsonWriter();
    }

    private String sendJson(String method, String url, Map<String, Object> body) throws IOException, InterruptedException {
        String payload = jsonWriter.write(body);
        HttpRequest request = HttpRequest.newBuilder(URI.create(url))
                .header("Content-Type", "application/json")
                .method(method, HttpRequest.BodyPublishers.ofString(payload))
                .build();
        HttpResponse<String> response = client.send(request, HttpResponse.BodyHandlers.ofString());
        if (response.statusCode() >= 300) {
            throw new IOException("elasticsearch " + method + " " + url + " failed with status " + response.statusCode() + ": " + response.body());
        }
        return response.body();
    }

    public boolean ping() {
        try {
            HttpRequest request = HttpRequest.newBuilder(URI.create(baseUrl)).GET().build();
            HttpResponse<String> response = client.send(request, HttpResponse.BodyHandlers.ofString());
            return response.statusCode() == 200;
        } catch (IOException | InterruptedException error) {
            return false;
        }
    }

    public void connect(int waitSeconds, int pollIntervalSeconds) throws IOException, InterruptedException {
        long deadline = System.currentTimeMillis() + waitSeconds * 1000L;
        while (System.currentTimeMillis() < deadline) {
            if (ping()) {
                return;
            }
            Thread.sleep(pollIntervalSeconds * 1000L);
        }
        throw new IOException("elasticsearch at " + baseUrl + " did not become reachable within " + waitSeconds + "s");
    }

    public boolean indexExists(String index) throws IOException, InterruptedException {
        HttpRequest request = HttpRequest.newBuilder(URI.create(baseUrl + "/" + index))
                .method("HEAD", HttpRequest.BodyPublishers.noBody())
                .build();
        HttpResponse<Void> response = client.send(request, HttpResponse.BodyHandlers.discarding());
        return response.statusCode() == 200;
    }

    public void createIndex(String index, Map<String, Object> mappings) throws IOException, InterruptedException {
        sendJson("PUT", baseUrl + "/" + index, Map.of("mappings", mappings));
    }

    private String encodePathSegment(String value) {
        return URLEncoder.encode(value, StandardCharsets.UTF_8).replace("+", "%20");
    }

    public void indexDocument(String index, String id, Map<String, Object> document) throws IOException, InterruptedException {
        sendJson("PUT", baseUrl + "/" + index + "/_doc/" + encodePathSegment(id), document);
    }

    public void refresh(String index) throws IOException, InterruptedException {
        HttpRequest request = HttpRequest.newBuilder(URI.create(baseUrl + "/" + index + "/_refresh"))
                .POST(HttpRequest.BodyPublishers.noBody())
                .build();
        client.send(request, HttpResponse.BodyHandlers.discarding());
    }

    @SuppressWarnings("unchecked")
    public Map<String, Object> search(String index, Map<String, Object> queryBody) throws IOException, InterruptedException {
        String responseBody = sendJson("POST", baseUrl + "/" + index + "/_search", queryBody);
        return (Map<String, Object>) jsonReader.parse(responseBody);
    }
}
