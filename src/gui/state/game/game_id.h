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

#ifndef LOOT_GUI_STATE_GAME_GAME_ID
#define LOOT_GUI_STATE_GAME_GAME_ID

#include <filesystem>
#include <string>

#include "loot-cxx/src/lib.rs.h"

namespace loot {
typedef rust::GameId GameId;

std::string toString(const GameId gameId);

bool shouldAllowRedating(const GameId gameId);

// The Creation Club has been replaced, but while it was active it was
// available for Skyrim SE and Fallout 4.
bool hadCreationClub(GameId gameId);

std::string getGameName(const GameId gameId);

std::string getMasterFilename(const GameId gameId);

std::string getDefaultLootFolderName(const GameId gameId);

std::filesystem::path getDataPath(const GameId gameId,
                                  const std::filesystem::path& gamePath);
}

#endif
