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
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

public class FlightTickScheduler {
    private final Settings settings;
    private final FlightTickRunner runner;
    private final FlightRecordStore store;
    private final ScheduledExecutorService executor;
    private final AtomicBoolean busy;

    public FlightTickScheduler(Settings settings, FlightTickRunner runner, FlightRecordStore store) {
        this.settings = settings;
        this.runner = runner;
        this.store = store;
        this.busy = new AtomicBoolean(false);
        this.executor = Executors.newSingleThreadScheduledExecutor(task -> {
            Thread thread = new Thread(task, "flight-tick");
            thread.setDaemon(true);
            return thread;
        });
    }

    private long initialDelaySeconds() {
        try {
            Instant latest = store.getLatestFetchTime();
            if (latest == null) {
                return 0;
            }
            long elapsed = Duration.between(latest, Instant.now()).toSeconds();
            return Math.max(0, settings.flightTickMinutes * 60L - elapsed);
        } catch (IOException error) {
            return 0;
        }
    }

    private void tick() {
        try {
            int stored = runner.run();
            System.out.println(stored < 0 ? "flight tick skipped, last record is recent" : "flight tick stored " + stored + " observations");
        } catch (IOException error) {
            System.err.println("flight tick failed: " + error.getMessage());
        } catch (InterruptedException error) {
            Thread.currentThread().interrupt();
        } catch (RuntimeException error) {
            System.err.println("flight tick failed: " + error);
        } finally {
            busy.set(false);
        }
    }

    private void scheduledTick() {
        if (busy.compareAndSet(false, true)) {
            tick();
        }
    }

    public String submit() throws IOException {
        if (busy.get()) {
            return "running";
        }
        if (runner.isCoolingDown()) {
            return "skipped";
        }
        if (!busy.compareAndSet(false, true)) {
            return "running";
        }
        executor.execute(this::tick);
        return "queued";
    }

    public void start() {
        executor.scheduleAtFixedRate(this::scheduledTick, initialDelaySeconds(), settings.flightTickMinutes * 60L, TimeUnit.SECONDS);
    }
}
