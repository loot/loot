##############################
# Dependencies
##############################

find_package(Qt6 6.4 COMPONENTS Widgets Network Test REQUIRED)

set(BUILD_GMOCK OFF)
set(gtest_force_shared_crt ON)
FetchContent_Declare(
    GTest
    URL "https://github.com/google/googletest/archive/refs/tags/v1.18.0.tar.gz"
    URL_HASH "SHA256=6e3191c1455468b3fc35a417fb565c1c5071aee1b7e7f85e30cf48a98d37d8b5"
    FIND_PACKAGE_ARGS)

FetchContent_Declare(
    testing-plugins
    URL "https://github.com/Ortham/testing-plugins/archive/1.6.2.tar.gz"
    URL_HASH "SHA256=f6e5b55e2669993ab650ba470424b725d1fab71ace979134a77de3373bd55620")

FetchContent_MakeAvailable(GTest testing-plugins)


##############################
# General Settings
##############################

set(LOOT_SRC_TESTS_GUI_CPP_FILES
    "${CMAKE_SOURCE_DIR}/src/tests/gui/main.cpp")

set(LOOT_SRC_TESTS_GUI_H_FILES
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/change_count_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/game/detection_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/game/game_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/game/game_settings_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/game/games_manager_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/game/group_node_positions_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/game/helpers_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/loot_paths_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/state/loot_settings_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/qt/helpers_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/qt/tasks/tasks_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/helpers_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/sourced_message_test.h"
    "${CMAKE_SOURCE_DIR}/src/tests/gui/test_helpers.h"
    "${CMAKE_SOURCE_DIR}/src/tests/common_game_test_fixture.h"
    "${CMAKE_SOURCE_DIR}/src/tests/printers.h")

source_group(TREE "${CMAKE_SOURCE_DIR}/src/tests"
    PREFIX "Header Files"
    FILES ${LOOT_SRC_TESTS_GUI_H_FILES})

source_group(TREE "${CMAKE_SOURCE_DIR}/src/tests/gui"
    PREFIX "Source Files"
    FILES ${LOOT_SRC_TESTS_GUI_CPP_FILES})



set(LIBLOOT_FILES
    "${PROJECT_SOURCE_DIR}/src/libloot/convert.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/loot_version.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/file.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/filename.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/group.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/location.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/message.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/message_content.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/plugin_cleaning_data.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/plugin_metadata.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/metadata/tag.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/plugin.cpp"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/api_decorator.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/enum/log_level.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/enum/message_type.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/loot_version.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/file.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/filename.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/group.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/location.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/message.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/message_content.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/plugin_cleaning_data.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/plugin_metadata.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/metadata/tag.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/include/loot/plugin_interface.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/convert.h"
    "${PROJECT_SOURCE_DIR}/src/libloot/plugin.h")

set(LOOT_GUI_TESTS_ALL_SOURCES
    ${LOOT_SRC_TESTS_GUI_CPP_FILES}
    ${LOOT_SRC_TESTS_GUI_H_FILES}
    ${LIBLOOT_FILES}
    "${CMAKE_BINARY_DIR}/generated/version.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/helpers.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/plugin_item.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/sourced_message.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/qt/helpers.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/qt/tasks/tasks.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/query/queries.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/detection.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/game.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/game_id.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/game_settings.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/games_manager.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/group_node_positions.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/helpers.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/mapping.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/validation.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/logging.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/loot_paths.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/loot_settings.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/state/loot_state.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/string_algorithms.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/translate.cpp"
    "${CMAKE_SOURCE_DIR}/src/gui/helpers.h"
    "${CMAKE_SOURCE_DIR}/src/gui/plugin_item.h"
    "${CMAKE_SOURCE_DIR}/src/gui/sourced_message.h"
    "${CMAKE_SOURCE_DIR}/src/gui/qt/helpers.h"
    "${CMAKE_SOURCE_DIR}/src/gui/qt/tasks/tasks.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/change_count.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/detection.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/game.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/game_id.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/game_settings.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/games_manager.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/group_node_positions.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/helpers.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/mapping.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/game/validation.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/loot_paths.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/loot_settings.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/loot_state.h"
    "${CMAKE_SOURCE_DIR}/src/gui/state/state_interface.h"
    "${CMAKE_SOURCE_DIR}/src/gui/string_algorithms.h"
    "${CMAKE_SOURCE_DIR}/src/gui/translate.h")

