#pragma once

#include <string>

class Settings {
public:
    Settings();

    std::string repoRoot;
    std::string serviceName;
    std::string apiPrefix;
    std::string apiVersion;
    std::string host;
    int port;
    std::string environment;
    std::string mode;

private:
    std::string resolveRepoRoot() const;
};
