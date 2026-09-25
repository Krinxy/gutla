#include "application.hpp"

#include <iostream>

Application::Application(const Settings& settings) : settings_(settings), healthHandler_(settings) {
    listenSocket_.bindAndListen(settings_.host, settings_.port, 16);
}

void Application::run() {
    std::cout << "gutla-api-cpp listening on " << settings_.host << ":" << settings_.port << std::endl;
    while (true) {
        Socket client = listenSocket_.accept();
        handleConnection(std::move(client));
    }
}

void Application::handleConnection(Socket client) {
    std::string requestLine = client.receiveLine();
    if (healthHandler_.matches(requestLine)) {
        client.sendAll(healthHandler_.buildResponse());
    } else {
        std::string body = "{\"error\":\"not found\"}";
        client.sendAll("HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nContent-Length: " +
                        std::to_string(body.size()) + "\r\nConnection: close\r\n\r\n" + body);
    }
}
