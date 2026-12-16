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

#include "gui/helpers.h"

#ifndef _WIN32
#include <QtCore/QLocale>
#endif

#include <fmt/ranges.h>

#include "gui/state/logging.h"
#include "loot-cxx/src/lib.rs.h"

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}
}

namespace loot {
std::vector<std::string> getPreferredUILanguages() {
#ifdef _WIN32
  auto result = rust::get_preferred_ui_languages();

  std::vector<std::string> preferredLanguages;
  for (const auto& language : result) {
    preferredLanguages.push_back(std::string(language));
  }

  return preferredLanguages;
#else
  const auto logger = loot::getLogger();

  std::vector<std::string> languages;

  try {
    for (const auto& language : QLocale().uiLanguages()) {
      languages.push_back(language.toStdString());
    }
  } catch (const std::exception& e) {
    if (logger) {
      logger->debug("Failed to get preferred UI language from Qt: {}",
                    e.what());
    }
  }

  if (languages.empty()) {
    auto result = rust::get_preferred_ui_languages();

    for (const auto& language : result) {
      languages.push_back(std::string(language));
    }
  }

  if (logger) {
    logger->debug("Preferred UI languages are: {}", fmt::join(languages, ", "));
  }

  return languages;
#endif
}

int compareFilenames(std::string_view lhs, std::string_view rhs) {
  return rust::compare_filenames(asStr(lhs), asStr(rhs));
}

std::filesystem::path getExecutableDirectory() {
  const auto path = rust::get_executable_directory();
  if (path.empty()) {
    throw std::runtime_error("Could not get executable directory");
  }

  return std::filesystem::u8path(path.begin(), path.end());
}

std::filesystem::path getUserProfilePath() {
  const auto path = rust::get_user_profile_path();
  if (path.empty()) {
    throw std::runtime_error("Could not get user profile path");
  }

  return std::filesystem::u8path(path.begin(), path.end());
}

std::filesystem::path getLocalAppDataPath() {
  const auto path = rust::get_local_app_data();
  if (path.empty()) {
    throw std::runtime_error("Could not get local app data path");
  }

  return std::filesystem::u8path(path.begin(), path.end());
}

std::string crcToString(uint32_t crc) { return fmt::format("{:08X}", crc); }
}
