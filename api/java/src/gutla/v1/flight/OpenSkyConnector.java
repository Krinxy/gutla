// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import gutla.json.SimpleJsonReader;

import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.time.Instant;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;

public class OpenSkyConnector {
    private final String baseUrl;
    private final HttpClient client;
    private final SimpleJsonReader jsonReader;
    private final long timeoutSeconds;
    private Instant lastResponseTime;

    public OpenSkyConnector(String baseUrl, long timeoutSeconds) {
        this.baseUrl = baseUrl;
        this.client = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(10)).build();
        this.jsonReader = new SimpleJsonReader();
        this.timeoutSeconds = timeoutSeconds;
        this.lastResponseTime = null;
    }

    private String statesUrl(double latMin, double lonMin, double latMax, double lonMax) {
        return String.format(Locale.ROOT, "%s/states/all?lamin=%s&lomin=%s&lamax=%s&lomax=%s&extended=1", baseUrl, latMin, lonMin, latMax, lonMax);
    }

    private String send(String url) throws IOException, InterruptedException {
        HttpRequest request = HttpRequest.newBuilder(URI.create(url)).GET().build();
        HttpResponse<String> response;
        try {
            response = client.sendAsync(request, HttpResponse.BodyHandlers.ofString()).get(timeoutSeconds, TimeUnit.SECONDS);
        } catch (TimeoutException error) {
            throw new IOException("opensky did not answer within " + timeoutSeconds + "s");
        } catch (ExecutionException error) {
            throw new IOException("opensky request failed: " + error.getCause());
        }
        if (response.statusCode() == 429) {
            String retryAfter = response.headers().firstValue("X-Rate-Limit-Retry-After-Seconds").orElse("unknown");
            throw new IOException("opensky rate limit reached, retry after " + retryAfter + "s");
        }
        if (response.statusCode() >= 300) {
            throw new IOException("opensky GET " + url + " failed with status " + response.statusCode());
        }
        return response.body();
    }

    public Instant getLastResponseTime() {
        return lastResponseTime;
    }

    @SuppressWarnings("unchecked")
    public List<List<Object>> getStates(double latMin, double lonMin, double latMax, double lonMax) throws IOException, InterruptedException {
        Object parsed = jsonReader.parse(send(statesUrl(latMin, lonMin, latMax, lonMax)));
        Map<String, Object> root = (Map<String, Object>) parsed;
        Object time = root.get("time");
        lastResponseTime = time instanceof Number seconds ? Instant.ofEpochSecond(seconds.longValue()) : Instant.now();
        List<List<Object>> states = new ArrayList<>();
        if (root.get("states") instanceof List<?> rows) {
            for (Object row : rows) {
                if (row instanceof List<?> state) {
                    states.add((List<Object>) state);
                }
            }
        }
        return states;
    }
}
