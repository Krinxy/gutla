#pragma once

#include "health_handler.hpp"
#include "settings.hpp"
#include "socket.hpp"

class Application {
public:
    explicit Application(const Settings& settings);

    void run();

private:
    void handleConnection(Socket client);

    const Settings& settings_;
    HealthHandler healthHandler_;
    Socket listenSocket_;
};
