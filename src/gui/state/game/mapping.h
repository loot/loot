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

#ifndef LOOT_GUI_STATE_GAME_MAPPING
#define LOOT_GUI_STATE_GAME_MAPPING

#include <algorithm>
#include <execution>
#include <functional>
#include <optional>
#include <string>
#include <tuple>
#include <variant>
#include <vector>

#include "gui/state/game/game.h"
#include "gui/state/logging.h"

namespace loot {
typedef std::
    tuple<std::shared_ptr<const PluginInterface>, std::optional<short>, bool>
        LoadOrderTuple;

std::vector<LoadOrderTuple> mapToLoadOrderTuples(
    const gui::Game& game,
    const std::vector<std::string>& loadOrder);

template<typename T>
std::vector<T> mapFromLoadOrderData(
    const gui::Game& game,
    const std::vector<std::string>& loadOrder,
    const std::function<T(std::shared_ptr<const PluginInterface>,
                          std::optional<short>,
                          bool)>& mapper) {
  const auto data = mapToLoadOrderTuples(game, loadOrder);

  // Now perform the mapping in a second loop that can be parallelised
  // (because sometimes the mapper is slow).
  //
  // Store mapped data in an std::variant because if the transformation is
  // fallible then there needs to be some way of detecting that. The second
  // type in the variant holds the exception message string if an exception
  // is thrown by the mapper.
  typedef std::variant<T, std::string> MappedDataOrError;
  const auto transformer = [&mapper](const LoadOrderTuple& loadOrderTuple) {
    try {
      const auto& [plugin, activeLoadOrderIndex, isActive] = loadOrderTuple;

      const auto mappedData = mapper(plugin, activeLoadOrderIndex, isActive);

      return MappedDataOrError(mappedData);
    } catch (const std::exception& e) {
      const auto logger = getLogger();
      if (logger) {
        logger->error(
            "Failed to map load order data to output type, exception is: {}",
            e.what());
      }
      return MappedDataOrError(e.what());
    }
  };

  // Can't use std::back_inserter as the output iterator when running the
  // transform in parallel, so presize the vector.
  std::vector<MappedDataOrError> maybeMappedData(data.size());

  std::transform(std::execution::par_unseq,
                 data.cbegin(),
                 data.cend(),
                 maybeMappedData.begin(),
                 transformer);

  std::vector<T> mappedData;
  mappedData.reserve(maybeMappedData.size());

  for (const auto& mappedDataOrError : maybeMappedData) {
    if (std::holds_alternative<T>(mappedDataOrError)) {
      mappedData.push_back(std::get<T>(mappedDataOrError));
    } else {
      throw std::runtime_error(std::get<std::string>(mappedDataOrError));
    }
  }

  return mappedData;
}
}

#endif
