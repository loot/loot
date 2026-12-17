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

#include "gui/state/game/helpers.h"

#include "gui/state/logging.h"
#include "loot-cxx/src/lib.rs.h"

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}
}

namespace loot {
bool isOfficialPlugin(const GameId gameId, std::string_view pluginName) {
  try {
    return rust::is_official_plugin(gameId, asStr(pluginName));
  } catch (const std::exception& e) {
    const auto logger = getLogger();
    if (logger) {
      logger->error("Exception thrown in isOfficialPlugin() for {}: {}",
                    pluginName,
                    e.what());
    }
  }

  return false;
}
}
