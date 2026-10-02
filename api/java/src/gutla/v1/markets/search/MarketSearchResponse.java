// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package gutla.v1.markets.search;

import java.util.List;

public class MarketSearchResponse {
    public final List<MarketInstrument> results;
    public final List<String> categories;

    public MarketSearchResponse(List<MarketInstrument> results, List<String> categories) {
        this.results = results;
        this.categories = categories;
    }

    private String resultsJson() {
        StringBuilder builder = new StringBuilder("[");
        for (int index = 0; index < results.size(); index++) {
            if (index > 0) {
                builder.append(",");
            }
            builder.append(results.get(index).toJson());
        }
        return builder.append("]").toString();
    }

    private String categoriesJson() {
        StringBuilder builder = new StringBuilder("[");
        for (int index = 0; index < categories.size(); index++) {
            if (index > 0) {
                builder.append(",");
            }
            builder.append("\"").append(categories.get(index)).append("\"");
        }
        return builder.append("]").toString();
    }

    public String toJson() {
        return "{\"results\":" + resultsJson() + ",\"categories\":" + categoriesJson() + "}";
    }
}
