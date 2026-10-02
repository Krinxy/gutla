// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package gutla.v1.markets.search;

import gutla.JsonResponse;
import gutla.QueryParams;
import gutla.Settings;
import gutla.json.SimpleJsonWriter;
import gutla.search.ElasticsearchConnector;
import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpHandler;

import java.io.IOException;
import java.util.Map;

public class MarketSearchHandler implements HttpHandler {
    private final ElasticsearchConnector connector;
    private final SimpleJsonWriter jsonWriter;
    private final QueryParams queryParams;
    private final JsonResponse jsonResponse;
    private MarketCatalogRepository repository;

    public MarketSearchHandler(Settings settings) {
        this.connector = new ElasticsearchConnector(settings.elasticsearchUrl);
        this.jsonWriter = new SimpleJsonWriter();
        this.queryParams = new QueryParams();
        this.jsonResponse = new JsonResponse();
        this.repository = null;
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

    @Override
    public void handle(HttpExchange exchange) throws IOException {
        Map<String, String> params = queryParams.parse(exchange.getRequestURI().getRawQuery());
        String query = params.get("q");
        String category = params.get("category");

        try {
            MarketCatalogRepository catalog = resolveRepository();
            MarketSearchResponse response = new MarketSearchResponse(
                    catalog.getInstruments(query, category, 50),
                    catalog.getCategories()
            );
            jsonResponse.write(exchange, 200, response.toJson());
        } catch (InterruptedException error) {
            Thread.currentThread().interrupt();
            jsonResponse.write(exchange, 503, jsonWriter.write(Map.of("detail", "elasticsearch unavailable")));
        } catch (IOException error) {
            jsonResponse.write(exchange, 503, jsonWriter.write(Map.of("detail", describe(error))));
        } catch (RuntimeException error) {
            jsonResponse.write(exchange, 500, jsonWriter.write(Map.of("detail", describe(error))));
        }
    }
}
