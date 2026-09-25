package com.gutla.api;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;

public class SimpleYamlReader {
    public Map<String, String> read(Path path) {
        Map<String, String> values = new HashMap<>();
        if (!Files.exists(path)) {
            return values;
        }
        try {
            for (String line : Files.readAllLines(path)) {
                String trimmed = line.trim();
                if (trimmed.isEmpty() || trimmed.startsWith("#")) {
                    continue;
                }
                int separatorIndex = trimmed.indexOf(':');
                if (separatorIndex < 0) {
                    continue;
                }
                String key = trimmed.substring(0, separatorIndex).trim();
                String value = trimmed.substring(separatorIndex + 1).trim();
                int commentIndex = value.indexOf(" #");
                if (commentIndex >= 0) {
                    value = value.substring(0, commentIndex).trim();
                }
                values.put(key, value);
            }
        } catch (IOException error) {
            return values;
        }
        return values;
    }
}
