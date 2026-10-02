// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public class FlightWatchlistLoader {
    public Map<String, FlightWatchlistEntry> load(Path path) {
        Map<String, FlightWatchlistEntry> entries = new HashMap<>();
        if (!Files.exists(path)) {
            return entries;
        }
        try {
            List<String> lines = Files.readAllLines(path);
            for (int index = 1; index < lines.size(); index++) {
                String[] fields = lines.get(index).split(",", -1);
                if (fields.length < 3 || fields[0].isBlank()) {
                    continue;
                }
                entries.put(fields[0].trim().toLowerCase(), new FlightWatchlistEntry(fields[1].trim(), fields[2].trim()));
            }
        } catch (IOException error) {
            return entries;
        }
        return entries;
    }
}
