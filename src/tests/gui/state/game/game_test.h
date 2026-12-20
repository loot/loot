/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet
    Copyright (C) 2024 Dirk Stolle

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

#ifndef LOOT_TESTS_GUI_STATE_GAME_GAME_TEST
#define LOOT_TESTS_GUI_STATE_GAME_GAME_TEST

#include <fstream>

#include "gui/state/game/game.h"
#include "tests/common_game_test_fixture.h"

namespace loot::test {
class InitLootGameFolderTest : public loot::test::FilesystemTest,
                               public testing::WithParamInterface<GameId> {
protected:
  InitLootGameFolderTest() :
      gamePath(rootPath_ / "game"),
      gameLocalPath(rootPath_ / "local" / "game"),
      lootDataPath(rootPath_ / "local" / "loot"),
      defaultGameSettings(GameSettings(GetParam(), u8"non\u00C1sciiFolder")
                              .setMinimumHeaderVersion(0.0f)
                              .setGamePath(gamePath)
                              .setGameLocalPath(gameLocalPath)) {
    std::filesystem::create_directories(gamePath);
    std::filesystem::create_directories(gameLocalPath);
    std::filesystem::create_directories(lootDataPath);
  }

  std::filesystem::path gamePath;
  std::filesystem::path gameLocalPath;
  std::filesystem::path lootDataPath;
  GameSettings defaultGameSettings;
};

// Pass an empty first argument, as it's a prefix for the test instantiation,
// but we only have the one so no prefix is necessary.
INSTANTIATE_TEST_SUITE_P(,
                         InitLootGameFolderTest,
                         ::testing::Values(GameId::tes3,
                                           GameId::tes4,
                                           GameId::tes5,
                                           GameId::fo3,
                                           GameId::fonv,
                                           GameId::fo4,
                                           GameId::fo4vr,
                                           GameId::tes5se,
                                           GameId::tes5vr));

TEST_P(InitLootGameFolderTest,
       initLootGameFolderShouldThrowIfTheLootDataPathIsEmpty) {
  using std::filesystem::u8path;

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());
  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_THROW(initLootGameFolder("", defaultGameSettings), ::rust::Error);

  EXPECT_FALSE(std::filesystem::exists(lootGamePath));
}

TEST_P(
    InitLootGameFolderTest,
    initLootGameFolderShouldNotCreateAGameFolderIfTheLootDataPathIsNotEmpty) {
  using std::filesystem::u8path;

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());
  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
}

TEST_P(InitLootGameFolderTest,
       initLootGameFolderShouldThrowIfTheLootGamePathExistsAndIsNotADirectory) {
  using std::filesystem::u8path;

  std::filesystem::create_directory(lootDataPath / "games");
  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());
  std::ofstream out(lootGamePath);
  out << "";
  out.close();

  ASSERT_TRUE(std::filesystem::exists(lootGamePath));
  ASSERT_FALSE(std::filesystem::is_directory(lootGamePath));
  EXPECT_ANY_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));
}

TEST_P(InitLootGameFolderTest,
       initLootGameFolderShouldMoveTheLegacyGameFolderIfItExists) {
  using std::filesystem::u8path;

  auto legacyGamePath =
      lootDataPath / u8path(defaultGameSettings.getFolderName());
  std::filesystem::create_directory(legacyGamePath);
  std::ofstream out(legacyGamePath / "file.txt");
  out << "";
  out.close();

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());

  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  EXPECT_FALSE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath / "file.txt"));
}

TEST_P(
    InitLootGameFolderTest,
    initLootGameFolderShouldNotMoveAFileWithTheSamePathAsTheLegacyGameFolder) {
  using std::filesystem::u8path;

  auto legacyGamePath =
      lootDataPath / u8path(defaultGameSettings.getFolderName());
  std::ofstream out(legacyGamePath);
  out << "";
  out.close();

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());

  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  EXPECT_TRUE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::is_directory(lootGamePath));
}

TEST_P(
    InitLootGameFolderTest,
    initLootGameFolderShouldCreateTheGamesFolderWhenItDoesNotExistAndMigratingALegacyGameFolder) {
  using std::filesystem::u8path;

  auto legacyGamePath =
      lootDataPath / u8path(defaultGameSettings.getFolderName());
  std::filesystem::create_directory(legacyGamePath);
  std::ofstream out(legacyGamePath / "file.txt");
  out << "";
  out.close();

  auto lootGamesPath = lootDataPath / "games";
  std::filesystem::remove_all(lootGamesPath);

  ASSERT_FALSE(std::filesystem::exists(lootGamesPath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  auto lootGamePath =
      lootGamesPath / u8path(defaultGameSettings.getFolderName());

  EXPECT_FALSE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath / "file.txt"));
}

TEST_P(InitLootGameFolderTest,
       initLootGameFolderShouldMigrateTheSkyrimSEGameFolder) {
  using std::filesystem::u8path;

  if (GetParam() != GameId::tes5se) {
    return;
  }

  const auto legacyGamePath = lootDataPath / "SkyrimSE";
  std::filesystem::create_directory(legacyGamePath);
  std::ofstream out(legacyGamePath / "file.txt");
  out << "";
  out.close();

  const auto lootGamesPath = lootDataPath / "games";
  std::filesystem::remove_all(lootGamesPath);

  ASSERT_FALSE(std::filesystem::exists(lootGamesPath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  const auto lootGamePath =
      lootGamesPath / u8path(defaultGameSettings.getFolderName());

  EXPECT_FALSE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath / "file.txt"));
}
}

#endif
