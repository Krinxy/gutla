// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.time.Instant;

public class FlightObservation {
    public final Instant fetchedAt;
    public final String icao24;
    public final String callsign;
    public final String originCountry;
    public final double longitude;
    public final double latitude;
    public final double altitudeMeters;
    public final boolean onGround;
    public final double velocityMetersPerSecond;
    public final double trackDegrees;
    public final double verticalRateMetersPerSecond;
    public final int category;
    public final String kind;
    public final String label;

    public FlightObservation(
            Instant fetchedAt,
            String icao24,
            String callsign,
            String originCountry,
            double longitude,
            double latitude,
            double altitudeMeters,
            boolean onGround,
            double velocityMetersPerSecond,
            double trackDegrees,
            double verticalRateMetersPerSecond,
            int category,
            String kind,
            String label
    ) {
        this.fetchedAt = fetchedAt;
        this.icao24 = icao24;
        this.callsign = callsign;
        this.originCountry = originCountry;
        this.longitude = longitude;
        this.latitude = latitude;
        this.altitudeMeters = altitudeMeters;
        this.onGround = onGround;
        this.velocityMetersPerSecond = velocityMetersPerSecond;
        this.trackDegrees = trackDegrees;
        this.verticalRateMetersPerSecond = verticalRateMetersPerSecond;
        this.category = category;
        this.kind = kind;
        this.label = label;
    }
}
