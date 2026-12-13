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

#include "gui/state/game/group_node_positions.h"

#include "loot-cxx/src/lib.rs.h"

namespace loot {
std::vector<GroupNodePosition> loadGroupNodePositions(
    const std ::filesystem::path& filePath) {
  std::vector<GroupNodePosition> nodePositions;

  for (const auto& position : rust::load_node_positions(filePath.u8string())) {
    GroupNodePosition gnp;
    gnp.groupName = std::string(position.group_name);
    gnp.x = position.x;
    gnp.y = position.y;
    nodePositions.push_back(gnp);
  }

  return nodePositions;
}

void saveGroupNodePositions(const std ::filesystem::path& filePath,
                            const std::vector<GroupNodePosition>& positions) {
  ::rust::Vec<rust::NamedNodePosition> rustPositions;

  for (const auto& position : positions) {
    rust::NamedNodePosition nnp;
    nnp.group_name = position.groupName;
    nnp.x = position.x;
    nnp.y = position.y;
    rustPositions.push_back(nnp);
  }

  rust::save_node_positions(filePath.u8string(), rustPositions);
}
}
