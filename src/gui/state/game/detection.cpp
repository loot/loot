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

#include "gui/state/game/detection.h"

#include "loot-cxx/src/lib.rs.h"

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}
}

using std::filesystem::u8path;

namespace loot {
bool isInstalled(GameId gameId,
                 std::string_view gameFolderName,
                 std::string_view masterFilename,
                 const std::filesystem::path& gamePath) {
  return rust::is_installed(gameId,
                            asStr(gameFolderName),
                            asStr(masterFilename),
                            gamePath.u8string());
}

std::vector<GameSettings> findInstalledGames(
    const std::vector<GameSettings>& gamesSettings,
    const std::vector<std::filesystem::path>& xboxGamingRootPaths,
    const std::vector<std::string>& preferredUILanguages) {
  std::vector<std::string> pathStrings;
  std::vector<::rust::Str> pathStrs;
  std::vector<::rust::Str> languages;
  ::rust::Vec<::rust::Box<rust::GameSettings>> settings;

  for (const auto& path : xboxGamingRootPaths) {
    pathStrings.push_back(path.u8string());
    pathStrs.push_back(pathStrings.back());
  }

  for (const auto& language : preferredUILanguages) {
    languages.push_back(language);
  }

  for (const auto& game : gamesSettings) {
    settings.push_back(game.cloneInner());
  }

  const auto rustResults =
      rust::find_installed_games(std::move(settings),
                                 ::rust::Slice<const ::rust::Str>(pathStrs),
                                 ::rust::Slice<const ::rust::Str>(languages));

  std::vector<GameSettings> results;
  for (const auto& rustResult : rustResults) {
    results.push_back(GameSettings(rustResult->boxed_clone()));
  }

  return results;
}
}
