// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
package gutla;

import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.List;
import java.util.Map;

public class Settings {
    public final Path repoRoot;
    public final String serviceName;
    public final String apiPrefix;
    public final String apiVersion;
    public final String host;
    public final int port;
    public final String environment;
    public final String mode;
    public final String elasticsearchUrl;
    public final List<String> corsOrigins;
    public final Path dataDir;
    public final String openskyBaseUrl;
    public final boolean flightTickEnabled;
    public final int flightTickMinutes;
    public final int flightMinTickIntervalMinutes;
    public final double[] flightBoundingBox;
    public final int flightRetentionDays;
    public final int flightMaxAircraft;
    public final int flightRequestTimeoutSeconds;

    public Settings() {
        SimpleYamlReader reader = new SimpleYamlReader();
        this.repoRoot = resolveRepoRoot();

        Map<String, String> department = reader.read(repoRoot.resolve("api/java/config/config.yaml"));
        Map<String, String> root = reader.read(repoRoot.resolve("config/config.yaml"));

        this.serviceName = department.getOrDefault("service_name", "gutla-api-java");
        this.apiPrefix = department.getOrDefault("api_prefix", "/java/api");
        this.apiVersion = department.getOrDefault("api_version", "v1");
        this.host = department.getOrDefault("host", "0.0.0.0");
        this.port = Integer.parseInt(department.getOrDefault("port", "8094"));
        this.environment = root.getOrDefault("environment", "dev");
        this.mode = root.getOrDefault("mode", "mock");
        this.elasticsearchUrl = System.getenv().getOrDefault("GUTLA_ELASTICSEARCH_URL", "http://localhost:9200");
        this.corsOrigins = Arrays.asList(
                department.getOrDefault("cors_origins", "http://localhost:1420,tauri://localhost").split(",")
        );
        this.dataDir = new DataDirectory().resolve();
        this.openskyBaseUrl = System.getenv().getOrDefault("GUTLA_OPENSKY_URL", "https://opensky-network.org/api");
        this.flightTickEnabled = Boolean.parseBoolean(department.getOrDefault("flight_tick_enabled", "false"));
        this.flightTickMinutes = Integer.parseInt(department.getOrDefault("flight_tick_minutes", "60"));
        this.flightMinTickIntervalMinutes = Integer.parseInt(department.getOrDefault("flight_min_tick_interval_minutes", "10"));
        this.flightBoundingBox = Arrays.stream(department.getOrDefault("flight_bbox", "35.0,-11.0,61.0,31.0").split(","))
                .mapToDouble(value -> Double.parseDouble(value.trim()))
                .toArray();
        this.flightRetentionDays = Integer.parseInt(department.getOrDefault("flight_retention_days", "14"));
        this.flightMaxAircraft = Integer.parseInt(department.getOrDefault("flight_max_aircraft", "400"));
        this.flightRequestTimeoutSeconds = Integer.parseInt(department.getOrDefault("flight_request_timeout_seconds", "180"));
    }

    private Path resolveRepoRoot() {
        String appRoot = System.getenv("GUTLA_APP_ROOT");
        if (appRoot != null && !appRoot.isEmpty()) {
            return Paths.get(appRoot);
        }
        return Paths.get("").toAbsolutePath().resolve("../..").normalize();
    }
}
