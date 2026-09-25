// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api.v1.markets.search;

import com.gutla.api.search.ElasticsearchConnector;
import com.gutla.api.v1.dto.MarketInstrument;

import java.io.IOException;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class MarketCatalogRepository {
    private final ElasticsearchConnector connector;
    private final String indexName;

    public MarketCatalogRepository(ElasticsearchConnector connector) {
        this.connector = connector;
        this.indexName = "gutla-market-catalog";
    }

    private Map<String, Object> mapping() {
        Map<String, Object> properties = new LinkedHashMap<>();
        properties.put("symbol", Map.of("type", "search_as_you_type"));
        properties.put("name", Map.of("type", "search_as_you_type"));
        properties.put("category", Map.of("type", "keyword"));
        properties.put("exchange", Map.of("type", "keyword"));
        return Map.of("properties", properties);
    }

    private MarketInstrument toInstrument(Map<String, Object> source) {
        return new MarketInstrument(
                String.valueOf(source.get("symbol")),
                String.valueOf(source.get("name")),
                String.valueOf(source.get("category")),
                String.valueOf(source.get("exchange"))
        );
    }

    @SuppressWarnings("unchecked")
    public List<MarketInstrument> getInstruments(String query, String category, int size) throws IOException, InterruptedException {
        List<Object> must = new ArrayList<>();
        if (query != null && !query.isBlank()) {
            Map<String, Object> multiMatch = new LinkedHashMap<>();
            multiMatch.put("query", query);
            multiMatch.put("type", "bool_prefix");
            multiMatch.put("fields", List.of("symbol^3", "symbol._2gram^3", "symbol._3gram^3", "name", "name._2gram", "name._3gram"));
            must.add(Map.of("multi_match", multiMatch));
        }
        if (category != null && !category.isBlank()) {
            must.add(Map.of("term", Map.of("category", category)));
        }
        Map<String, Object> queryClause = must.isEmpty() ? Map.of("match_all", Map.of()) : Map.of("bool", Map.of("must", must));
        Map<String, Object> body = new LinkedHashMap<>();
        body.put("query", queryClause);
        body.put("size", size);

        Map<String, Object> response = connector.search(indexName, body);
        Map<String, Object> hitsWrapper = (Map<String, Object>) response.get("hits");
        List<Object> hits = (List<Object>) hitsWrapper.get("hits");
        List<MarketInstrument> results = new ArrayList<>();
        for (Object hit : hits) {
            Map<String, Object> hitMap = (Map<String, Object>) hit;
            Map<String, Object> source = (Map<String, Object>) hitMap.get("_source");
            results.add(toInstrument(source));
        }
        return results;
    }

    @SuppressWarnings("unchecked")
    public List<String> getCategories() throws IOException, InterruptedException {
        Map<String, Object> body = new LinkedHashMap<>();
        body.put("size", 0);
        body.put("aggs", Map.of("categories", Map.of("terms", Map.of("field", "category", "size", 20))));

        Map<String, Object> response = connector.search(indexName, body);
        Map<String, Object> aggregations = (Map<String, Object>) response.get("aggregations");
        Map<String, Object> categories = (Map<String, Object>) aggregations.get("categories");
        List<Object> buckets = (List<Object>) categories.get("buckets");
        List<String> names = new ArrayList<>();
        for (Object bucket : buckets) {
            Map<String, Object> bucketMap = (Map<String, Object>) bucket;
            names.add(String.valueOf(bucketMap.get("key")));
        }
        return names;
    }

    public void addInstruments(List<MarketInstrument> instruments) throws IOException, InterruptedException {
        if (!connector.indexExists(indexName)) {
            connector.createIndex(indexName, mapping());
        }
        for (MarketInstrument instrument : instruments) {
            Map<String, Object> document = new LinkedHashMap<>();
            document.put("symbol", instrument.symbol);
            document.put("name", instrument.name);
            document.put("category", instrument.category);
            document.put("exchange", instrument.exchange);
            connector.indexDocument(indexName, instrument.symbol, document);
        }
        connector.refresh(indexName);
    }
}
