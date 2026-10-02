// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import com.sun.net.httpserver.HttpContext;
import com.sun.net.httpserver.HttpServer;
import gutla.Settings;

import java.util.List;

public class FlightRouter {
    private final Settings settings;
    private final FlightRecordStore store;
    private final FlightTickRunner runner;
    private final FlightTracksHandler tracksHandler;
    private final FlightTickHandler tickHandler;
    private final FlightTickScheduler scheduler;

    public FlightRouter(Settings settings) {
        this.settings = settings;
        this.store = new FlightRecordStore(settings.dataDir.resolve("flight"), settings.flightRetentionDays);
        FlightWatchlistLoader loader = new FlightWatchlistLoader();
        FlightStateMapper mapper = new FlightStateMapper(loader.load(settings.repoRoot.resolve("api/java/config/flight_watchlist.csv")));
        this.runner = new FlightTickRunner(settings, new OpenSkyConnector(settings.openskyBaseUrl, settings.flightRequestTimeoutSeconds), store, mapper);
        this.tracksHandler = new FlightTracksHandler(new FlightTracksRepository(store), settings.flightMaxAircraft, settings.flightRetentionDays * 24);
        this.scheduler = new FlightTickScheduler(settings, runner, store);
        this.tickHandler = new FlightTickHandler(scheduler);
    }

    public FlightTickRunner getRunner() {
        return runner;
    }

    public List<HttpContext> register(HttpServer server) {
        if (settings.flightTickEnabled) {
            scheduler.start();
        }
        return List.of(
                server.createContext(settings.apiPrefix + "/v1/flight/tracks", tracksHandler),
                server.createContext(settings.apiPrefix + "/v1/flight/tick", tickHandler));
    }
}
