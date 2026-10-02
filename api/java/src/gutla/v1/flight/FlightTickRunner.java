// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import gutla.Settings;

import java.io.IOException;
import java.time.Duration;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;

public class FlightTickRunner {
    private final Settings settings;
    private final OpenSkyConnector connector;
    private final FlightRecordStore store;
    private final FlightStateMapper mapper;
    private final Duration minimumInterval;

    public FlightTickRunner(Settings settings, OpenSkyConnector connector, FlightRecordStore store, FlightStateMapper mapper) {
        this.settings = settings;
        this.connector = connector;
        this.store = store;
        this.mapper = mapper;
        this.minimumInterval = Duration.ofMinutes(settings.flightMinTickIntervalMinutes);
    }

    public boolean isCoolingDown() throws IOException {
        Instant latest = store.getLatestFetchTime();
        return latest != null && Duration.between(latest, Instant.now()).compareTo(minimumInterval) < 0;
    }

    private boolean shouldStore(FlightObservation observation) {
        return observation.kind.equals("private_jet") || !observation.onGround;
    }

    public synchronized int run() throws IOException, InterruptedException {
        if (isCoolingDown()) {
            return -1;
        }
        double[] box = settings.flightBoundingBox;
        List<List<Object>> states = connector.getStates(box[0], box[1], box[2], box[3]);
        Instant fetchedAt = connector.getLastResponseTime();
        List<FlightObservation> observations = new ArrayList<>();
        for (List<Object> state : states) {
            FlightObservation observation = mapper.map(state, fetchedAt);
            if (observation != null && shouldStore(observation)) {
                observations.add(observation);
            }
        }
        store.addObservations(observations);
        return observations.size();
    }
}
