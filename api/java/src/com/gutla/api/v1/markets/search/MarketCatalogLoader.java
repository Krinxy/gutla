// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api.v1.markets.search;

import com.gutla.api.v1.dto.MarketInstrument;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class MarketCatalogLoader {
    private void addField(Map<String, String> fields, String line) {
        int separatorIndex = line.indexOf(':');
        if (separatorIndex < 0) {
            return;
        }
        String key = line.substring(0, separatorIndex).trim();
        String value = line.substring(separatorIndex + 1).trim();
        fields.put(key, value);
    }

    private MarketInstrument toInstrument(Map<String, String> fields) {
        return new MarketInstrument(
                fields.get("symbol"),
                fields.get("name"),
                fields.get("category"),
                fields.get("exchange")
        );
    }

    public List<MarketInstrument> load(Path path) throws IOException {
        List<MarketInstrument> instruments = new ArrayList<>();
        Map<String, String> current = null;
        for (String line : Files.readAllLines(path)) {
            String trimmed = line.trim();
            if (trimmed.isEmpty() || trimmed.equals("instruments:")) {
                continue;
            }
            if (trimmed.startsWith("- ")) {
                if (current != null) {
                    instruments.add(toInstrument(current));
                }
                current = new LinkedHashMap<>();
                addField(current, trimmed.substring(2));
                continue;
            }
            if (current != null) {
                addField(current, trimmed);
            }
        }
        if (current != null) {
            instruments.add(toInstrument(current));
        }
        return instruments;
    }
}
