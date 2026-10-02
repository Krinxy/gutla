// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.time.Instant;

public class FlightTrackPoint {
    public final Instant time;
    public final double latitude;
    public final double longitude;

    public FlightTrackPoint(Instant time, double latitude, double longitude) {
        this.time = time;
        this.latitude = latitude;
        this.longitude = longitude;
    }
}
