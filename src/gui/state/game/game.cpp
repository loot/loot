/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet
    Copyright (C) 2022 Matthew Branigan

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

#include "gui/state/game/game.h"

#include <fmt/ranges.h>

#include <execution>

#include "gui/helpers.h"
#include "gui/state/game/helpers.h"
#include "gui/state/logging.h"
#include "gui/string_algorithms.h"
#include "libloot/convert.h"
#include "rust/cxx.h"

using std::lock_guard;
using std::mutex;
using std::filesystem::u8path;

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}

std::filesystem::path toPath(const ::rust::String& string) {
  return std::filesystem::u8path(string.begin(), string.end());
}

std::filesystem::path getLOOTGamePath(const std::filesystem::path& lootDataPath,
                                      std::string_view folderName) {
  return toPath(loot::rust::get_loot_game_path(lootDataPath.u8string(),
                                               asStr(folderName)));
}
}

namespace loot {
std::filesystem::path getMasterlistPath(
    const std::filesystem::path& lootDataPath,
    const GameSettings& settings) {
  return getLOOTGamePath(lootDataPath, settings.getFolderName()) /
         MASTERLIST_FILENAME;
}

void initLootGameFolder(const std::filesystem::path& lootDataPath,
                        const GameSettings& settings) {
  rust::init_loot_game_folder(lootDataPath.u8string(), *settings.innerRef());
}
}
