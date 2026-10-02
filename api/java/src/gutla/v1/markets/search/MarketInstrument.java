// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package gutla.v1.markets.search;

public class MarketInstrument {
    public final String symbol;
    public final String name;
    public final String category;
    public final String exchange;

    public MarketInstrument(String symbol, String name, String category, String exchange) {
        this.symbol = symbol;
        this.name = name;
        this.category = category;
        this.exchange = exchange;
    }

    public String toJson() {
        return "{"
                + "\"symbol\":\"" + symbol + "\","
                + "\"name\":\"" + name + "\","
                + "\"category\":\"" + category + "\","
                + "\"exchange\":\"" + exchange + "\""
                + "}";
    }
}
