// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpHandler;
import gutla.JsonResponse;
import gutla.QueryParams;
import gutla.json.SimpleJsonWriter;

import java.io.IOException;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;

public class FlightTracksHandler implements HttpHandler {
    private final FlightTracksRepository repository;
    private final QueryParams queryParams;
    private final JsonResponse jsonResponse;
    private final SimpleJsonWriter jsonWriter;
    private final int maxAircraft;
    private final int maxHours;

    public FlightTracksHandler(FlightTracksRepository repository, int maxAircraft, int maxHours) {
        this.repository = repository;
        this.queryParams = new QueryParams();
        this.jsonResponse = new JsonResponse();
        this.jsonWriter = new SimpleJsonWriter();
        this.maxAircraft = maxAircraft;
        this.maxHours = maxHours;
    }

    private int parseHours(String raw) {
        try {
            return Math.max(1, Math.min(maxHours, Integer.parseInt(raw)));
        } catch (NumberFormatException error) {
            return 6;
        }
    }

    private Set<String> parseKinds(String raw) {
        if (raw == null || raw.isBlank()) {
            return new HashSet<>();
        }
        return new HashSet<>(Arrays.asList(raw.split(",")));
    }

    @Override
    public void handle(HttpExchange exchange) throws IOException {
        Map<String, String> params = queryParams.parse(exchange.getRequestURI().getRawQuery());
        try {
            FlightTracksResponse response = repository.getTracks(parseHours(params.get("hours")), parseKinds(params.get("kinds")), maxAircraft);
            jsonResponse.write(exchange, 200, response.toJson());
        } catch (IOException error) {
            jsonResponse.write(exchange, 500, jsonWriter.write(Map.of("detail", String.valueOf(error.getMessage()))));
        }
    }
}
