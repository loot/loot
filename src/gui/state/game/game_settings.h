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

#ifndef LOOT_GUI_STATE_GAME_GAME_SETTINGS
#define LOOT_GUI_STATE_GAME_GAME_SETTINGS

#include <filesystem>
#include <optional>
#include <string>
#include <vector>

#include "gui/state/game/game_id.h"
#include "loot-cxx/src/lib.rs.h"

namespace loot {
static constexpr const char* MASTERLIST_FILENAME = "masterlist.yaml";
static constexpr const char* DEFAULT_MASTERLIST_BRANCH = "v0.29";

std::string getDefaultMasterlistUrl(std::string_view repositoryName);

std::string getDefaultMasterlistUrl(const GameId gameId);

typedef rust::HiddenMessage HiddenMessage;

class GameSettings {
public:
  GameSettings();
  GameSettings(::rust::Box<rust::GameSettings>&& settings);
  GameSettings(const GameId gameId, std::string_view lootFolder);

  GameSettings(const GameSettings& other);
  GameSettings(GameSettings&& other);
  ~GameSettings() = default;

  GameSettings& operator=(const GameSettings& other);
  GameSettings& operator=(GameSettings&& other);

  ::rust::Box<rust::GameSettings> cloneInner() const;
  const ::rust::Box<rust::GameSettings>& innerRef() const;

  GameId getId() const;
  std::string getName() const;
  std::string getFolderName() const;
  std::string getMasterFilename() const;
  float getMinimumHeaderVersion() const;
  std::string getMasterlistSource() const;
  std::filesystem::path getGamePath() const;
  std::filesystem::path getGameLocalPath() const;
  std::filesystem::path getDataPath() const;

  std::vector<HiddenMessage> getHiddenMessages() const;

  bool pluginHasHiddenMessages(std::string_view pluginName) const;

  GameSettings& setName(std::string_view name);
  GameSettings& setMaster(std::string_view masterFile);
  GameSettings& setMinimumHeaderVersion(float minimumHeaderVersion);
  GameSettings& setMasterlistSource(std::string_view source);
  GameSettings& setGamePath(const std::filesystem::path& path);
  GameSettings& setGameLocalPath(const std::filesystem::path& gameLocalPath);

  GameSettings& setHiddenMessages(
      const std::vector<HiddenMessage>& hiddenMessages);

  void hideMessage(std::string_view pluginName, std::string_view messageText);

  bool hasHiddenGeneralMessages() const;

private:
  ::rust::Box<rust::GameSettings> settings_;
};
}

#endif
