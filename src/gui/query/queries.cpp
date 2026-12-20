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

#include "gui/query/queries.h"

#include <loot/plugin_interface.h>

#include <memory>

#include "gui/state/game/mapping.h"
#include "gui/state/logging.h"
#include "gui/translate.h"

namespace loot {
void applySortedLoadOrder(gui::Game& game,
                          ChangeCount& counter,
                          const std::vector<std::string>& plugins) {
  auto logger = getLogger();
  if (logger) {
    logger->trace("User has accepted sorted load order, applying it.");
  }

  game.setLoadOrder(plugins);
  counter.decrement();
}

std::vector<std::pair<std::string, std::optional<short>>> cancelSort(
    gui::Game& game,
    ChangeCount& counter) {
  auto logger = getLogger();
  if (logger) {
    logger->trace("User has rejected sorted load order, discarding it.");
  }

  counter.decrement();
  game.decrementSortCount();

  const std::function<std::pair<std::string, std::optional<short>>(
      std::shared_ptr<const PluginInterface>, std::optional<short>, bool)>
      mapper = [](std::shared_ptr<const PluginInterface> plugin,
                  std::optional<short> loadOrderIndex,
                  bool) {
        return std::make_pair(plugin->GetName(), loadOrderIndex);
      };

  return mapFromLoadOrderData(game, game.getLoadOrder(), mapper);
}

std::vector<PluginItem> clearAllUserMetadata(gui::Game& game,
                                             std::string_view language) {
  auto logger = getLogger();
  if (logger) {
    logger->debug("Clearing all user metadata.");
  }

  // Record which plugins have userlist entries.
  std::vector<std::string> userlistPlugins;
  for (const auto& pluginName : game.getLoadOrder()) {
    if (game.getUserMetadata(pluginName).has_value()) {
      userlistPlugins.push_back(pluginName);
    }
  }

  // Clear the user metadata.
  game.clearAllUserMetadata();
  game.saveUserMetadata();

  if (logger) {
    logger->trace(
        "Rederiving display metadata for {} plugins that had user "
        "metadata.",
        userlistPlugins.size());
  }

  return getPluginItems(userlistPlugins, game, language);
}

std::optional<PluginItem> clearPluginUserMetadata(gui::Game& game,
                                                  std::string_view language,
                                                  std::string_view pluginName) {
  auto logger = getLogger();
  if (logger) {
    logger->debug("Clearing user metadata for plugin {}", pluginName);
  }

  game.clearUserMetadata(pluginName);
  game.saveUserMetadata();

  auto plugin = game.getPlugin(pluginName);
  if (plugin) {
    return PluginItem(
        game.getSettings().getId(),
        *plugin,
        game,
        game.getActiveLoadOrderIndex(*plugin, game.getLoadOrder()),
        game.isPluginActive(plugin->GetName()),
        language);
  }

  return std::nullopt;
}

GetGameDataQuery::GetGameDataQuery(
    gui::Game& game,
    std::filesystem::path&& preludePath,
    std::string&& language,
    std::function<void(std::string)>&& sendProgressUpdate) :
    game_(&game),
    preludePath_(std::move(preludePath)),
    language_(std::move(language)),
    sendProgressUpdate_(std::move(sendProgressUpdate)) {}

QueryResult GetGameDataQuery::executeLogic() {
  sendProgressUpdate_(translate("Parsing, merging and evaluating metadata…"));

  /* If the game's plugins object is empty, this is the first time loading
     the game data, so also load the metadata lists. */
  bool isFirstLoad = game_->getPlugins().empty();

  std::mutex exceptionMutex;
  std::exception_ptr exceptionPointer;
  std::vector<std::thread> threads;

  threads.push_back(std::thread([&]() {
    try {
      game_->loadAllInstalledPlugins(true);
    } catch (...) {
      std::lock_guard<std::mutex> lock(exceptionMutex);
      if (exceptionPointer == nullptr) {
        exceptionPointer = std::current_exception();
      }
    }
  }));

  if (isFirstLoad) {
    threads.push_back(std::thread([&]() {
      try {
        game_->loadMetadata(preludePath_);
      } catch (...) {
        std::lock_guard<std::mutex> lock(exceptionMutex);
        if (exceptionPointer == nullptr) {
          exceptionPointer = std::current_exception();
        }
      }
    }));
  }

  threads.push_back(std::thread([&]() {
    try {
      game_->loadCreationClubPlugins();
    } catch (...) {
      std::lock_guard<std::mutex> lock(exceptionMutex);
      if (exceptionPointer == nullptr) {
        exceptionPointer = std::current_exception();
      }
    }
  }));

  for (auto& thread : threads) {
    if (thread.joinable()) {
      thread.join();
    }
  }

  if (exceptionPointer != nullptr) {
    std::rethrow_exception(exceptionPointer);
  }

  // Sort plugins into their load order.
  return getPluginItems(game_->getLoadOrder(), *game_, language_);
}

ChangeGameQuery::ChangeGameQuery(
    GamesManager& gamesManager,
    GameSettings&& gameSettings,
    std::filesystem::path&& preludePath,
    std::string&& language,
    std::function<void(std::string)>&& sendProgressUpdate) :
    gamesManager_(&gamesManager),
    preludePath_(std::move(preludePath)),
    gameSettings_(std::move(gameSettings)),
    language_(std::move(language)),
    sendProgressUpdate_(std::move(sendProgressUpdate)) {}

QueryResult ChangeGameQuery::executeLogic() {
  gamesManager_->setCurrentGame(std::move(gameSettings_));

  GetGameDataQuery subQuery(gamesManager_->getCurrentGame(),
                            std::move(preludePath_),
                            std::move(language_),
                            std::move(sendProgressUpdate_));

  return subQuery.executeLogic();
}

GetOverlappingPluginsQuery::GetOverlappingPluginsQuery(
    gui::Game& game,
    std::string&& language,
    std::string_view pluginName) :
    game_(&game), language_(std::move(language)), pluginName_(pluginName) {}

QueryResult GetOverlappingPluginsQuery::executeLogic() {
  auto logger = getLogger();
  if (logger) {
    logger->debug("Searching for plugins that overlap with {}", pluginName_);
  }

  // Checking for FormID overlap will only work if the plugins have been
  // loaded, so check if the plugins have been fully loaded, and if not load
  // all plugins.
  if (!game_->arePluginsFullyLoaded())
    game_->loadAllInstalledPlugins(false);

  return getResult();
}

std::vector<std::pair<PluginItem, bool>> GetOverlappingPluginsQuery::getResult()
    const {
  std::vector<std::pair<PluginItem, bool>> result;

  auto plugin = game_->getPlugin(pluginName_);
  if (!plugin) {
    throw std::runtime_error("The plugin \"" + pluginName_ +
                             "\" is not loaded.");
  }

  const std::function<std::pair<PluginItem, bool>(
      std::shared_ptr<const PluginInterface>, std::optional<short>, bool)>
      mapper = [&](std::shared_ptr<const PluginInterface> otherPlugin,
                   std::optional<short> loadOrderIndex,
                   bool isActive) {
        const auto pluginItem = PluginItem(game_->getSettings().getId(),
                                           *otherPlugin,
                                           *game_,
                                           loadOrderIndex,
                                           isActive,
                                           language_);
        const auto overlap = plugin->DoRecordsOverlap(*otherPlugin);

        return std::make_pair(pluginItem, overlap);
      };

  return mapFromLoadOrderData(*game_, game_->getLoadOrder(), mapper);
}

SortPluginsQuery::SortPluginsQuery(
    gui::Game& game,
    ChangeCount& unappliedChangeCount,
    std::string&& language,
    std::function<void(std::string)>&& sendProgressUpdate) :
    game_(&game),
    language_(std::move(language)),
    unappliedChangeCount_(&unappliedChangeCount),
    sendProgressUpdate_(std::move(sendProgressUpdate)) {}

QueryResult SortPluginsQuery::executeLogic() {
  auto logger = getLogger();
  if (logger) {
    logger->info("Beginning sorting operation.");
  }

  // Sort plugins into their load order.
  sendProgressUpdate_(translate("Sorting load order…"));
  std::vector<std::string> plugins = game_->sortPlugins();

  auto result = getResult(plugins);

  // plugins will be empty if there was a sorting error.
  if (!plugins.empty()) {
    game_->incrementSortCount();
    unappliedChangeCount_->increment();
  }

  if (logger) {
    logger->info("Sorting operation complete.");
  }

  return result;
}

std::vector<PluginItem> SortPluginsQuery::getResult(
    const std::vector<std::string>& plugins) const {
  return getPluginItems(plugins, *game_, language_);
}

OpaqueQuery::OpaqueQuery(
    ::rust::Box<rust::QueryHandle>&& query,
    std::unique_ptr<std::function<void(std::string)>>&& progressCallback) :
    query_(std::move(query)), progressCallback_(std::move(progressCallback)) {}

QueryResult OpaqueQuery::executeLogic() {
  auto result = query_->execute_logic();

  if (result->is_error()) {
    throw std::runtime_error(std::string(result->error_message()));
  }

  if (result->kind() == rust::QueryResultKind::pluginItems) {
    std::vector<PluginItem> items;
    for (const auto& item : result->take_plugin_items()) {
      items.push_back(toPluginItem(item));
    }

    return items;
  }

  if (result->kind() == rust::QueryResultKind::overlappingPlugins) {
    GetOverlappingPluginsResult items;
    for (const auto& item : result->take_overlapping_plugin_items()) {
      items.push_back(std::make_pair(toPluginItem(item.item), item.overlaps));
    }

    return items;
  }

  throw std::runtime_error("Unrecognised query results type");
}
}
