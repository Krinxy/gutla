// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import gutla.json.SimpleJsonWriter;

import java.time.Instant;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class FlightTracksResponse {
    public final Instant fetchedAt;
    public final List<FlightKindCount> kinds;
    public final List<FlightTrack> aircraft;
    private final SimpleJsonWriter jsonWriter;

    public FlightTracksResponse(Instant fetchedAt, List<FlightKindCount> kinds, List<FlightTrack> aircraft) {
        this.fetchedAt = fetchedAt;
        this.kinds = kinds;
        this.aircraft = aircraft;
        this.jsonWriter = new SimpleJsonWriter();
    }

    private Map<String, Object> kindToMap(FlightKindCount entry) {
        Map<String, Object> map = new LinkedHashMap<>();
        map.put("kind", entry.kind);
        map.put("label", entry.label);
        map.put("count", entry.count);
        return map;
    }

    private Map<String, Object> pointToMap(FlightTrackPoint point) {
        Map<String, Object> map = new LinkedHashMap<>();
        map.put("time", point.time.toString());
        map.put("lat", point.latitude);
        map.put("lng", point.longitude);
        return map;
    }

    private Map<String, Object> trackToMap(FlightTrack track) {
        FlightObservation latest = track.latest;
        List<Object> trail = new ArrayList<>();
        for (FlightTrackPoint point : track.trail) {
            trail.add(pointToMap(point));
        }
        Map<String, Object> map = new LinkedHashMap<>();
        map.put("icao24", latest.icao24);
        map.put("callsign", latest.callsign);
        map.put("country", latest.originCountry);
        map.put("kind", latest.kind);
        map.put("label", latest.label);
        map.put("lat", latest.latitude);
        map.put("lng", latest.longitude);
        map.put("heading_degrees", latest.trackDegrees);
        map.put("altitude_m", latest.altitudeMeters);
        map.put("velocity_ms", latest.velocityMetersPerSecond);
        map.put("on_ground", latest.onGround);
        map.put("trail", trail);
        return map;
    }

    public String toJson() {
        List<Object> kindMaps = new ArrayList<>();
        for (FlightKindCount entry : kinds) {
            kindMaps.add(kindToMap(entry));
        }
        List<Object> trackMaps = new ArrayList<>();
        for (FlightTrack track : aircraft) {
            trackMaps.add(trackToMap(track));
        }
        Map<String, Object> root = new LinkedHashMap<>();
        root.put("fetched_at", fetchedAt == null ? null : fetchedAt.toString());
        root.put("kinds", kindMaps);
        root.put("aircraft", trackMaps);
        return jsonWriter.write(root);
    }
}
