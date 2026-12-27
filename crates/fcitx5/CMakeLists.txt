# fcitx5 addon: the Rust engine (static library built with cargo) plus a
# small C++ frontend. The candidate window is fcitx5's own UI (classicui).
cmake_minimum_required(VERSION 3.16)
project(fluentim-fcitx5 VERSION 0.1.0 LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_VISIBILITY_PRESET hidden)

include(GNUInstallDirs)
find_package(Fcitx5Core 5.0.0 REQUIRED)
find_package(Threads REQUIRED)

set(FLUENTIM_DATADIR "${CMAKE_INSTALL_FULL_DATADIR}/fluentim" CACHE PATH "Where the Mitsume bundle (mitsume-v1-nano) is installed")

if(DEFINED ENV{CARGO_TARGET_DIR})
    set(CARGO_TARGET_DIR "$ENV{CARGO_TARGET_DIR}")
else()
    set(CARGO_TARGET_DIR "${CMAKE_BINARY_DIR}/cargo")
endif()
set(FLUENTIM_RUST_LIB "${CARGO_TARGET_DIR}/release/libfluentim_fcitx5.a")

add_custom_target(fluentim_rust
    COMMAND ${CMAKE_COMMAND} -E env
        "CARGO_TARGET_DIR=${CARGO_TARGET_DIR}"
        "FLUENTIM_DATADIR=${FLUENTIM_DATADIR}"
        cargo build --release --locked -p fluentim-fcitx5
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
    BYPRODUCTS "${FLUENTIM_RUST_LIB}"
    USES_TERMINAL
    COMMENT "Building the Rust engine")

add_library(fluentim MODULE cpp/engine.cpp)
add_dependencies(fluentim fluentim_rust)
set_target_properties(fluentim PROPERTIES PREFIX "")
# The Rust static library carries Mitsume's ggml (ggml, ggml-base, ggml-cpu and
# mitsume-ggml's bridge, static, no OpenMP); ggml's C++ needs libstdc++, libm
# and pthreads.
target_link_libraries(fluentim PRIVATE Fcitx5::Core "${FLUENTIM_RUST_LIB}" Threads::Threads ${CMAKE_DL_LIBS} stdc++ m)
# Keep the Rust and ggml symbols private to the module.
target_link_options(fluentim PRIVATE "LINKER:--exclude-libs,ALL" "LINKER:--as-needed")

configure_file(data/fluentim-addon.conf.in "${CMAKE_CURRENT_BINARY_DIR}/fluentim-addon.conf" @ONLY)
install(TARGETS fluentim DESTINATION "${CMAKE_INSTALL_LIBDIR}/fcitx5")
install(FILES "${CMAKE_CURRENT_BINARY_DIR}/fluentim-addon.conf"
    DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/addon" RENAME fluentim.conf)
install(FILES data/fluentim.conf DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/inputmethod")
# The icon of the input method (Icon=fluentim): the logo (docs/logo), the
# small one with thicker lines at 16 to 24 px.
set(FLUENTIM_LOGO "${CMAKE_CURRENT_SOURCE_DIR}/../../docs/logo")
install(FILES "${FLUENTIM_LOGO}/fluentim-icon.svg"
    DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps" RENAME fluentim.svg)
foreach(size 16x16 22x22 24x24)
    install(FILES "${FLUENTIM_LOGO}/fluentim-icon-small.svg"
        DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/${size}/apps" RENAME fluentim.svg)
endforeach()
# The mode icons the engine returns as the sub mode icon (subModeIconImpl), so
# the tray shows the mode: fluentim-hiragana when on (あ), fluentim-alpha when
# off (A). Same sizes as above.
foreach(mode hiragana alpha)
    install(FILES "${FLUENTIM_LOGO}/fluentim-${mode}.svg"
        DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps")
    foreach(size 16x16 22x22 24x24)
        install(FILES "${FLUENTIM_LOGO}/fluentim-${mode}-small.svg"
            DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/${size}/apps" RENAME fluentim-${mode}.svg)
    endforeach()
endforeach()
