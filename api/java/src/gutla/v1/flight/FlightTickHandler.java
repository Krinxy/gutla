// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpHandler;
import gutla.JsonResponse;
import gutla.json.SimpleJsonWriter;

import java.io.IOException;
import java.util.Map;

public class FlightTickHandler implements HttpHandler {
    private final FlightTickScheduler scheduler;
    private final JsonResponse jsonResponse;
    private final SimpleJsonWriter jsonWriter;

    public FlightTickHandler(FlightTickScheduler scheduler) {
        this.scheduler = scheduler;
        this.jsonResponse = new JsonResponse();
        this.jsonWriter = new SimpleJsonWriter();
    }

    private String describe(Throwable error) {
        String message = error.getMessage();
        return message != null ? message : error.getClass().getSimpleName();
    }

    @Override
    public void handle(HttpExchange exchange) throws IOException {
        if (!"POST".equals(exchange.getRequestMethod())) {
            jsonResponse.write(exchange, 405, jsonWriter.write(Map.of("detail", "use POST")));
            return;
        }
        try {
            String status = scheduler.submit();
            jsonResponse.write(exchange, 202, jsonWriter.write(Map.of("status", status, "stored", 0)));
        } catch (IOException error) {
            jsonResponse.write(exchange, 503, jsonWriter.write(Map.of("detail", describe(error))));
        }
    }
}
