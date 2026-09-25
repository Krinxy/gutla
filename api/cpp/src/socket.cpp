#include "socket.hpp"

#include <stdexcept>

#ifdef _WIN32
#include <ws2tcpip.h>
#pragma comment(lib, "ws2_32.lib")
#else
#include <arpa/inet.h>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>
#endif

namespace {
#ifdef _WIN32
constexpr native_socket_t kInvalidSocket = INVALID_SOCKET;
#else
constexpr native_socket_t kInvalidSocket = -1;
#endif
}

void Socket::initializePlatform() {
#ifdef _WIN32
    WSADATA wsaData;
    WSAStartup(MAKEWORD(2, 2), &wsaData);
#endif
}

void Socket::shutdownPlatform() {
#ifdef _WIN32
    WSACleanup();
#endif
}

Socket::Socket() : handle_(kInvalidSocket) {}

Socket::Socket(native_socket_t handle) : handle_(handle) {}

Socket::~Socket() {
    close();
}

Socket::Socket(Socket&& other) noexcept : handle_(other.handle_) {
    other.handle_ = kInvalidSocket;
}

Socket& Socket::operator=(Socket&& other) noexcept {
    if (this != &other) {
        close();
        handle_ = other.handle_;
        other.handle_ = kInvalidSocket;
    }
    return *this;
}

void Socket::close() {
    if (handle_ == kInvalidSocket) {
        return;
    }
#ifdef _WIN32
    closesocket(handle_);
#else
    ::close(handle_);
#endif
    handle_ = kInvalidSocket;
}

void Socket::bindAndListen(const std::string& host, int port, int backlog) {
    handle_ = socket(AF_INET, SOCK_STREAM, 0);
    if (handle_ == kInvalidSocket) {
        throw std::runtime_error("failed to create socket");
    }

    sockaddr_in address{};
    address.sin_family = AF_INET;
    address.sin_port = htons(static_cast<uint16_t>(port));
    address.sin_addr.s_addr = (host == "0.0.0.0") ? INADDR_ANY : inet_addr(host.c_str());

    if (bind(handle_, reinterpret_cast<sockaddr*>(&address), sizeof(address)) != 0) {
        throw std::runtime_error("failed to bind socket");
    }
    if (listen(handle_, backlog) != 0) {
        throw std::runtime_error("failed to listen on socket");
    }
}

Socket Socket::accept() {
    native_socket_t clientHandle = ::accept(handle_, nullptr, nullptr);
    if (clientHandle == kInvalidSocket) {
        throw std::runtime_error("failed to accept connection");
    }
    return Socket(clientHandle);
}

std::string Socket::receiveLine() {
    std::string line;
    char buffer[1];
    while (recv(handle_, buffer, 1, 0) == 1) {
        if (buffer[0] == '\n') {
            break;
        }
        if (buffer[0] != '\r') {
            line += buffer[0];
        }
    }
    return line;
}

void Socket::sendAll(const std::string& data) {
    size_t sent = 0;
    while (sent < data.size()) {
        int result = send(handle_, data.data() + sent, static_cast<int>(data.size() - sent), 0);
        if (result <= 0) {
            break;
        }
        sent += static_cast<size_t>(result);
    }
}
