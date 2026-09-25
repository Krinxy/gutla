#include "health_handler.hpp"

#include "health_response.hpp"

HealthHandler::HealthHandler(const Settings& settings)
    : settings_(settings), healthPath_(settings.apiPrefix + "/v1/health") {}

bool HealthHandler::matches(const std::string& requestLine) const {
    return requestLine.rfind("GET " + healthPath_ + " ", 0) == 0;
}

std::string HealthHandler::buildResponse() const {
    HealthResponse body(settings_.serviceName, "ok", settings_.apiVersion, settings_.environment, settings_.mode);
    std::string json = body.toJson();
    return "HTTP/1.1 200 OK\r\n"
           "Content-Type: application/json\r\n"
           "Content-Length: " +
           std::to_string(json.size()) +
           "\r\n"
           "Connection: close\r\n"
           "\r\n" +
           json;
}