##############################
# Define Targets
##############################

# Build application tests.
add_executable(loot_gui_tests ${LOOT_GUI_TESTS_ALL_SOURCES})
target_link_libraries(loot_gui_tests PRIVATE
    Qt::Widgets Qt::Network Qt::Concurrent Qt::Test
    GTest::gtest_main
    fmt::fmt
    loot_cxx
    spdlog::spdlog)

##############################
# Set Target-Specific Flags
##############################

target_include_directories(loot_gui_tests PRIVATE
    "${CMAKE_SOURCE_DIR}/src"
    "${CMAKE_SOURCE_DIR}/src/libloot/include")

set_target_properties(loot_gui_tests PROPERTIES
        CXX_STANDARD 17
        CXX_STANDARD_REQUIRED ON
        AUTOMOC ON
        AUTORCC ON
        AUTOUIC ON)

if(WIN32)
    target_compile_definitions(loot_gui_tests PRIVATE
        UNICODE _UNICODE NOMINMAX LOOT_STATIC)

    if(CMAKE_HOST_LINUX)
        target_compile_definitions(loot_gui_tests PRIVATE LOOT_STATIC)

        target_link_libraries(loot_gui_tests PRIVATE BZip2::BZip2)
        target_link_libraries(Qt6::Test INTERFACE BZip2::BZip2)
    endif()
else()
    target_link_libraries(loot_gui_tests PRIVATE ${ICU_TARGETS})
endif()

if(MSVC)
    # Set /bigobj to allow building Debug tests
    target_compile_options(loot_gui_tests PRIVATE
        "/permissive-" "/W4" "/bigobj" "/MP")
endif()


##############################
# Configure clang-tidy
##############################

if(LOOT_RUN_CLANG_TIDY)
    # Skip some checks for tests because they're not worth the noise (e.g. GTest
    # happens to use goto, lots of tests use magic numbers as expected values).
    set(CLANG_TIDY_TEST_CHECKS ${CLANG_TIDY_COMMON_CHECKS})

    list(JOIN CLANG_TIDY_TEST_CHECKS "," CLANG_TIDY_TEST_CHECKS_JOINED)

    set(CLANG_TIDY_TEST
        clang-tidy "-header-filter=.*" "-checks=${CLANG_TIDY_TEST_CHECKS_JOINED}")

    set_target_properties(loot_gui_tests PROPERTIES
        CXX_CLANG_TIDY "${CLANG_TIDY_TEST}")
endif()

##############################
# Post-Build Steps
##############################

if(WIN32)
    if(CMAKE_HOST_WIN32)
        # Copy Qt binaries and resources.
        add_custom_command(TARGET loot_gui_tests POST_BUILD
            COMMAND "${QT_DIR}/bin/windeployqt" "$<TARGET_FILE:loot_gui_tests>"
            COMMENT "Running windeployqt..."
            VERBATIM)
    else()
        # Copy Qt binaries and resources.
        add_custom_command(TARGET loot_gui_tests POST_BUILD
            COMMAND wine "${QT_DIR}/bin/windeployqt.exe" "$<TARGET_FILE:loot_gui_tests>"
            COMMENT "Running windeployqt..."
            VERBATIM)

        # Replace the MinGW DLLs because those that windeployqt copies are too old.
        add_custom_command(TARGET loot_gui_tests POST_BUILD
            COMMAND "${CMAKE_SOURCE_DIR}/scripts/replace_mingw_dlls.sh" "${CMAKE_BINARY_DIR}"
            VERBATIM)
    endif()
endif()

# Copy testing plugins
add_custom_command(TARGET loot_gui_tests POST_BUILD
    COMMAND "${CMAKE_COMMAND}" -E copy_directory
        "${testing-plugins_SOURCE_DIR}"
        "${CMAKE_CURRENT_BINARY_DIR}/testing-plugins"
        VERBATIM)

##############################
# CTest
##############################

enable_testing()
gtest_discover_tests(loot_gui_tests DISCOVERY_TIMEOUT 10)
