#pragma once

#include <string>

class HealthResponse {
public:
    HealthResponse(std::string service, std::string status, std::string version, std::string environment,
                    std::string mode);

    std::string toJson() const;

private:
    std::string service_;
    std::string status_;
    std::string version_;
    std::string environment_;
    std::string mode_;
};
