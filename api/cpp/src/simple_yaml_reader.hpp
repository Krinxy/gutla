#pragma once

#include <map>
#include <string>

class SimpleYamlReader {
public:
    std::map<std::string, std::string> read(const std::string& path) const;
};
