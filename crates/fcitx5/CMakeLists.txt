# fcitx5 addon: the Rust engine (static library built with cargo) plus a
# small C++ frontend. The candidate window is fcitx5's own UI (classicui).
cmake_minimum_required(VERSION 3.16)
project(sekkai-fcitx5 VERSION 0.1.0 LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_VISIBILITY_PRESET hidden)

include(GNUInstallDirs)
find_package(Fcitx5Core 5.0.0 REQUIRED)
find_package(Threads REQUIRED)

set(SEKKAI_DATADIR "${CMAKE_INSTALL_FULL_DATADIR}/sekkai" CACHE PATH "Where system.dict and the zenz model are installed")

if(DEFINED ENV{CARGO_TARGET_DIR})
    set(CARGO_TARGET_DIR "$ENV{CARGO_TARGET_DIR}")
else()
    set(CARGO_TARGET_DIR "${CMAKE_BINARY_DIR}/cargo")
endif()
set(SEKKAI_RUST_LIB "${CARGO_TARGET_DIR}/release/libsweet_fcitx5.a")

add_custom_target(sekkai_rust
    COMMAND ${CMAKE_COMMAND} -E env
        "CARGO_TARGET_DIR=${CARGO_TARGET_DIR}"
        "SEKKAI_DATADIR=${SEKKAI_DATADIR}"
        cargo build --release --locked -p sweet-fcitx5
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
    BYPRODUCTS "${SEKKAI_RUST_LIB}"
    USES_TERMINAL
    COMMENT "Building the Rust engine")

add_library(sekkai MODULE cpp/engine.cpp)
add_dependencies(sekkai sekkai_rust)
set_target_properties(sekkai PROPERTIES PREFIX "")
target_link_libraries(sekkai PRIVATE Fcitx5::Core "${SEKKAI_RUST_LIB}" Threads::Threads ${CMAKE_DL_LIBS} m)
# Keep the Rust symbols private to the module.
target_link_options(sekkai PRIVATE "LINKER:--exclude-libs,ALL" "LINKER:--as-needed")

configure_file(data/sekkai-addon.conf.in "${CMAKE_CURRENT_BINARY_DIR}/sekkai-addon.conf" @ONLY)
install(TARGETS sekkai DESTINATION "${CMAKE_INSTALL_LIBDIR}/fcitx5")
install(FILES "${CMAKE_CURRENT_BINARY_DIR}/sekkai-addon.conf"
    DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/addon" RENAME sekkai.conf)
install(FILES data/sekkai.conf DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/inputmethod")
