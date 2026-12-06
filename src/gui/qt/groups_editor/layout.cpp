/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet
    Copyright (C) 2024 Dirk Stolle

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

#include "gui/qt/groups_editor/layout.h"

#include "gui/qt/groups_editor/edge.h"
#include "loot-cxx/src/lib.rs.h"
#include "rust/cxx.h"

namespace loot {
std::map<Node*, QPointF> calculateGraphLayout(const std::vector<Node*>& nodes) {
  // Collect the node sizes.
  ::rust::Vec<rust::NodeSize> nodeSizes;
  nodeSizes.reserve(nodes.size());

  std::map<Node*, size_t> nodeIndexes;

  for (const auto node : nodes) {
    if (node == nullptr) {
      throw std::invalid_argument("nodes vector contains a null pointer");
    }

    const auto boundingRect =
        node->boundingRect().marginsRemoved(Node::MARGINS);

    rust::NodeSize nodeSize;
    nodeSize.height = boundingRect.height();
    nodeSize.width = boundingRect.width();

    nodeIndexes.emplace(node, nodeSizes.size());
    nodeSizes.push_back(nodeSize);
  }

  // Now collect the graph edges.
  ::rust::Vec<rust::Edge> edges;
  for (const auto node : nodes) {
    const auto fromGraphNode = nodeIndexes.find(node);
    if (fromGraphNode == nodeIndexes.end()) {
      throw std::logic_error("Node is not in graph");
    }

    if (node == nullptr) {
      throw std::invalid_argument("nodes vector contains a null pointer");
    }

    for (const auto outEdge : node->getOutEdges()) {
      if (outEdge == nullptr) {
        throw std::invalid_argument("nodes vector contains a null pointer");
      }

      const auto toGraphNode = nodeIndexes.find(outEdge->getDestNode());
      if (toGraphNode == nodeIndexes.end()) {
        throw std::logic_error("Node is not in graph");
      }

      rust::Edge edge;
      edge.source = fromGraphNode->second;
      edge.destination = toGraphNode->second;

      edges.push_back(edge);
    }
  }

  const auto nodePositionsByIndex = rust::calculate_graph_layout(
      nodeSizes,
      edges);

  std::map<Node*, QPointF> nodePositions;

  for (size_t i = 0; i < nodePositionsByIndex.size(); ++i) {
    QPointF position(nodePositionsByIndex[i].x, nodePositionsByIndex[i].y);

    nodePositions.emplace(nodes.at(i), position);
  }

  return nodePositions;
}
}
