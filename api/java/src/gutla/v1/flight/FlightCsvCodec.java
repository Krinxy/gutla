// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

public class FlightCsvCodec {
    public final String header;

    public FlightCsvCodec() {
        this.header = "fetched_at,icao24,callsign,origin_country,longitude,latitude,altitude_m,on_ground,velocity_ms,track_deg,vertical_rate_ms,category,kind,label";
    }

    private String quote(String value) {
        if (value.contains(",") || value.contains("\"") || value.contains("\n")) {
            return "\"" + value.replace("\"", "\"\"") + "\"";
        }
        return value;
    }

    private String number(double value) {
        return String.format(Locale.ROOT, "%.5f", value);
    }

    private List<String> split(String line) {
        List<String> fields = new ArrayList<>();
        StringBuilder current = new StringBuilder();
        boolean quoted = false;
        for (int index = 0; index < line.length(); index++) {
            char symbol = line.charAt(index);
            if (quoted) {
                if (symbol == '"' && index + 1 < line.length() && line.charAt(index + 1) == '"') {
                    current.append('"');
                    index++;
                } else if (symbol == '"') {
                    quoted = false;
                } else {
                    current.append(symbol);
                }
            } else if (symbol == '"') {
                quoted = true;
            } else if (symbol == ',') {
                fields.add(current.toString());
                current.setLength(0);
            } else {
                current.append(symbol);
            }
        }
        fields.add(current.toString());
        return fields;
    }

    public String encode(FlightObservation observation) {
        return String.join(",",
                observation.fetchedAt.toString(),
                observation.icao24,
                quote(observation.callsign),
                quote(observation.originCountry),
                number(observation.longitude),
                number(observation.latitude),
                number(observation.altitudeMeters),
                String.valueOf(observation.onGround),
                number(observation.velocityMetersPerSecond),
                number(observation.trackDegrees),
                number(observation.verticalRateMetersPerSecond),
                String.valueOf(observation.category),
                observation.kind,
                quote(observation.label));
    }

    public FlightObservation decode(String line) {
        List<String> fields = split(line);
        if (fields.size() < 14) {
            return null;
        }
        try {
            return new FlightObservation(
                    Instant.parse(fields.get(0)),
                    fields.get(1),
                    fields.get(2),
                    fields.get(3),
                    Double.parseDouble(fields.get(4)),
                    Double.parseDouble(fields.get(5)),
                    Double.parseDouble(fields.get(6)),
                    Boolean.parseBoolean(fields.get(7)),
                    Double.parseDouble(fields.get(8)),
                    Double.parseDouble(fields.get(9)),
                    Double.parseDouble(fields.get(10)),
                    Integer.parseInt(fields.get(11)),
                    fields.get(12),
                    fields.get(13));
        } catch (RuntimeException error) {
            return null;
        }
    }
}
