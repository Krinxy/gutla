// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.time.Instant;
import java.util.List;
import java.util.Map;
import java.util.regex.Pattern;

public class FlightStateMapper {
    private final Map<String, FlightWatchlistEntry> watchlist;
    private final Pattern airlineCallsign;
    private final double businessMinAltitudeMeters;
    private final double businessMinVelocity;

    public FlightStateMapper(Map<String, FlightWatchlistEntry> watchlist) {
        this.watchlist = watchlist;
        this.airlineCallsign = Pattern.compile("^[A-Z]{3}[0-9]{1,4}[A-Z]{0,2}$");
        this.businessMinAltitudeMeters = 6000;
        this.businessMinVelocity = 150;
    }

    private double number(List<Object> state, int index, double fallback) {
        if (index >= state.size() || !(state.get(index) instanceof Number value)) {
            return fallback;
        }
        return value.doubleValue();
    }

    private String text(List<Object> state, int index) {
        if (index >= state.size() || state.get(index) == null) {
            return "";
        }
        return state.get(index).toString().trim();
    }

    private String kindForCategory(int category) {
        return switch (category) {
            case 2 -> "light";
            case 3 -> "small_jet";
            case 4, 5, 6 -> "airliner";
            case 8 -> "helicopter";
            default -> "";
        };
    }

    private String kindForCallsign(String callsign, double altitudeMeters, double velocity) {
        if (callsign.isEmpty()) {
            return "other";
        }
        if (airlineCallsign.matcher(callsign).matches()) {
            return "airliner";
        }
        if (altitudeMeters >= businessMinAltitudeMeters && velocity >= businessMinVelocity) {
            return "business_jet";
        }
        return "other";
    }

    private String resolveKind(FlightWatchlistEntry watched, int category, String callsign, double altitudeMeters, double velocity) {
        if (watched != null) {
            return watched.kind;
        }
        String byCategory = kindForCategory(category);
        return byCategory.isEmpty() ? kindForCallsign(callsign, altitudeMeters, velocity) : byCategory;
    }

    public FlightObservation map(List<Object> state, Instant fetchedAt) {
        if (state.size() < 17 || !(state.get(5) instanceof Number) || !(state.get(6) instanceof Number)) {
            return null;
        }
        String icao24 = text(state, 0).toLowerCase();
        int category = (int) number(state, 17, 0);
        FlightWatchlistEntry watched = watchlist.get(icao24);
        String callsign = text(state, 1);
        double altitude = number(state, 7, 0);
        double velocity = number(state, 9, 0);
        String kind = resolveKind(watched, category, callsign, altitude, velocity);
        String label = watched != null ? watched.label : "";
        return new FlightObservation(
                fetchedAt,
                icao24,
                callsign,
                text(state, 2),
                number(state, 5, 0),
                number(state, 6, 0),
                altitude,
                Boolean.TRUE.equals(state.get(8)),
                velocity,
                number(state, 10, 0),
                number(state, 11, 0),
                category,
                kind,
                label);
    }
}
