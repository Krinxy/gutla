// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.util.List;

public class FlightTrack {
    public final FlightObservation latest;
    public final List<FlightTrackPoint> trail;

    public FlightTrack(FlightObservation latest, List<FlightTrackPoint> trail) {
        this.latest = latest;
        this.trail = trail;
    }
}
