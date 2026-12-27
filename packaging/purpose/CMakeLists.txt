cmake_minimum_required(VERSION 3.16)
project(sharedrop-purpose-plugin LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 REQUIRED COMPONENTS Core)
find_package(KF6Purpose REQUIRED)
find_package(KF6CoreAddons REQUIRED)

add_library(sharedropplugin MODULE sharedropplugin.cpp)
# Purpose loads plugins by exact file name; upstream plugins have no "lib" prefix.
set_target_properties(sharedropplugin PROPERTIES PREFIX "")
target_link_libraries(sharedropplugin PRIVATE Qt6::Core KF6::Purpose KF6::CoreAddons)

include(GNUInstallDirs)
install(TARGETS sharedropplugin
    LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR}/qt6/plugins/kf6/purpose)

# Headless load/behavior test for the plugin (built but not installed).
add_executable(sharedropplugintest plugintest.cpp)
target_link_libraries(sharedropplugintest PRIVATE Qt6::Core KF6::Purpose KF6::CoreAddons)
