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

#include "gui/plugin_item.h"

#include <fmt/format.h>

#include "gui/helpers.h"
#include "gui/state/logging.h"
#include "gui/string_algorithms.h"
#include "gui/translate.h"
#include "libloot/convert.h"

namespace loot {
bool PluginItem::containsMatchingText(
    const std::function<bool(std::string_view)> isMatch) const {
  if (isMatch(name)) {
    return true;
  }

  if (version.has_value() && isMatch(version.value())) {
    return true;
  }

  if (crc.has_value()) {
    auto crcText = crcToString(crc.value());
    if (isMatch(crcText)) {
      return true;
    }
  }

  for (const auto& tag : currentTags) {
    if (isMatch(tag)) {
      return true;
    }
  }

  for (const auto& tag : addTags) {
    if (isMatch(tag)) {
      return true;
    }
  }

  for (const auto& tag : removeTags) {
    if (isMatch(tag)) {
      return true;
    }
  }

  for (const auto& message : messages) {
    if (isMatch(message.text)) {
      return true;
    }
  }

  for (const auto& location : locations) {
    if (isMatch(location.GetName())) {
      return true;
    }
  }

  return false;
}

std::string PluginItem::getContentToSearch() const {
  std::string text = name;

  if (version.has_value()) {
    text += version.value();
  }

  if (crc.has_value()) {
    text += crcToString(crc.value());
  }

  for (const auto& tag : currentTags) {
    text += tag;
  }

  for (const auto& tag : addTags) {
    text += tag;
  }

  for (const auto& tag : removeTags) {
    text += tag;
  }

  for (const auto& message : messages) {
    text += message.text;
  }

  for (const auto& location : locations) {
    text += location.GetName();
  }

  return text;
}

std::string PluginItem::getMarkdownContent() const {
  std::string content = "# " + name + "\n\n";

  if (version.has_value()) {
    content += "- Version: " + version.value() + "\n";
  }

  if (crc.has_value()) {
    content += "- CRC: " + crcToString(crc.value()) + "\n";
  }

  if (loadOrderIndex.has_value()) {
    content += "- Load Order Index: " + getLoadOrderIndexText() + "\n";
  }

  std::vector<std::string> attributes;
  if (isActive) {
    attributes.push_back("Active");
  }

  if (isDirty) {
    attributes.push_back("Dirty");
  }

  if (isEmpty) {
    attributes.push_back("Empty");
  }

  if (isMaster) {
    attributes.push_back("Master Plugin");
  }

  if (isBlueprintMaster) {
    attributes.push_back("Blueprint Master Plugin");
  }

  if (isLightPlugin) {
    if (gameId == GameId::starfield) {
      attributes.push_back("Small Plugin");
    } else {
      attributes.push_back("Light Plugin");
    }
  }

  if (isMediumPlugin) {
    attributes.push_back("Medium Plugin");
  }

  if (loadsArchive) {
    attributes.push_back("Loads Archive");
  }

  if (hasUserMetadata) {
    attributes.push_back("Has User Metadata");
  }

  if (!attributes.empty()) {
    std::string attributesText;
    for (const auto& attribute : attributes) {
      attributesText += attribute + ", ";
    }
    content += "- Attributes: " +
               attributesText.substr(0, attributesText.length() - 2) + "\n";
  }

  if (cleaningUtility.has_value()) {
    content += "- Verified clean by: " + cleaningUtility.value() + "\n";
  }

  if (group.has_value()) {
    content += "- Group: " + group.value() + "\n";
  }

  if (!currentTags.empty()) {
    content += "- Current Bash Tags: " + str::join(currentTags, ", ") + "\n";
  }

  if (!addTags.empty()) {
    content += "- Add Bash Tags: " + str::join(addTags, ", ") + "\n";
  }

  if (!removeTags.empty()) {
    content += "- Remove Bash Tags: " + str::join(removeTags, ", ") + "\n";
  }

  if (!messages.empty()) {
    content += "\n" + messagesAsMarkdown(messages);
  }

  if (!locations.empty()) {
    content += "\n## Locations\n\n";

    for (const auto& location : locations) {
      content += "- [" + location.GetName() + "](" + location.GetURL() + ")\n";
    }
  }

  content += "\n";

  return content;
}

std::string PluginItem::getLoadOrderIndexText() const {
  if (loadOrderIndex.has_value()) {
    std::string formatString;
    if (isLightPlugin) {
      formatString = "FE {:03X}";
    } else if (isMediumPlugin) {
      formatString = "FD {:02X}";
    } else {
      formatString = "{:02X}";
    }

    return fmt::format(formatString, loadOrderIndex.value());
  } else {
    return "";
  }
}

PluginItem toPluginItem(loot::rust::PluginItem item) {
  loot::PluginItem output;
  output.gameId = item.game_id;
  output.name = std::string(item.name);
  output.loadOrderIndex =
      item.hasLoadOrderIndex
          ? std::optional(static_cast<short>(item.loadOrderIndex))
          : std::nullopt;
  output.crc = item.hasCrc ? std::optional(item.crc) : std::nullopt;
  output.version =
      item.hasVersion ? std::optional(std::string(item.version)) : std::nullopt;
  output.group =
      item.hasGroup ? std::optional(std::string(item.group)) : std::nullopt;
  output.cleaningUtility =
      item.hasCleaningUtility ? std::optional(std::string(item.cleaningUtility))
                              : std::nullopt;

  output.isActive = item.isActive;
  output.isDirty = item.isDirty;
  output.isEmpty = item.isEmpty;
  output.isMaster = item.isMaster;
  output.isBlueprintMaster = item.isBlueprintMaster;
  output.isLightPlugin = item.isLightPlugin;
  output.isMediumPlugin = item.isMediumPlugin;
  output.loadsArchive = item.loadsArchive;
  output.hasUserMetadata = item.hasUserMetadata;
  output.isCreationClubPlugin = item.isCreationClubPlugin;
  output.hasLoadAfterMetadata = item.hasLoadAfterMetadata;
  output.hasLoadAfterUserMetadata = item.hasLoadAfterUserMetadata;
  output.hasLoadOrderMetadata = item.hasLoadOrderMetadata;

  output.currentTags = loot::convert(item.currentTags);
  output.addTags = loot::convert(item.addTags);
  output.removeTags = loot::convert(item.removeTags);

  output.messages = toSourcedMessages(item.messages);

  for (const auto& location : item.locations) {
    output.locations.push_back(
        loot::Location(std::string(location.url), std::string(location.name)));
  }

  return output;
}
}
