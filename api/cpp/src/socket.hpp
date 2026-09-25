#pragma once

#include <string>

#ifdef _WIN32
#include <winsock2.h>
using native_socket_t = SOCKET;
#else
using native_socket_t = int;
#endif

class Socket {
public:
    Socket();
    explicit Socket(native_socket_t handle);
    ~Socket();

    Socket(const Socket&) = delete;
    Socket& operator=(const Socket&) = delete;
    Socket(Socket&& other) noexcept;
    Socket& operator=(Socket&& other) noexcept;

    static void initializePlatform();
    static void shutdownPlatform();

    void bindAndListen(const std::string& host, int port, int backlog);
    Socket accept();
    std::string receiveLine();
    void sendAll(const std::string& data);
    void close();

private:
    native_socket_t handle_;
};
