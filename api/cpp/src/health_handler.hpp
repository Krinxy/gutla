#pragma once

#include <string>

#include "settings.hpp"

class HealthHandler {
public:
    explicit HealthHandler(const Settings& settings);

    bool matches(const std::string& requestLine) const;
    std::string buildResponse() const;

private:
    const Settings& settings_;
    std::string healthPath_;
};
