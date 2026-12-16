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

#include "gui/state/game/game_settings.h"

#include <fmt/format.h>

#include <algorithm>

namespace {
::rust::String toRustString(std::string_view str) {
  return ::rust::String(str.data(), str.size());
}
::rust::Str toRustStr(std::string_view str) {
  return ::rust::Str(str.data(), str.size());
}
}

namespace loot {
std::string getDefaultMasterlistUrl(std::string_view repositoryName) {
  return std::string(rust::default_masterlist_url(toRustStr(repositoryName)));
}

std::string getDefaultMasterlistUrl(const GameId gameId) {
  const auto repoName = rust::default_masterlist_repo_name(gameId);

  return getDefaultMasterlistUrl(
      std::string_view(repoName.data(), repoName.size()));
}

GameSettings::GameSettings() : settings_(rust::default_game_settings()) {}

GameSettings::GameSettings(::rust::Box<rust::GameSettings>&& settings) :
    settings_(std::move(settings)) {}

GameSettings::GameSettings(const GameId gameId, std::string_view lootFolder) :
    settings_(rust::new_game_settings(
        gameId,
        ::rust::String(lootFolder.data(), lootFolder.size()))) {}

GameSettings::GameSettings(const GameSettings& other) :
    settings_(other.settings_->boxed_clone()) {}

GameSettings::GameSettings(GameSettings&& other) :
    settings_(std::move(other.settings_)) {}

GameSettings& GameSettings::operator=(const GameSettings& other) {
  settings_ = other.settings_->boxed_clone();
  return *this;
}

GameSettings& GameSettings::operator=(GameSettings&& other) {
  settings_ = std::move(other.settings_);
  return *this;
}

::rust::Box<rust::GameSettings> GameSettings::cloneInner() const {
  return settings_->boxed_clone();
}

const ::rust::Box<rust::GameSettings>& GameSettings::innerRef() const {
  return settings_;
}

GameId GameSettings::getId() const { return settings_->id(); }

std::string GameSettings::getName() const {
  return std::string(settings_->name());
}

std::string GameSettings::getFolderName() const {
  return std::string(settings_->loot_folder_name());
}

std::string GameSettings::getMasterFilename() const {
  return std::string(settings_->master_filename());
}

float GameSettings::getMinimumHeaderVersion() const {
  return settings_->minimum_header_version();
}

std::string GameSettings::getMasterlistSource() const {
  return std::string(settings_->masterlist_source());
}

std::filesystem::path GameSettings::getGamePath() const {
  const auto string = settings_->game_path();
  return std::filesystem::u8path(string.begin(), string.end());
}

std::filesystem::path GameSettings::getGameLocalPath() const {
  const auto string = settings_->game_local_path();
  return std::filesystem::u8path(string.begin(), string.end());
}

std::filesystem::path GameSettings::getDataPath() const {
  const auto string = settings_->data_path();
  return std::filesystem::u8path(string.begin(), string.end());
}

std::vector<HiddenMessage> GameSettings::getHiddenMessages() const {
  std::vector<HiddenMessage> vector;
  for (auto&& hidden : settings_->hidden_messages()) {
    vector.push_back(hidden);
  }

  return vector;
}

GameSettings& GameSettings::setName(std::string_view name) {
  settings_->set_name(toRustString(name.data()));
  return *this;
}

GameSettings& GameSettings::setMaster(std::string_view masterFile) {
  settings_->set_master_filename(toRustString(masterFile));
  return *this;
}

GameSettings& GameSettings::setMinimumHeaderVersion(
    float minimumHeaderVersion) {
  settings_->set_minimum_header_version(minimumHeaderVersion);
  return *this;
}

GameSettings& GameSettings::setMasterlistSource(std::string_view source) {
  settings_->set_masterlist_source(toRustString(source));
  return *this;
}

GameSettings& GameSettings::setGamePath(const std::filesystem::path& path) {
  settings_->set_game_path(toRustString(path.u8string()));
  return *this;
}

GameSettings& GameSettings::setGameLocalPath(
    const std::filesystem::path& path) {
  settings_->set_game_local_path(toRustString(path.u8string()));
  return *this;
}

GameSettings& GameSettings::setHiddenMessages(
    const std::vector<HiddenMessage>& hiddenMessages) {
  ::rust::Vec<HiddenMessage> vec;
  for (auto&& hidden : hiddenMessages) {
    vec.push_back(hidden);
  }

  settings_->set_hidden_messages(vec);
  return *this;
}

void GameSettings::hideMessage(std::string_view pluginName,
                               std::string_view messageText) {
  settings_->hide_message(toRustStr(pluginName), toRustStr(messageText));
}

bool GameSettings::hasHiddenGeneralMessages() const {
  return settings_->has_hidden_general_messages();
}

bool GameSettings::pluginHasHiddenMessages(std::string_view pluginName) const {
  return settings_->plugin_has_hidden_messages(toRustStr(pluginName));
}
}
