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
int compareFilenames(std::string_view lhs, std::string_view rhs) {
  return rust::compare_filenames(asStr(lhs), asStr(rhs));
}

std::filesystem::path getUserProfilePath() {
  const auto path = rust::get_user_profile_path();
  if (path.empty()) {
    throw std::runtime_error("Could not get user profile path");
  }

  return std::filesystem::u8path(path.begin(), path.end());
}

std::string crcToString(uint32_t crc) { return fmt::format("{:08X}", crc); }
}
