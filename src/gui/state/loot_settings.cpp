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

#include "gui/state/loot_settings.h"

#include <toml++/toml.h>

#include <algorithm>
#include <array>
#include <fstream>
#include <regex>
#include <set>

#include "gui/helpers.h"
#include "gui/state/logging.h"
#include "gui/string_algorithms.h"
#include "gui/version.h"

using std::lock_guard;
using std::recursive_mutex;

namespace {
bool isEmpty(const loot::rust::WindowPosition& pos) {
  return pos.left == 0 && pos.right == 0 && pos.top == 0 && pos.bottom == 0 &&
         !pos.maximised;
}
}

namespace loot {
const std::string DEFAULT_PRELUDE_SOURCE = fmt::format(
    "https://raw.githubusercontent.com/loot/prelude/{}/prelude.yaml",
    DEFAULT_MASTERLIST_BRANCH);

LootSettings::LootSettings() : settings_(rust::default_loot_settings()) {}

LoadSettingsResult LootSettings::load(
    const std::filesystem::path& file,
    const std::vector<std::string>& preferredUILanguages) {
  lock_guard<recursive_mutex> guard(mutex_);

  std::vector<::rust::Str> strs;
  for (const auto& element : preferredUILanguages) {
    strs.push_back(::rust::Str(element));
  }

  return settings_->load(file.u8string(),
                         ::rust::Slice<const ::rust::Str>(strs));
}

void LootSettings::save(const std::filesystem::path& file) {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->save(file.u8string());
}

bool LootSettings::isDebugLoggingEnabled() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return settings_->is_debug_logging_enabled();
}

bool LootSettings::isMasterlistUpdateBeforeSortEnabled() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return settings_->is_masterlist_update_before_sort_enabled();
}

bool LootSettings::isLootUpdateCheckEnabled() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return settings_->is_loot_update_check_enabled();
}

bool LootSettings::isNoSortingChangesDialogEnabled() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return settings_->is_no_sorting_changes_dialog_enabled();
}

bool LootSettings::isWarnOnCaseSensitiveGamePathsEnabled() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return settings_->is_warn_on_case_sensitive_game_paths_enabled();
}

std::string LootSettings::getDefaultGame() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return std::string(settings_->default_game());
}

std::string LootSettings::getLastGame() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return std::string(settings_->last_game());
}

std::string LootSettings::getLastVersion() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return std::string(settings_->last_version());
}

std::string LootSettings::getLanguage() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return std::string(settings_->language());
}

std::string LootSettings::getTheme() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return std::string(settings_->theme());
}

std::string LootSettings::getPreludeSource() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return std::string(settings_->prelude_source());
}

std::optional<WindowPosition> LootSettings::getMainWindowPosition() const {
  lock_guard<recursive_mutex> guard(mutex_);

  auto pos = settings_->main_window_position();
  if (isEmpty(pos)) {
    return std::nullopt;
  }

  return pos;
}

std::optional<WindowPosition> LootSettings::getGroupsEditorWindowPosition()
    const {
  lock_guard<recursive_mutex> guard(mutex_);

  auto pos = settings_->groups_editor_window_position();
  if (isEmpty(pos)) {
    return std::nullopt;
  }

  return pos;
}

std::optional<WindowPosition> LootSettings::getCompareLoadOrdersWindowPosition()
    const {
  lock_guard<recursive_mutex> guard(mutex_);

  auto pos = settings_->compare_load_orders_window_position();
  if (isEmpty(pos)) {
    return std::nullopt;
  }

  return pos;
}
GeneralSettings LootSettings::getGeneralSettings() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return settings_->general_settings();
}

std::vector<GameSettings> LootSettings::getGameSettings() const {
  lock_guard<recursive_mutex> guard(mutex_);

  std::vector<GameSettings> vector;
  for (const auto& settings : settings_->game_settings()) {
    vector.push_back(GameSettings(settings->boxed_clone()));
  }

  return vector;
}

FilterSettings LootSettings::getFilters() const {
  lock_guard<recursive_mutex> guard(mutex_);

  return settings_->filters();
}

std::vector<Language> LootSettings::getLanguages() const {
  lock_guard<recursive_mutex> guard(mutex_);

  std::vector<Language> languages;
  for (auto&& language : settings_->languages()) {
    languages.push_back(language);
  }

  return languages;
}

void LootSettings::setLanguage(std::string_view language) {
  lock_guard<recursive_mutex> guard(mutex_);

  auto general = settings_->general_settings();
  general.language = ::rust::String(language.data(), language.size());

  settings_->set_general_settings(general);
}

void LootSettings::storeGeneralSettings(
    const GeneralSettings& generalSettings) {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->set_general_settings(generalSettings);
}

void LootSettings::storeLastGame(std::string_view lastGame) {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->set_last_game(::rust::String(lastGame.data(), lastGame.size()));
}

void LootSettings::storeMainWindowPosition(const WindowPosition& position) {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->set_main_window_position(position);
}

void LootSettings::storeGroupsEditorWindowPosition(
    const WindowPosition& position) {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->set_groups_editor_window_position(position);
}

void LootSettings::storeCompareLoadOrdersWindowPosition(
    const WindowPosition& position) {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->set_compare_load_orders_window_position(position);
}

void LootSettings::storeGameSettings(std::vector<GameSettings>&& gameSettings) {
  lock_guard<recursive_mutex> guard(mutex_);

  ::rust::Vec<::rust::Box<rust::GameSettings>> vec;
  for (auto it = gameSettings.begin(); it != gameSettings.end(); ++it) {
    vec.push_back((*it).cloneInner());
  }

  settings_->set_game_settings(std::move(vec));
}

void LootSettings::storeFilters(const FilterSettings& filters) {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->set_filters(filters);
}

void LootSettings::updateLastVersion() {
  lock_guard<recursive_mutex> guard(mutex_);

  settings_->set_last_version(getLootVersion());
}

std::optional<std::string> findPreferredLanguage(
    const std::vector<std::string>& preferredUILanguages,
    const std::vector<Language>& supportedLanguages) {
  ::rust::Vec<Language> supLangVec;
  ::rust::Vec<::rust::Str> prefLangVec;
  for (const auto& lang : preferredUILanguages) {
    prefLangVec.push_back(::rust::Str(lang));
  }

  for (const auto& lang : supportedLanguages) {
    supLangVec.push_back(lang);
  }

  auto result = rust::find_preferred_language(
      ::rust::Slice<const ::rust::Str>(prefLangVec), supLangVec);

  if (result.empty()) {
    return std::nullopt;
  }

  return std::string(result);
}

}
