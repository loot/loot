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

#ifndef LOOT_GUI_QUERY_QUERIES
#define LOOT_GUI_QUERY_QUERIES

#include <filesystem>
#include <functional>
#include <optional>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "gui/plugin_item.h"
#include "gui/query/query.h"
#include "gui/state/change_count.h"
#include "gui/state/game/game.h"
#include "gui/state/game/games_manager.h"
#include "loot-cxx/src/lib.rs.h"

namespace loot {
void applySortedLoadOrder(gui::Game& game,
                          ChangeCount& counter,
                          const std::vector<std::string>& plugins);

std::vector<std::pair<std::string, std::optional<short>>> cancelSort(
    gui::Game& game,
    ChangeCount& counter);

std::vector<PluginItem> clearAllUserMetadata(gui::Game& game,
                                             std::string_view language);

std::optional<PluginItem> clearPluginUserMetadata(gui::Game& game,
                                                  std::string_view language,
                                                  std::string_view pluginName);

class GetGameDataQuery : public Query {
public:
  GetGameDataQuery(gui::Game& game,
                   std::filesystem::path&& preludePath,
                   std::string&& language,
                   std::function<void(std::string)>&& sendProgressUpdate);

  QueryResult executeLogic() override;

private:
  gui::Game* game_;
  std::filesystem::path preludePath_;
  std::string language_;
  std::function<void(std::string)> sendProgressUpdate_;
};

class ChangeGameQuery : public Query {
public:
  ChangeGameQuery(GamesManager& gamesManager,
                  GameSettings&& gameSettings,
                  std::filesystem::path&& preludePath,
                  std::string&& language,
                  std::function<void(std::string)>&& sendProgressUpdate);

  QueryResult executeLogic() override;

private:
  GamesManager* gamesManager_;
  std::filesystem::path preludePath_;
  GameSettings gameSettings_;
  std::string language_;
  std::function<void(std::string)> sendProgressUpdate_;
};

class GetOverlappingPluginsQuery : public Query {
public:
  GetOverlappingPluginsQuery(gui::Game& game,
                             std::string&& language,
                             std::string_view pluginName);

  QueryResult executeLogic() override;

private:
  std::vector<std::pair<PluginItem, bool>> getResult() const;

  gui::Game* game_;
  std::string language_;
  std::string pluginName_;
};

class SortPluginsQuery : public Query {
public:
  SortPluginsQuery(gui::Game& game,
                   ChangeCount& unappliedChangeCount,
                   std::string&& language,
                   std::function<void(std::string)>&& sendProgressUpdate);

  QueryResult executeLogic() override;

private:
  std::vector<PluginItem> getResult(
      const std::vector<std::string>& plugins) const;

  gui::Game* game_;
  std::string language_;
  ChangeCount* unappliedChangeCount_;
  std::function<void(std::string)> sendProgressUpdate_;
};

class OpaqueQuery : public Query {
public:
  explicit OpaqueQuery(
      ::rust::Box<rust::QueryHandle>&& query,
      std::unique_ptr<std::function<void(std::string)>>&& progressCallback);

  QueryResult executeLogic() override;

private:
  ::rust::Box<rust::QueryHandle> query_;
  std::unique_ptr<std::function<void(std::string)>> progressCallback_;
};
}

#endif
