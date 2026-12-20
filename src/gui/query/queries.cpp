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

namespace loot {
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
