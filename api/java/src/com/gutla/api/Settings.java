// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
package com.gutla.api;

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
    }

    private Path resolveRepoRoot() {
        String appRoot = System.getenv("GUTLA_APP_ROOT");
        if (appRoot != null && !appRoot.isEmpty()) {
            return Paths.get(appRoot);
        }
        return Paths.get("").toAbsolutePath().resolve("../..").normalize();
    }
}
