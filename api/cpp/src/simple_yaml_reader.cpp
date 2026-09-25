#include "simple_yaml_reader.hpp"

#include <fstream>
#include <sstream>

namespace {
std::string trim(const std::string& value) {
    size_t start = value.find_first_not_of(" \t");
    size_t end = value.find_last_not_of(" \t");
    if (start == std::string::npos) {
        return "";
    }
    return value.substr(start, end - start + 1);
}
}

std::map<std::string, std::string> SimpleYamlReader::read(const std::string& path) const {
    std::map<std::string, std::string> values;
    std::ifstream file(path);
    if (!file.is_open()) {
        return values;
    }

    std::string line;
    while (std::getline(file, line)) {
        std::string trimmed = trim(line);
        if (trimmed.empty() || trimmed[0] == '#') {
            continue;
        }
        size_t separatorIndex = trimmed.find(':');
        if (separatorIndex == std::string::npos) {
            continue;
        }
        std::string key = trim(trimmed.substr(0, separatorIndex));
        std::string value = trim(trimmed.substr(separatorIndex + 1));
        size_t commentIndex = value.find(" #");
        if (commentIndex != std::string::npos) {
            value = trim(value.substr(0, commentIndex));
        }
        values[key] = value;
    }
    return values;
}
