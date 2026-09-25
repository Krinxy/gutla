package com.gutla.api.v1.dto;

public class HealthResponse {
    public final String service;
    public final String status;
    public final String version;
    public final String environment;
    public final String mode;

    public HealthResponse(String service, String status, String version, String environment, String mode) {
        this.service = service;
        this.status = status;
        this.version = version;
        this.environment = environment;
        this.mode = mode;
    }

    public String toJson() {
        return "{"
                + "\"service\":\"" + service + "\","
                + "\"status\":\"" + status + "\","
                + "\"version\":\"" + version + "\","
                + "\"environment\":\"" + environment + "\","
                + "\"mode\":\"" + mode + "\""
                + "}";
    }
}
