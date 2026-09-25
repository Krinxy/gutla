// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api;

import com.gutla.api.search.ElasticsearchConnector;
import com.gutla.api.v1.dto.MarketInstrument;
import com.gutla.api.v1.markets.search.MarketCatalogLoader;
import com.gutla.api.v1.markets.search.MarketCatalogRepository;

import java.nio.file.Path;
import java.util.List;

public class SearchSeedRunner {
    private final Settings settings;
    private final Path catalogPath;
    private final ElasticsearchConnector connector;

    public SearchSeedRunner() {
        this.settings = new Settings();
        this.catalogPath = settings.repoRoot.resolve("api/java/config/market_catalog.yaml");
        this.connector = new ElasticsearchConnector(settings.elasticsearchUrl);
    }

    private List<MarketInstrument> loadInstruments() throws Exception {
        return new MarketCatalogLoader().load(catalogPath);
    }

    public int run() throws Exception {
        List<MarketInstrument> instruments = loadInstruments();
        System.out.println("seeding " + instruments.size() + " instruments into elasticsearch at " + settings.elasticsearchUrl);
        connector.connect(60, 2);
        MarketCatalogRepository repository = new MarketCatalogRepository(connector);
        repository.addInstruments(instruments);
        System.out.println("done");
        return 0;
    }

    public static void main(String[] args) throws Exception {
        System.exit(new SearchSeedRunner().run());
    }
}
