#include "settings.hpp"

#include <cstdlib>
#include <filesystem>

#include "simple_yaml_reader.hpp"

namespace fs = std::filesystem;

std::string Settings::resolveRepoRoot() const {
    const char* appRoot = std::getenv("GUTLA_APP_ROOT");
    if (appRoot != nullptr && appRoot[0] != '\0') {
        return std::string(appRoot);
    }
    fs::path current = fs::current_path();
    return (current / ".." / "..").lexically_normal().string();
}

Settings::Settings() {
    repoRoot = resolveRepoRoot();

    SimpleYamlReader reader;
    auto department = reader.read((fs::path(repoRoot) / "api" / "cpp" / "config" / "config.yaml").string());
    auto root = reader.read((fs::path(repoRoot) / "config" / "config.yaml").string());

    auto getOr = [](const std::map<std::string, std::string>& values, const std::string& key,
                     const std::string& fallback) {
        auto it = values.find(key);
        return it != values.end() ? it->second : fallback;
    };

    serviceName = getOr(department, "service_name", "gutla-api-cpp");
    apiPrefix = getOr(department, "api_prefix", "/cpp/api");
    apiVersion = getOr(department, "api_version", "v1");
    host = getOr(department, "host", "0.0.0.0");
    port = std::stoi(getOr(department, "port", "8095"));
    environment = getOr(root, "environment", "dev");
    mode = getOr(root, "mode", "mock");
}
