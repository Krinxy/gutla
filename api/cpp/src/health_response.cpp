#include "health_response.hpp"

HealthResponse::HealthResponse(std::string service, std::string status, std::string version,
                                std::string environment, std::string mode)
    : service_(std::move(service)),
      status_(std::move(status)),
      version_(std::move(version)),
      environment_(std::move(environment)),
      mode_(std::move(mode)) {}

std::string HealthResponse::toJson() const {
    return "{"
           "\"service\":\"" +
           service_ +
           "\","
           "\"status\":\"" +
           status_ +
           "\","
           "\"version\":\"" +
           version_ +
           "\","
           "\"environment\":\"" +
           environment_ +
           "\","
           "\"mode\":\"" +
           mode_ + "\"" + "}";
}
