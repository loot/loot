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

#ifndef LOOT_GUI_STATE_LOOT_SETTINGS
#define LOOT_GUI_STATE_LOOT_SETTINGS

#include <filesystem>
#include <mutex>
#include <optional>
#include <string>
#include <vector>

#include "gui/state/game/game_settings.h"
#include "loot-cxx/src/lib.rs.h"

namespace loot {
extern const std::string DEFAULT_PRELUDE_SOURCE;

typedef rust::Language Language;

typedef rust::SettingsMigrationResult LoadSettingsResult;

typedef rust::WindowPosition WindowPosition;

typedef rust::FilterSettings FilterSettings;

typedef rust::GeneralSettings GeneralSettings;

class LootSettings {
public:
  LootSettings();

  LoadSettingsResult load(const std::filesystem::path& file,
                          const std::vector<std::string>& preferredUILanguages);
  void save(const std::filesystem::path& file);

  bool isDebugLoggingEnabled() const;
  bool isMasterlistUpdateBeforeSortEnabled() const;
  bool isLootUpdateCheckEnabled() const;
  bool isNoSortingChangesDialogEnabled() const;
  bool isWarnOnCaseSensitiveGamePathsEnabled() const;
  std::string getDefaultGame() const;
  std::string getLastGame() const;
  std::string getLastVersion() const;
  std::string getLanguage() const;
  std::string getTheme() const;
  std::string getPreludeSource() const;
  std::optional<WindowPosition> getMainWindowPosition() const;
  std::optional<WindowPosition> getGroupsEditorWindowPosition() const;
  std::optional<WindowPosition> getCompareLoadOrdersWindowPosition() const;
  GeneralSettings getGeneralSettings() const;
  std::vector<GameSettings> getGameSettings() const;
  FilterSettings getFilters() const;
  std::vector<Language> getLanguages() const;

  void setLanguage(std::string_view languageLocaleCode);

  void storeGeneralSettings(const loot::GeneralSettings& generalSettings);
  void storeLastGame(std::string_view lastGame);
  void storeMainWindowPosition(const WindowPosition& position);
  void storeGroupsEditorWindowPosition(const WindowPosition& position);
  void storeCompareLoadOrdersWindowPosition(const WindowPosition& position);
  void storeGameSettings(std::vector<GameSettings>&& gameSettings);
  void storeFilters(const FilterSettings& filters);
  void updateLastVersion();

private:
  ::rust::Box<rust::LootSettings> settings_;

  mutable std::recursive_mutex mutex_;
};

// Find the first of the given preferred UI languages that matches one of the
// given supported languages. Preferred UI languages may be given as BCP 47
// language tags (e.g. pt-BR) or as POSIX locale names (e.g. pt_BR.UTF-8).
std::optional<std::string> findPreferredLanguage(
    const std::vector<std::string>& preferredUILanguages,
    const std::vector<Language>& supportedLanguages);
}

#endif
