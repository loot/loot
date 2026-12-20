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

#include "gui/qt/plugin_item_filter_model.h"

#include <string_view>

#include "gui/plugin_item.h"
#include "gui/qt/plugin_item_model.h"
#include "gui/string_algorithms.h"
#include "loot/metadata/group.h"

namespace loot {
PluginItemFilterModel::PluginItemFilterModel(QObject* parent) :
    QSortFilterProxyModel(parent) {}

void PluginItemFilterModel::setFiltersState(PluginFiltersState&& state) {
#if QT_VERSION >= QT_VERSION_CHECK(6, 9, 0)
  beginFilterChange();
#endif

  filterState = std::move(state);

#if QT_VERSION >= QT_VERSION_CHECK(6, 10, 0)
  endFilterChange(QSortFilterProxyModel::Direction::Rows);
#else
  invalidateFilter();
#endif
}

void PluginItemFilterModel::setFiltersState(
    PluginFiltersState&& state,
    std::vector<std::string>&& newOverlappingPluginNames) {
#if QT_VERSION >= QT_VERSION_CHECK(6, 9, 0)
  beginFilterChange();
#endif

  filterState = std::move(state);
  this->overlappingPluginNames = std::move(newOverlappingPluginNames);

#if QT_VERSION >= QT_VERSION_CHECK(6, 10, 0)
  endFilterChange(QSortFilterProxyModel::Direction::Rows);
#else
  invalidateFilter();
#endif
}

void PluginItemFilterModel::setSearchResults(QModelIndexList results) {
  std::set<int> resultRows;
  for (const auto& result : results) {
    resultRows.insert(result.row());
  }

  for (int row = 1; row < rowCount(); row += 1) {
    const auto index = this->index(row, PluginItemModel::CARDS_COLUMN);
    const auto isNewResult = resultRows.find(row) != resultRows.end();

    // When setting new search results, there is no initial current result.
    const SearchResultData newValue(isNewResult, false);
    setData(index, QVariant::fromValue(newValue), SearchResultRole);
  }
}

void PluginItemFilterModel::clearSearchResults() { setSearchResults({}); }

bool PluginItemFilterModel::filterAcceptsRow(
    int sourceRow,
    const QModelIndex& sourceParent) const {
  if (sourceRow == 0) {
    // The general information card is never filtered out.
    return true;
  }

  const auto sourceIndex = sourceModel()->index(
      sourceRow, PluginItemModel::CARDS_COLUMN, sourceParent);

  auto item = sourceIndex.data(FilteredContentRole).value<PluginItem>();

  if (filterState.hideInactivePlugins && !item.isActive) {
    return false;
  }

  if (filterState.hideMessagelessPlugins && item.messages.empty()) {
    return false;
  }

  if (filterState.hideCreationClubPlugins && item.isCreationClubPlugin) {
    return false;
  }

  if (filterState.showOnlyEmptyPlugins && !item.isEmpty) {
    return false;
  }

  if (filterState.showOnlyPluginsWithLoadAfterMetadata &&
      !item.hasLoadAfterMetadata) {
    return false;
  }

  if (filterState.showOnlyPluginsWithLoadAfterUserMetadata &&
      !item.hasLoadAfterUserMetadata) {
    return false;
  }

  if (filterState.showOnlyPluginsWithoutLoadOrderMetadata &&
      item.hasLoadOrderMetadata) {
    return false;
  }

  if (filterState.groupName.has_value() &&
      item.group.value_or(std::string(Group::DEFAULT_NAME)) !=
          filterState.groupName.value()) {
    return false;
  }

  if (std::holds_alternative<std::string>(filterState.content) &&
      !item.containsMatchingText([&](std::string_view haystack) {
        return str::aciContains(haystack,
                                std::get<std::string>(filterState.content));
      })) {
    return false;
  }

  if (std::holds_alternative<QRegularExpression>(filterState.content) &&
      !item.containsMatchingText([&](std::string_view haystack) {
        return std::get<QRegularExpression>(filterState.content)
            .match(QString::fromUtf8(haystack))
            .hasMatch();
      })) {
    return false;
  }

  if (filterState.overlapPluginName.has_value()) {
    const auto hasOverlap =
        std::any_of(overlappingPluginNames.begin(),
                    overlappingPluginNames.end(),
                    [&](const auto& name) { return name == item.name; });

    if (!hasOverlap) {
      return false;
    }
  }

  return true;
}
}
