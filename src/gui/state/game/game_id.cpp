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

#include "gui/state/game/game_id.h"

#include <stdexcept>

namespace loot {
std::string toString(const GameId gameId) {
  return getDefaultLootFolderName(gameId);
}

bool shouldAllowRedating(const GameId gameId) {
  return gameId == GameId::tes5 || gameId == GameId::enderal ||
         gameId == GameId::tes5se || gameId == GameId::enderalse ||
         gameId == GameId::oblivionRemastered;
}

std::string getMasterFilename(const GameId gameId) {
  return std::string(rust::master_filename(gameId));
}

bool hadCreationClub(GameId gameId) {
  return gameId == GameId::tes5se || gameId == GameId::fo4;
}

std::string getGameName(const GameId gameId) {
  return std::string(rust::game_name(gameId));
}

std::string getDefaultLootFolderName(const GameId gameId) {
  return std::string(rust::default_loot_folder_name(gameId));
}

std::filesystem::path getDataPath(const GameId gameId,
                                  const std::filesystem::path& gamePath) {
  const auto path = rust::data_path(gameId, gamePath.u8string());
  return std::filesystem::u8path(path.begin(), path.end());
}
}
