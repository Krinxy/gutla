#include "application.hpp"
#include "settings.hpp"
#include "socket.hpp"

class Main {
public:
    void run() {
        Socket::initializePlatform();
        Settings settings;
        Application application(settings);
        application.run();
        Socket::shutdownPlatform();
    }
};

int main() {
    Main().run();
    return 0;
}
