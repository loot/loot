cmake_minimum_required(VERSION 3.24)
if(POLICY CMP0135)
    cmake_policy(SET CMP0135 NEW)
endif()
if(POLICY CMP0167)
    cmake_policy(SET CMP0167 NEW)
endif()
project(loot_cxx VERSION "0.29.2")

if(MSVC)
    set(LOOT_CXX_FILENAME "loot_cxx.lib")
else()
    set(LOOT_CXX_FILENAME "libloot_cxx.a")
endif()

if(CMAKE_CROSSCOMPILING AND NOT DEFINED RUST_TARGET)
    if(WIN32 AND MINGW AND CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(RUST_TARGET "x86_64-pc-windows-gnu")
    elseif(WIN32 AND MINGW AND CMAKE_SIZEOF_VOID_P EQUAL 4)
        set(RUST_TARGET "i686-pc-windows-gnu")
    else()
        message(FATAL_ERROR "Cross-compiling without RUST_TARGET set, and an appropriate value could not be set automatically!")
    endif()
endif()

if(DEFINED RUST_TARGET)
    message(STATUS "Building for Rust target ${RUST_TARGET}")
    set(TARGET_PATH "${PROJECT_SOURCE_DIR}/../../target/${RUST_TARGET}")
else()
    set(TARGET_PATH "${PROJECT_SOURCE_DIR}/../../target")
endif()

set(CARGO_COMMAND cargo build -p loot-cxx
    $<$<NOT:$<CONFIG:Debug>>:--release>
    $<$<AND:$<CONFIG:Debug>,$<PLATFORM_ID:Windows>>:--config>
    $<$<AND:$<CONFIG:Debug>,$<PLATFORM_ID:Windows>>:${PROJECT_SOURCE_DIR}/.cargo/msvc-debug-config.toml>
    $<$<BOOL:${RUST_TARGET}>:--target>
    $<$<BOOL:${RUST_TARGET}>:${RUST_TARGET}>)

# Force LTO to be disabled when building the first layer of the C++ wrapper,
# as it may be enabled by default, and if so that leads to undefined symbols
# in the C++ wrapper's shared library. It's not enough to just pass -fno-lto
# when building loot-cxx itself, it also needs to be passed when building
# the cxx crate, as otherwise there will be missing cxxbridge symbols.
if(CMAKE_CXX_COMPILER_ID STREQUAL "GNU" OR CMAKE_CXX_COMPILER_ID STREQUAL "Clang")
    set(CARGO_COMMAND ${CMAKE_COMMAND} -E env --modify "CXXFLAGS=string_append: -fno-lto" -- ${CARGO_COMMAND})
endif()

add_custom_target(loot_cargo
    COMMAND ${CARGO_COMMAND}
    # Windows builds fail since Rust v1.100.0 because the symlink file that cxx
    # writes contains a forward slash path separator (because it uses the
    # OUT_DIR value provided by cargo, which includes the forward slash) and
    # that causes Windows to be unable to resolve the symlink, so #include
    # directives fail.
    # To work around that, the fix-symlink.cmake script rewrites the symlink to
    # use backslash separators on Windows.
    COMMAND ${CMAKE_COMMAND}
        -D SYMLINK_PATH="${TARGET_PATH}/cxxbridge/loot-cxx/src/lib.rs.h"
        -P "${PROJECT_SOURCE_DIR}/cmake/fix-symlink.cmake"
    WORKING_DIRECTORY ${PROJECT_SOURCE_DIR}
    BYPRODUCTS
        "${TARGET_PATH}/$<IF:$<CONFIG:Debug>,debug,release>/${LOOT_CXX_FILENAME}"
        "${TARGET_PATH}/cxxbridge/loot-cxx/src/lib.rs.cc"
        "${TARGET_PATH}/cxxbridge/loot-cxx/src/lib.rs.h"
        "${TARGET_PATH}/cxxbridge/rust/cxx.h"
)

add_library(loot_cxx INTERFACE)
add_dependencies(loot_cxx loot_cargo)

target_link_libraries(loot_cxx INTERFACE
    optimized "${TARGET_PATH}/release/${LOOT_CXX_FILENAME}"
    debug "${TARGET_PATH}/debug/${LOOT_CXX_FILENAME}")
target_include_directories(loot_cxx INTERFACE "${TARGET_PATH}/cxxbridge")

if(WIN32)
    target_link_libraries(loot_cxx INTERFACE ntdll ws2_32 bcrypt synchronization)
endif()
