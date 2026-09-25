cmake_minimum_required(VERSION 3.16)
project(gutla_api_cpp CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_executable(gutla-api-cpp
    src/main.cpp
    src/socket.cpp
    src/settings.cpp
    src/simple_yaml_reader.cpp
    src/health_response.cpp
    src/health_handler.cpp
    src/application.cpp
)

target_include_directories(gutla-api-cpp PRIVATE src)

if(WIN32)
    target_link_libraries(gutla-api-cpp PRIVATE ws2_32)
endif()
