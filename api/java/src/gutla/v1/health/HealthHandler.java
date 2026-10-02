package gutla.v1.health;

import gutla.JsonResponse;
import gutla.Settings;
import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpHandler;

import java.io.IOException;

public class HealthHandler implements HttpHandler {
    private final Settings settings;
    private final JsonResponse jsonResponse;

    public HealthHandler(Settings settings) {
        this.settings = settings;
        this.jsonResponse = new JsonResponse();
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
        jsonResponse.write(exchange, 200, response.toJson());
    }
}
