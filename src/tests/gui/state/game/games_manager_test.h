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

#ifndef LOOT_TESTS_GUI_STATE_GAME_GAMES_MANAGER_TEST
#define LOOT_TESTS_GUI_STATE_GAME_GAMES_MANAGER_TEST

#include "gui/state/game/games_manager.h"
#include "tests/common_game_test_fixture.h"

namespace loot {
namespace test {
class TestGamesManager : public GamesManager {
public:
  TestGamesManager(const std::filesystem::path& lootDataPath) :
      lootDataPath_(lootDataPath) {}

  int getInitialiseCount(const std::string& folderName) {
    auto it = initialiseCounts_.find(folderName);
    if (it == initialiseCounts_.end()) {
      return 0;
    } else {
      return it->second;
    }
  }

private:
  bool isInstalled(const GameSettings& gameSettings) const override {
    return gameSettings.getId() == GameId::tes5 ||
           gameSettings.getId() == GameId::fonv;
  }

  gui::Game createGameObject(const GameSettings& settings) override {
    auto it = initialiseCounts_.find(settings.getFolderName());
    if (it == initialiseCounts_.end()) {
      initialiseCounts_.emplace(settings.getFolderName(), 1);
    } else {
      it->second++;
    }

    return gui::Game(settings, lootDataPath_);
  }

  std::map<std::string, unsigned int> initialiseCounts_;
  std::filesystem::path lootDataPath_;
};

class InstalledGamesTest : public FilesystemTest {
protected:
  const std::vector<GameSettings> TEST_GAMES_SETTINGS = {
      createSettings(GameId::tes4),
      createSettings(GameId::tes5),
      createSettings(GameId::fonv),
  };

  GameSettings createSettings(GameId gameId) const {
    return GameSettings(gameId, getDefaultLootFolderName(gameId))
        .setGamePath(rootPath_)
        .setGameLocalPath(rootPath_);
  }
};

class GamesManagerTest : public InstalledGamesTest {
protected:
  TestGamesManager manager = TestGamesManager(rootPath_);
};

TEST_F(
    GamesManagerTest,
    updateCurrentGameSettingsShouldThrowAnExceptionIfTheCurrentGameIsNoLongerInstalled) {
  manager.setCurrentGame(TEST_GAMES_SETTINGS[1]);

  std::vector<GameSettings> newGames(
      {TEST_GAMES_SETTINGS[0], TEST_GAMES_SETTINGS[2]});

  EXPECT_THROW(manager.updateCurrentGameSettings(newGames), GameDetectionError);
}

TEST_F(
    GamesManagerTest,
    updateCurrentGameSettingsShouldReinitialiseTheCurrentGameObjectIfItsPathHasChanged) {
  const auto& currentGameSettings = TEST_GAMES_SETTINGS[1];
  manager.setCurrentGame(currentGameSettings);

  const auto newGamePath = rootPath_ / "different";
  std::filesystem::create_directory(newGamePath);

  manager.updateCurrentGameSettings({
      createSettings(currentGameSettings.getId()).setGamePath(newGamePath),
  });

  EXPECT_EQ(currentGameSettings.getFolderName(),
            manager.getCurrentGame().getSettings().getFolderName());
  EXPECT_EQ(2, manager.getInitialiseCount(currentGameSettings.getFolderName()));
}

TEST_F(
    GamesManagerTest,
    updateCurrentGameSettingsShouldReinitialiseTheCurrentGameObjectIfItsLocalPathHasChanged) {
  const auto& currentGameSettings = TEST_GAMES_SETTINGS[1];
  manager.setCurrentGame(currentGameSettings);

  manager.updateCurrentGameSettings({
      createSettings(currentGameSettings.getId())
          .setGameLocalPath(rootPath_ / "different"),
  });

  EXPECT_EQ(currentGameSettings.getFolderName(),
            manager.getCurrentGame().getSettings().getFolderName());
  EXPECT_EQ(2, manager.getInitialiseCount(currentGameSettings.getFolderName()));
}

TEST_F(
    GamesManagerTest,
    updateCurrentGameSettingsShouldReinitialiseTheCurrentGameObjectIfItsMasterHasChanged) {
  const auto& currentGameSettings = TEST_GAMES_SETTINGS[1];
  manager.setCurrentGame(currentGameSettings);

  manager.updateCurrentGameSettings({
      createSettings(currentGameSettings.getId()).setMaster("different"),
  });

  EXPECT_EQ(currentGameSettings.getFolderName(),
            manager.getCurrentGame().getSettings().getFolderName());
  EXPECT_EQ(2, manager.getInitialiseCount(currentGameSettings.getFolderName()));
}

TEST_F(
    GamesManagerTest,
    updateCurrentGameSettingsShouldUpdateTheCurrentGameIfItsPathsAndMasterAreUnchanged) {
  const auto& currentGameSettings = TEST_GAMES_SETTINGS[1];
  manager.setCurrentGame(currentGameSettings);

  GameSettings newGameSettings = createSettings(currentGameSettings.getId())
                                     .setName("different")
                                     .setMinimumHeaderVersion(100.0f)
                                     .setMasterlistSource("different");
  manager.updateCurrentGameSettings({newGameSettings});

  EXPECT_EQ(currentGameSettings.getFolderName(),
            manager.getCurrentGame().getSettings().getFolderName());
  EXPECT_EQ(1, manager.getInitialiseCount(currentGameSettings.getFolderName()));

  EXPECT_EQ(newGameSettings.getName(),
            manager.getCurrentGame().getSettings().getName());
  EXPECT_EQ(newGameSettings.getMinimumHeaderVersion(),
            manager.getCurrentGame().getSettings().getMinimumHeaderVersion());
  EXPECT_EQ(newGameSettings.getMasterlistSource(),
            manager.getCurrentGame().getSettings().getMasterlistSource());
}

TEST_F(GamesManagerTest, getCurrentGameShouldThrowIfNoCurrentGameIsSet) {
  EXPECT_THROW(manager.getCurrentGame(), std::runtime_error);
}

TEST_F(GamesManagerTest,
       setCurrentGameShouldThrowIfTheGivenGameIsNotInstalled) {
  EXPECT_THROW(manager.setCurrentGame(GameSettings()), GameDetectionError);
}

TEST_F(GamesManagerTest, setCurrentGameShouldUpdateStoredReference) {
  manager.setCurrentGame(TEST_GAMES_SETTINGS[1]);

  EXPECT_EQ(TEST_GAMES_SETTINGS[1].getFolderName(),
            manager.getCurrentGame().getSettings().getFolderName());
}

TEST_F(GamesManagerTest, setCurrentGameShouldInitialiseGameData) {
  manager.setCurrentGame(TEST_GAMES_SETTINGS[1]);

  EXPECT_EQ(1,
            manager.getInitialiseCount(TEST_GAMES_SETTINGS[1].getFolderName()));
}
}
}

#endif
