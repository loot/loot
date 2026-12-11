/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet
    Copyright (C) 2021 Daniel Coelho
    Copyright (C) 2021 IllusiveMan196
    Copyright (C) 2021 sibir-ine
    Copyright (C) 2024 Ilker Binzet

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

#ifndef LOOT_TESTS_GUI_STATE_LOOT_SETTINGS_TEST
#define LOOT_TESTS_GUI_STATE_LOOT_SETTINGS_TEST

#include <gtest/gtest.h>

#include <fstream>

#include "gui/state/loot_settings.h"
#include "gui/string_algorithms.h"
#include "gui/version.h"
#include "tests/gui/test_helpers.h"

namespace loot::test {
class LootSettingsTest : public FilesystemTest {
protected:
  LootSettingsTest() :
      settingsFile_(rootPath_ / "settings_.toml") {}

  static Language cLanguage(std::pair<std::string_view, std::string_view> pair) {
    Language language;
    language.locale = ::rust::String(pair.first.data(), pair.first.size());
    language.name = ::rust::String(pair.second.data(), pair.second.size());
    return language;
  }

  std::filesystem::path settingsFile_;
  LootSettings settings_;
};

TEST_F(LootSettingsTest, defaultConstructorShouldSetDefaultValues) {
  EXPECT_FALSE(settings_.isDebugLoggingEnabled());
  EXPECT_TRUE(settings_.isMasterlistUpdateBeforeSortEnabled());
  EXPECT_TRUE(settings_.isLootUpdateCheckEnabled());
  EXPECT_EQ("auto", settings_.getDefaultGame());
  EXPECT_EQ("auto", settings_.getLastGame());
  EXPECT_TRUE(settings_.getLastVersion().empty());
  EXPECT_EQ("en", settings_.getLanguage());
  EXPECT_EQ("default", settings_.getTheme());
  EXPECT_FALSE(settings_.getFilters().hideVersionNumbers);
  EXPECT_TRUE(settings_.getFilters().hideBashTags);
  EXPECT_FALSE(settings_.getFilters().hideCRCs);
  EXPECT_TRUE(settings_.getFilters().hideLocations);
  EXPECT_FALSE(settings_.getFilters().hideNotes);
  EXPECT_FALSE(settings_.getFilters().hideAllPluginMessages);
  EXPECT_FALSE(settings_.getFilters().hideOfficialPluginsCleaningMessages);
  EXPECT_FALSE(settings_.getFilters().hideInactivePlugins);
  EXPECT_FALSE(settings_.getFilters().hideMessagelessPlugins);
  EXPECT_FALSE(settings_.getFilters().hideCreationClubPlugins);
  EXPECT_FALSE(settings_.getFilters().showOnlyNewMessages);
  EXPECT_FALSE(settings_.getFilters().showOnlyEmptyPlugins);
  EXPECT_FALSE(settings_.getFilters().showOnlyPluginsWithLoadAfterMetadata);
  EXPECT_FALSE(settings_.getFilters().showOnlyPluginsWithLoadAfterUserMetadata);
  EXPECT_FALSE(settings_.getFilters().showOnlyPluginsWithoutLoadOrderMetadata);
  EXPECT_EQ("https://raw.githubusercontent.com/loot/prelude/v0.29/prelude.yaml",
            settings_.getPreludeSource());
  EXPECT_TRUE(settings_.getGameSettings().empty());

  const auto& actualLanguages = settings_.getLanguages();
  EXPECT_EQ(20, actualLanguages.size());
  EXPECT_EQ(cLanguage({"en", "English"}), actualLanguages[0]);
  EXPECT_EQ(cLanguage({"bg", "Български"}), actualLanguages[1]);
  EXPECT_EQ(cLanguage({"cs", "Čeština"}), actualLanguages[2]);
  EXPECT_EQ(cLanguage({"da", "Dansk"}), actualLanguages[3]);
  EXPECT_EQ(cLanguage({"de", "Deutsch"}), actualLanguages[4]);
  EXPECT_EQ(cLanguage({"es", "Español"}), actualLanguages[5]);
  EXPECT_EQ(cLanguage({"fi", "Suomi"}), actualLanguages[6]);
  EXPECT_EQ(cLanguage({"fr", "Français"}), actualLanguages[7]);
  EXPECT_EQ(cLanguage({"it", "Italiano"}), actualLanguages[8]);
  EXPECT_EQ(cLanguage({"ja", "日本語"}), actualLanguages[9]);
  EXPECT_EQ(cLanguage({"ko", "한국어"}), actualLanguages[10]);
  EXPECT_EQ(cLanguage({"pl", "Polski"}), actualLanguages[11]);
  EXPECT_EQ(cLanguage({"pt_BR", "Português do Brasil"}), actualLanguages[12]);
  EXPECT_EQ(cLanguage({"pt_PT", "Português de Portugal"}), actualLanguages[13]);
  EXPECT_EQ(cLanguage({"ru", "Русский"}), actualLanguages[14]);
  EXPECT_EQ(cLanguage({"sv", "Svenska"}), actualLanguages[15]);
  EXPECT_EQ(cLanguage({"ta", "தமிழ்"}), actualLanguages[16]);
  EXPECT_EQ(cLanguage({"tr_TR", "Türkçe"}), actualLanguages[17]);
  EXPECT_EQ(cLanguage({"uk_UA", "Українська"}), actualLanguages[18]);
  EXPECT_EQ(cLanguage({"zh_CN", "简体中文"}), actualLanguages[19]);
}

TEST_F(LootSettingsTest, loadingShouldReadFromATomlFile) {
  using std::endl;
  std::ofstream out(settingsFile_);
  out << "enableDebugLogging = true" << endl
      << "updateMasterlist = true" << endl
      << "enableLootUpdateCheck = false" << endl
      << "game = \"Oblivion\"" << endl
      << "lastGame = \"Skyrim\"" << endl
      << "language = \"fr\"" << endl
      << "theme = \"dark\"" << endl
      << "lastVersion = \"0.7.1\"" << endl
      << "preludeSource = \"../prelude.yaml\"" << endl
      << endl
      << "[window]" << endl
      << "top = 1" << endl
      << "bottom = 2" << endl
      << "left = 3" << endl
      << "right = 4" << endl
      << "maximised = true" << endl
      << endl
      << "[groupsEditorWindow]" << endl
      << "top = 5" << endl
      << "bottom = 6" << endl
      << "left = 7" << endl
      << "right = 8" << endl
      << "maximised = true" << endl
      << endl
      << "[compareLoadOrdersWindow]" << endl
      << "top = 9" << endl
      << "bottom = 10" << endl
      << "left = 11" << endl
      << "right = 12" << endl
      << "maximised = true" << endl
      << endl
      << "[[games]]" << endl
      << "name = \"Game Name\"" << endl
      << "type = \"Oblivion\"" << endl
      << "folder = \"Oblivion\"" << endl
      << endl
      << "[filters]" << endl
      << "hideBashTags = false" << endl
      << "hideCRCs = true" << endl
      << "[[languages]]" << endl
      << "locale = \"en\"" << endl
      << "name = \"English\"" << endl;
  out.close();

  settings_.load(settingsFile_, {});

  EXPECT_TRUE(settings_.isDebugLoggingEnabled());
  EXPECT_TRUE(settings_.isMasterlistUpdateBeforeSortEnabled());
  EXPECT_FALSE(settings_.isLootUpdateCheckEnabled());
  EXPECT_EQ("Oblivion", settings_.getDefaultGame());
  EXPECT_EQ("Skyrim", settings_.getLastGame());
  EXPECT_EQ("0.7.1", settings_.getLastVersion());
  EXPECT_EQ("fr", settings_.getLanguage());
  EXPECT_EQ("dark", settings_.getTheme());
  EXPECT_EQ("../prelude.yaml", settings_.getPreludeSource());

  ASSERT_TRUE(settings_.getMainWindowPosition().has_value());
  EXPECT_EQ(1, settings_.getMainWindowPosition().value().top);
  EXPECT_EQ(2, settings_.getMainWindowPosition().value().bottom);
  EXPECT_EQ(3, settings_.getMainWindowPosition().value().left);
  EXPECT_EQ(4, settings_.getMainWindowPosition().value().right);
  EXPECT_TRUE(settings_.getMainWindowPosition().value().maximised);

  ASSERT_TRUE(settings_.getGroupsEditorWindowPosition().has_value());
  EXPECT_EQ(5, settings_.getGroupsEditorWindowPosition().value().top);
  EXPECT_EQ(6, settings_.getGroupsEditorWindowPosition().value().bottom);
  EXPECT_EQ(7, settings_.getGroupsEditorWindowPosition().value().left);
  EXPECT_EQ(8, settings_.getGroupsEditorWindowPosition().value().right);
  EXPECT_TRUE(settings_.getGroupsEditorWindowPosition().value().maximised);

  ASSERT_TRUE(settings_.getCompareLoadOrdersWindowPosition().has_value());
  EXPECT_EQ(9, settings_.getCompareLoadOrdersWindowPosition().value().top);
  EXPECT_EQ(10, settings_.getCompareLoadOrdersWindowPosition().value().bottom);
  EXPECT_EQ(11, settings_.getCompareLoadOrdersWindowPosition().value().left);
  EXPECT_EQ(12, settings_.getCompareLoadOrdersWindowPosition().value().right);
  EXPECT_TRUE(settings_.getCompareLoadOrdersWindowPosition().value().maximised);

  EXPECT_EQ("Game Name", settings_.getGameSettings().at(0).getName());

  EXPECT_FALSE(settings_.getFilters().hideBashTags);
  EXPECT_TRUE(settings_.getFilters().hideCRCs);

  EXPECT_EQ(1, settings_.getLanguages().size());
  EXPECT_EQ(cLanguage({"en", "English"}), settings_.getLanguages()[0]);
}

TEST_F(LootSettingsTest, saveShouldWriteSettingsToPassedTomlFile) {
  const std::string lastGame = "Skyrim";

  GeneralSettings generalSettings;
  generalSettings.enableDebugLogging = true;
  generalSettings.updateMasterlistBeforeSort = true;
  generalSettings.enableLootUpdateCheck = false;
  generalSettings.defaultGame = "Oblivion";
  generalSettings.language = "fr";
  generalSettings.theme = "dark";
  generalSettings.preludeSource = "../prelude";

  WindowPosition windowPosition;
  windowPosition.top = 1;
  windowPosition.bottom = 2;
  windowPosition.left = 3;
  windowPosition.right = 4;
  windowPosition.maximised = true;

  WindowPosition groupsEditorWindowPosition;
  groupsEditorWindowPosition.top = 5;
  groupsEditorWindowPosition.bottom = 6;
  groupsEditorWindowPosition.left = 7;
  groupsEditorWindowPosition.right = 8;
  groupsEditorWindowPosition.maximised = true;

  WindowPosition compareLoadOrdersWindowPosition;
  compareLoadOrdersWindowPosition.top = 9;
  compareLoadOrdersWindowPosition.bottom = 10;
  compareLoadOrdersWindowPosition.left = 11;
  compareLoadOrdersWindowPosition.right = 12;
  compareLoadOrdersWindowPosition.maximised = true;

  std::vector<HiddenMessage> hiddenMessages{
      HiddenMessage{"", "general message"},
      HiddenMessage{"plugin name", "plugin message"}};

  std::vector<GameSettings> games({
      GameSettings(GameId::tes4, "")
          .setName("Game Name")
          .setMinimumHeaderVersion(2.5)
          .setHiddenMessages(hiddenMessages),
  });
  FilterSettings filters;
  filters.hideBashTags = false;
  filters.hideCRCs = true;

  settings_.storeLastGame(lastGame);
  settings_.storeGeneralSettings(generalSettings);

  settings_.storeMainWindowPosition(windowPosition);
  settings_.storeGroupsEditorWindowPosition(groupsEditorWindowPosition);
  settings_.storeCompareLoadOrdersWindowPosition(
      compareLoadOrdersWindowPosition);
  settings_.storeGameSettings(std::vector<GameSettings>(games));
  settings_.storeFilters(filters);

  settings_.save(settingsFile_);

  LootSettings settings;
  settings.load(settingsFile_, {});

  EXPECT_TRUE(settings.isDebugLoggingEnabled());
  EXPECT_TRUE(settings.isMasterlistUpdateBeforeSortEnabled());
  EXPECT_FALSE(settings.isLootUpdateCheckEnabled());
  EXPECT_EQ(generalSettings.defaultGame, settings.getDefaultGame());
  EXPECT_EQ(lastGame, settings.getLastGame());
  EXPECT_EQ(generalSettings.language, settings.getLanguage());
  EXPECT_EQ(generalSettings.theme, settings.getTheme());
  EXPECT_EQ(generalSettings.preludeSource, settings.getPreludeSource());

  ASSERT_TRUE(settings_.getMainWindowPosition().has_value());
  EXPECT_EQ(1, settings_.getMainWindowPosition().value().top);
  EXPECT_EQ(2, settings.getMainWindowPosition().value().bottom);
  EXPECT_EQ(3, settings.getMainWindowPosition().value().left);
  EXPECT_EQ(4, settings.getMainWindowPosition().value().right);
  EXPECT_TRUE(settings.getMainWindowPosition().value().maximised);

  ASSERT_TRUE(settings_.getGroupsEditorWindowPosition().has_value());
  EXPECT_EQ(5, settings_.getGroupsEditorWindowPosition().value().top);
  EXPECT_EQ(6, settings.getGroupsEditorWindowPosition().value().bottom);
  EXPECT_EQ(7, settings.getGroupsEditorWindowPosition().value().left);
  EXPECT_EQ(8, settings.getGroupsEditorWindowPosition().value().right);
  EXPECT_TRUE(settings.getGroupsEditorWindowPosition().value().maximised);

  ASSERT_TRUE(settings_.getCompareLoadOrdersWindowPosition().has_value());
  EXPECT_EQ(9, settings_.getCompareLoadOrdersWindowPosition().value().top);
  EXPECT_EQ(10, settings.getCompareLoadOrdersWindowPosition().value().bottom);
  EXPECT_EQ(11, settings.getCompareLoadOrdersWindowPosition().value().left);
  EXPECT_EQ(12, settings.getCompareLoadOrdersWindowPosition().value().right);
  EXPECT_TRUE(settings.getCompareLoadOrdersWindowPosition().value().maximised);

  EXPECT_EQ(games[0].getId(), settings.getGameSettings().at(0).getId());
  EXPECT_EQ(games[0].getName(), settings.getGameSettings().at(0).getName());
  EXPECT_EQ(games[0].getMinimumHeaderVersion(),
            settings.getGameSettings().at(0).getMinimumHeaderVersion());
  EXPECT_EQ(hiddenMessages,
            settings.getGameSettings().at(0).getHiddenMessages());

  EXPECT_EQ(filters.hideBashTags, settings.getFilters().hideBashTags);
  EXPECT_EQ(filters.hideCRCs, settings.getFilters().hideCRCs);
}

TEST_F(LootSettingsTest, storeGameSettingsShouldReplaceExistingGameSettings) {
  ASSERT_EQ(0, settings_.getGameSettings().size());

  settings_.storeGameSettings(
      {GameSettings(GameId::tes3, ""), GameSettings(GameId::tes4, "")});

  ASSERT_EQ(2, settings_.getGameSettings().size());
  EXPECT_EQ(GameId::tes3, settings_.getGameSettings()[0].getId());
  EXPECT_EQ(GameId::tes4, settings_.getGameSettings()[1].getId());

  settings_.storeGameSettings({GameSettings(GameId::tes5, "")});

  ASSERT_EQ(1, settings_.getGameSettings().size());
  EXPECT_EQ(GameId::tes5, settings_.getGameSettings()[0].getId());
}

TEST_F(LootSettingsTest, storeLastGameShouldReplaceExistingValue) {
  settings_.storeLastGame("Fallout3");

  EXPECT_EQ("Fallout3", settings_.getLastGame());
}

TEST_F(LootSettingsTest, storeMainWindowPositionShouldReplaceExistingValue) {
  WindowPosition expectedPosition;
  expectedPosition.top = 1;
  settings_.storeMainWindowPosition(expectedPosition);

  ASSERT_TRUE(settings_.getMainWindowPosition().has_value());
  WindowPosition actualPosition = settings_.getMainWindowPosition().value();
  EXPECT_EQ(expectedPosition.top, actualPosition.top);
  EXPECT_EQ(expectedPosition.bottom, actualPosition.bottom);
  EXPECT_EQ(expectedPosition.left, actualPosition.left);
  EXPECT_EQ(expectedPosition.right, actualPosition.right);
}

TEST_F(LootSettingsTest,
       storeGroupsEditorWindowPositionShouldReplaceExistingValue) {
  WindowPosition expectedPosition;
  expectedPosition.top = 1;
  settings_.storeGroupsEditorWindowPosition(expectedPosition);

  ASSERT_TRUE(settings_.getGroupsEditorWindowPosition().has_value());
  WindowPosition actualPosition =
      settings_.getGroupsEditorWindowPosition().value();
  EXPECT_EQ(expectedPosition.top, actualPosition.top);
  EXPECT_EQ(expectedPosition.bottom, actualPosition.bottom);
  EXPECT_EQ(expectedPosition.left, actualPosition.left);
  EXPECT_EQ(expectedPosition.right, actualPosition.right);
}

TEST_F(LootSettingsTest,
       storeCompareLoadOrdersWindowPositionShouldReplaceExistingValue) {
  WindowPosition expectedPosition;
  expectedPosition.top = 1;
  settings_.storeCompareLoadOrdersWindowPosition(expectedPosition);

  ASSERT_TRUE(settings_.getCompareLoadOrdersWindowPosition().has_value());
  WindowPosition actualPosition =
      settings_.getCompareLoadOrdersWindowPosition().value();
  EXPECT_EQ(expectedPosition.top, actualPosition.top);
  EXPECT_EQ(expectedPosition.bottom, actualPosition.bottom);
  EXPECT_EQ(expectedPosition.left, actualPosition.left);
  EXPECT_EQ(expectedPosition.right, actualPosition.right);
}

TEST_F(LootSettingsTest, updateLastVersionShouldSetValueToCurrentLootVersion) {
  std::ofstream out(settingsFile_);
  out << "lastVersion = \"0.7.1\"" << std::endl;
  out.close();

  settings_.load(settingsFile_, {});
  settings_.updateLastVersion();

  EXPECT_EQ(getLootVersion(), settings_.getLastVersion());
}

TEST(findPreferredLanguage, shouldReturnNulloptIfThereAreNoPreferredLanguages) {
  EXPECT_FALSE(
      findPreferredLanguage({}, LootSettings().getLanguages()).has_value());
}

TEST(findPreferredLanguage, shouldReturnTheFirstPreferredLanguageThatMatches) {
  const auto languages = LootSettings().getLanguages();

  EXPECT_EQ("ru", findPreferredLanguage({"ru-RU", "ru", "en-US"}, languages));
  EXPECT_EQ("en", findPreferredLanguage({"en-US", "en", "ru"}, languages));
  EXPECT_EQ("de", findPreferredLanguage({"nl-NL", "nl", "de-DE"}, languages));
}
}

#endif
