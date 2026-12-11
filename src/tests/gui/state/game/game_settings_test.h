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

#ifndef LOOT_TESTS_GUI_STATE_GAME_GAME_SETTINGS_TEST
#define LOOT_TESTS_GUI_STATE_GAME_GAME_SETTINGS_TEST

#include "gui/helpers.h"
#include "gui/state/game/game_settings.h"
#include "tests/common_game_test_fixture.h"

namespace loot {
namespace test {
class ShouldAllowRedatingTest : public ::testing::TestWithParam<GameId> {};

INSTANTIATE_TEST_SUITE_P(,
                         ShouldAllowRedatingTest,
                         ::testing::ValuesIn(ALL_GAME_IDS));

TEST_P(ShouldAllowRedatingTest, shouldReturnTrueForOnlySkyrimAndSkyrimSE) {
  const auto result = shouldAllowRedating(GetParam());
  if (GetParam() == GameId::tes5 || GetParam() == GameId::enderal ||
      GetParam() == GameId::tes5se || GetParam() == GameId::enderalse ||
      GetParam() == GameId::oblivionRemastered) {
    EXPECT_TRUE(result);
  } else {
    EXPECT_FALSE(result);
  }
}

class GetDefaultMasterlistUrlTest : public ::testing::TestWithParam<GameId> {};

INSTANTIATE_TEST_SUITE_P(,
                         GetDefaultMasterlistUrlTest,
                         ::testing::ValuesIn(ALL_GAME_IDS));

TEST_P(GetDefaultMasterlistUrlTest, shouldNotThrowForAnyValidGameId) {
  EXPECT_NO_THROW(getDefaultMasterlistUrl(GetParam()));
}

class GameSettingsTest : public testing::TestWithParam<GameId> {
protected:
  GameSettings settings_;
};

// Pass an empty first argument, as it's a prefix for the test instantiation,
// but we only have the one so no prefix is necessary.
// Just test with one game because if it works for one it will work for them
// all.
INSTANTIATE_TEST_SUITE_P(,
                         GameSettingsTest,
                         ::testing::Values(GameId::tes3,
                                           GameId::tes4,
                                           GameId::tes5,
                                           GameId::fo3,
                                           GameId::fonv,
                                           GameId::fo4,
                                           GameId::tes5se));

TEST_P(GameSettingsTest, setNameShouldStoreGivenValue) {
  settings_.setName("name");
  EXPECT_EQ("name", settings_.getName());
}

TEST_P(GameSettingsTest, setMasterShouldStoreGivenValue) {
  settings_.setMaster("master");
  EXPECT_EQ("master", settings_.getMasterFilename());
}

TEST_P(GameSettingsTest, setMinimumHeaderVersionShouldStoreGivenValue) {
  settings_.setMinimumHeaderVersion(1.34f);
  EXPECT_EQ(1.34f, settings_.getMinimumHeaderVersion());
}

TEST_P(GameSettingsTest, setMasterlistSourceShouldStoreGivenValue) {
  settings_.setMasterlistSource("url");
  EXPECT_EQ("url", settings_.getMasterlistSource());
}

TEST_P(GameSettingsTest, setGamePathShouldStoreGivenValue) {
  std::string pathValue = u8"p\u00E1th";

  settings_.setGamePath(std::filesystem::u8path(pathValue));
  EXPECT_EQ(pathValue, settings_.getGamePath().u8string());
}

TEST_P(GameSettingsTest, setHiddenMessagesShouldStoreGivenValue) {
  std::vector<HiddenMessage> messages{
      HiddenMessage{"", "general message"},
      HiddenMessage{"plugin name", "plugin message"}};

  settings_.setHiddenMessages(messages);

  EXPECT_EQ(messages, settings_.getHiddenMessages());
}

TEST_P(GameSettingsTest, hideMessageShouldAppendNewHiddenMessage) {
  std::vector<HiddenMessage> messages{
      HiddenMessage{"", "general message"},
      HiddenMessage{"plugin name", "plugin message"}};

  settings_.hideMessage("", std::string_view(messages[0].text.data(), messages[0].text.size()));
  settings_.hideMessage(
      std::string_view(messages[1].pluginName.data(),
                       messages[1].pluginName.size()),
      std::string_view(messages[1].text.data(), messages[1].text.size()));

  EXPECT_EQ(messages, settings_.getHiddenMessages());
}

TEST_P(GameSettingsTest,
       hideMessageShouldMakeNoChangesIfMessageIsAlreadyHidden) {
  std::vector<HiddenMessage> messages{
      HiddenMessage{"", "general message"},
      HiddenMessage{"plugin name", "plugin message"}};

  settings_.setHiddenMessages(messages);

  settings_.hideMessage(
      "", std::string_view(messages[0].text.data(), messages[0].text.size()));
  settings_.hideMessage(
      std::string_view(messages[1].pluginName.data(),
                       messages[1].pluginName.size()),
      std::string_view(messages[1].text.data(), messages[1].text.size()));

  EXPECT_EQ(messages, settings_.getHiddenMessages());
}

TEST_P(
    GameSettingsTest,
    hasHiddenGeneralMessageShouldBeFalseIfThereAreNoMessagesWithoutAPluginName) {
  settings_.hideMessage("plugin name", "plugin message");

  EXPECT_FALSE(settings_.hasHiddenGeneralMessages());
}

TEST_P(GameSettingsTest,
       hasHiddenGeneralMessageShouldBeTrueIfThereIsAMessageWithoutAPluginName) {
  settings_.hideMessage("", "plugin message");

  EXPECT_TRUE(settings_.hasHiddenGeneralMessages());
}

TEST_P(
    GameSettingsTest,
    pluginHasHiddenMessagesShouldBeFalseIfThereAreNoMessagesWithTheGivenPluginName) {
  std::vector<HiddenMessage> messages{
      HiddenMessage{"", "general message"},
      HiddenMessage{"other plugin name", "plugin message"}};

  settings_.setHiddenMessages(messages);

  EXPECT_FALSE(settings_.pluginHasHiddenMessages("plugin name"));
}

TEST_P(
    GameSettingsTest,
    pluginHasHiddenMessagesShouldBeTrueIfThereIsAMessageWithTheGivenPluginName) {
  std::vector<HiddenMessage> messages{
      HiddenMessage{"", "general message"},
      HiddenMessage{"plugin name", "plugin message"}};

  settings_.setHiddenMessages(messages);

  EXPECT_TRUE(settings_.pluginHasHiddenMessages("plugin name"));
}
}
}
#endif
