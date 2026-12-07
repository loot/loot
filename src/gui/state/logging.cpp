/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet

    This file is part of LOOT.

    LOOT is free software: you can redistribute
    it and/or modify it under the terms of the GNU General Public License
    as published by the Free Software Foundation, either version 3 of
    the License, or (at your option) any later version.

    LOOT is distributed in the hope that it will
    be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with LOOT.  If not, see
    <https://www.gnu.org/licenses/>.
    */

#include "gui/state/logging.h"

#include <loot/api.h>
#include <spdlog/sinks/basic_file_sink.h>
#include <spdlog/sinks/stdout_sinks.h>

#include "gui/helpers.h"
#include "gui/string_algorithms.h"
#include "loot-cxx/src/lib.rs.h"

extern "C" {
bool loot_init_rust_logger(void (*callback)(uint8_t, const char*, size_t));
}

namespace {
using loot::LogLevel;

static constexpr const char* LOGGER_NAME = "loot_logger";

std::vector<std::pair<std::string, std::string>> getStringsToCensor() {
  const auto userProfilePath = loot::getUserProfilePath();

#ifdef _WIN32
  return {{userProfilePath.u8string(), "%USERPROFILE%"}};
#else
  return {{userProfilePath.u8string(), "$HOME"}};
#endif
}

class CensoringFileSink : public spdlog::sinks::sink {
public:
  CensoringFileSink(
      const spdlog::filename_t& filename,
      const std::vector<std::pair<std::string, std::string>>& stringsToCensor) :
      sink(filename), stringsToCensor_(stringsToCensor) {}

protected:
  void log(const spdlog::details::log_msg& msg) {
    if (!sink.should_log(msg.level)) {
      // Skip potentially expensive string search / replacement.
      return;
    }

    if (!needsCensoring(msg.payload)) {
      // Avoid unnecessary copies.
      sink.log(msg);
      return;
    }

    spdlog::details::log_msg msgCopy = msg;

    std::string payload(msg.payload.data(), msg.payload.size());

    for (const auto& [search, replacement] : stringsToCensor_) {
      payload = loot::str::replaceAll(payload, search, replacement);
    }

    msgCopy.payload = payload;

    sink.log(msgCopy);
  }

  void flush() { sink.flush(); }

  void set_pattern(const std::string& pattern) { sink.set_pattern(pattern); }

  void set_formatter(std::unique_ptr<spdlog::formatter> sink_formatter) {
    sink.set_formatter(std::move(sink_formatter));
  }

private:
  spdlog::sinks::basic_file_sink_mt sink;
  std::vector<std::pair<std::string, std::string>> stringsToCensor_;

  bool needsCensoring(const spdlog::string_view_t& payload) {
    std::string_view view(payload.data(), payload.size());

    for (const auto& [search, replacement] : stringsToCensor_) {
      if (view.find(search) != std::string_view::npos) {
        return true;
      }
    }

    return false;
  }
};

void setLogPath(const std::filesystem::path& outputFile) {
  spdlog::set_pattern("[%T.%f] [%l]: %v");

  spdlog::drop(LOGGER_NAME);

#ifdef _WIN32
  const auto platformFilePath = outputFile.wstring();
#else
  const auto platformFilePath = outputFile.u8string();
#endif
  const auto stringsToCensor = getStringsToCensor();

  auto logger = spdlog::synchronous_factory::create<CensoringFileSink>(
      LOGGER_NAME, platformFilePath, stringsToCensor);

  if (!logger) {
    throw std::runtime_error("Error: Could not initialise logging.");
  }
  logger->flush_on(spdlog::level::trace);
}

void apiLogCallback(LogLevel level, std::string_view message) {
  auto logger = loot::getLogger();
  if (!logger) {
    return;
  }

  switch (level) {
    case LogLevel::trace:
      logger->trace(message);
      break;
    case LogLevel::debug:
      logger->debug(message);
      break;
    case LogLevel::info:
      logger->info(message);
      break;
    case LogLevel::warning:
      logger->warn(message);
      break;
    case LogLevel::error:
      logger->error(message);
      break;
    default:
      logger->trace(message);
      break;
  }
}

void lootRustLogCallback(uint8_t rawLevel,
                         const char* messageStart,
                         size_t messageLength) noexcept {
  try {
    LogLevel level = static_cast<LogLevel>(rawLevel);
    std::string_view message(messageStart, messageLength);

    apiLogCallback(level, message);
  } catch (...) {
    return;
  }
}
}

namespace loot {
std::shared_ptr<spdlog::logger> getLogger() {
  auto logger = spdlog::get(LOGGER_NAME);

  if (!logger) {
    spdlog::set_pattern("[%T.%f] [%l]: %v");
    try {
      logger = spdlog::stdout_logger_mt(LOGGER_NAME);

      if (logger) {
        logger->flush_on(spdlog::level::trace);
      }
    } catch (...) {
      return nullptr;
    }
  }

  return logger;
}

void setUpLogging(const std::filesystem::path& logFilePath) {
  if (logFilePath.has_parent_path()) {
    std::filesystem::create_directories(logFilePath.parent_path());
  }

  std::filesystem::remove(logFilePath);
  setLogPath(logFilePath);
  SetLoggingCallback(apiLogCallback);

  if (!::loot_init_rust_logger(lootRustLogCallback)) {
    const auto logger = getLogger();
    if (logger) {
      logger->error("Failed to set up the Rust logging callback");
    }
  }

  // Initially enable debug logging to capture as much information as possible
  // if settings can't be loaded.
  enableDebugLogging(true);
}

void enableDebugLogging(bool enable) {
  auto logger = getLogger();
  if (logger) {
    if (enable) {
      logger->set_level(spdlog::level::level_enum::trace);
    } else {
      logger->set_level(spdlog::level::level_enum::info);
    }
  }

  rust::set_log_level(enable);
}
}
