// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.io.IOException;
import java.time.Duration;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

public class FlightTracksRepository {
    private final FlightRecordStore store;
    private final Map<String, String> kindLabels;

    public FlightTracksRepository(FlightRecordStore store) {
        this.store = store;
        this.kindLabels = new LinkedHashMap<>();
        kindLabels.put("private_jet", "Private jets (watchlist)");
        kindLabels.put("business_jet", "Business jets (guess)");
        kindLabels.put("airliner", "Airliners");
        kindLabels.put("small_jet", "Small jets");
        kindLabels.put("light", "Light aircraft");
        kindLabels.put("helicopter", "Helicopters");
        kindLabels.put("other", "Other");
    }

    private Instant latestTime(List<FlightObservation> observations) {
        Instant latest = null;
        for (FlightObservation observation : observations) {
            if (latest == null || observation.fetchedAt.isAfter(latest)) {
                latest = observation.fetchedAt;
            }
        }
        return latest;
    }

    private List<FlightKindCount> countKinds(List<FlightObservation> latestRows) {
        List<FlightKindCount> counts = new ArrayList<>();
        for (Map.Entry<String, String> entry : kindLabels.entrySet()) {
            int count = (int) latestRows.stream().filter(row -> row.kind.equals(entry.getKey())).count();
            counts.add(new FlightKindCount(entry.getKey(), entry.getValue(), count));
        }
        return counts;
    }

    private int kindRank(String kind) {
        int index = 0;
        for (String known : kindLabels.keySet()) {
            if (known.equals(kind)) {
                return index;
            }
            index++;
        }
        return index;
    }

    public FlightTracksResponse getTracks(int hours, Set<String> kinds, int maxAircraft) throws IOException {
        List<FlightObservation> window = store.getObservations(Instant.now().minus(Duration.ofHours(hours)));
        Instant latestTime = latestTime(window);
        if (latestTime == null) {
            return new FlightTracksResponse(null, countKinds(List.of()), List.of());
        }
        final Instant newest = latestTime;
        List<FlightObservation> latestRows = window.stream().filter(row -> row.fetchedAt.equals(newest)).toList();

        Map<String, TreeMap<Instant, FlightTrackPoint>> trails = new LinkedHashMap<>();
        for (FlightObservation row : window) {
            trails.computeIfAbsent(row.icao24, key -> new TreeMap<>())
                    .put(row.fetchedAt, new FlightTrackPoint(row.fetchedAt, row.latitude, row.longitude));
        }

        List<FlightObservation> selected = new ArrayList<>(latestRows.stream()
                .filter(row -> kinds.isEmpty() || kinds.contains(row.kind))
                .sorted(Comparator.comparingInt((FlightObservation row) -> kindRank(row.kind)).thenComparing(row -> row.icao24))
                .limit(maxAircraft)
                .toList());

        List<FlightTrack> tracks = new ArrayList<>();
        for (FlightObservation row : selected) {
            tracks.add(new FlightTrack(row, new ArrayList<>(trails.get(row.icao24).values())));
        }
        return new FlightTracksResponse(newest, countKinds(latestRows), tracks);
    }
}
