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

#include <variant>

#include "gui/helpers.h"
#include "gui/state/game/mapping.h"
#include "gui/state/logging.h"
#include "gui/string_algorithms.h"
#include "gui/translate.h"
#include "libloot/convert.h"

namespace {
using loot::getLogger;
using loot::PluginMetadata;
using loot::SourcedMessage;
using loot::gui::Game;

SourcedMessage createEvalFailedMessage(std::string_view pluginName,
                                       std::string_view what) {
  return loot::createPlainTextSourcedMessage(
      loot::MessageType::error,
      loot::MessageSource::conditionEvalFailed,
      fmt::format(
          loot::translate("\"{0}\" contains a condition that could not be "
                          "evaluated. Details: {1}"),
          pluginName,
          what));
}

std::variant<std::optional<PluginMetadata>, SourcedMessage>
evaluateMasterlistMetadata(const Game& game, std::string_view pluginName) {
  try {
    return game.getMasterlistMetadata(pluginName, true);
  } catch (const std::exception& e) {
    auto logger = getLogger();
    if (logger) {
      logger->error(
          "\"{}\"'s masterlist metadata contains a condition that "
          "could not be evaluated. Details: {}",
          pluginName,
          e.what());
    }

    return createEvalFailedMessage(pluginName, e.what());
  }
}

std::variant<std::optional<PluginMetadata>, SourcedMessage>
evaluateUserlistMetadata(const Game& game, std::string_view pluginName) {
  try {
    return game.getUserMetadata(pluginName, true);
  } catch (const std::exception& e) {
    auto logger = getLogger();
    if (logger) {
      logger->error(
          "\"{}\"'s user metadata contains a condition that could "
          "not be evaluated. Details: {}",
          pluginName,
          e.what());
    }

    return createEvalFailedMessage(pluginName, e.what());
  }
}

std::pair<PluginMetadata, std::vector<SourcedMessage>> evaluateMetadata(
    const Game& game,
    std::string_view pluginName) {
  std::vector<SourcedMessage> evalErrors;

  const auto evaluatedMasterlistMetadata =
      evaluateMasterlistMetadata(game, pluginName);
  const auto evaluatedUserMetadata = evaluateUserlistMetadata(game, pluginName);

  PluginMetadata metadata(pluginName);

  if (std::holds_alternative<SourcedMessage>(evaluatedUserMetadata)) {
    evalErrors.push_back(std::get<SourcedMessage>(evaluatedUserMetadata));
  } else {
    const auto& userMetadata =
        std::get<std::optional<PluginMetadata>>(evaluatedUserMetadata);
    if (userMetadata.has_value()) {
      metadata = userMetadata.value();
    }
  }

  if (std::holds_alternative<SourcedMessage>(evaluatedMasterlistMetadata)) {
    evalErrors.push_back(std::get<SourcedMessage>(evaluatedMasterlistMetadata));
  } else {
    const auto& masterlistMetadata =
        std::get<std::optional<PluginMetadata>>(evaluatedMasterlistMetadata);
    if (masterlistMetadata.has_value()) {
      metadata.MergeMetadata(masterlistMetadata.value());
    }
  }

  return {metadata, evalErrors};
}
}

namespace loot {
PluginItem::PluginItem(GameId gameId,
                       const PluginInterface& plugin,
                       const gui::Game& game,
                       const std::optional<short>& loadOrderIndex,
                       const bool isActive,
                       std::string_view language) :
    gameId(gameId),
    name(plugin.GetName()),
    loadOrderIndex(loadOrderIndex),
    crc(plugin.GetCRC()),
    version(plugin.GetVersion()),
    isActive(isActive),
    isEmpty(plugin.IsEmpty()),
    isMaster(plugin.IsMaster()),
    isBlueprintMaster(plugin.IsMaster() && plugin.IsBlueprintPlugin()),
    isLightPlugin(plugin.IsLightPlugin()),
    isMediumPlugin(plugin.IsMediumPlugin()),
    loadsArchive(plugin.LoadsArchive()),
    isCreationClubPlugin(game.isCreationClubPlugin(plugin.GetName())) {
  auto userMetadata = game.getUserMetadata(plugin.GetName());
  if (userMetadata.has_value()) {
    hasUserMetadata = !userMetadata.value().HasNameOnly();
    hasLoadAfterUserMetadata =
        !userMetadata.value().GetLoadAfterFiles().empty();
  }

  const auto [evaluatedMetadata, evalErrors] =
      evaluateMetadata(game, plugin.GetName());

  isDirty = !evaluatedMetadata.GetDirtyInfo().empty();
  hasLoadAfterMetadata = !evaluatedMetadata.GetLoadAfterFiles().empty();
  hasLoadOrderMetadata = !evaluatedMetadata.GetLoadAfterFiles().empty() ||
                         !evaluatedMetadata.GetRequirements().empty() ||
                         evaluatedMetadata.GetGroup().has_value();

  group = evaluatedMetadata.GetGroup();

  messages.insert(messages.end(), evalErrors.begin(), evalErrors.end());

  const auto evaluatedMessages =
      toSourcedMessages(evaluatedMetadata.GetMessages(),
                        MessageSource::messageMetadata,
                        language);
  messages.insert(
      messages.end(), evaluatedMessages.begin(), evaluatedMessages.end());

  const auto validityMessages =
      game.checkInstallValidity(plugin, evaluatedMetadata, language);
  messages.insert(
      messages.end(), validityMessages.begin(), validityMessages.end());

  if (!evaluatedMetadata.GetCleanInfo().empty()) {
    cleaningUtility =
        evaluatedMetadata.GetCleanInfo().begin()->GetCleaningUtility();
  }

  for (const auto& tag : plugin.GetBashTags()) {
    currentTags.push_back(tag);
  }

  for (const auto& tag : evaluatedMetadata.GetTags()) {
    if (tag.IsAddition()) {
      addTags.push_back(tag.GetName());
    } else {
      removeTags.push_back(tag.GetName());
    }
  }

  locations = evaluatedMetadata.GetLocations();

  // Set numbered names for locations with no existing name so that URLs
  // don't appear in the UI.
  if (locations.size() == 1 && locations[0].GetName().empty()) {
    locations[0] = Location(locations[0].GetURL(), translate("Location"));
  } else if (locations.size() > 1) {
    for (size_t i = 0; i < locations.size(); i += 1) {
      if (locations[i].GetName().empty()) {
        const auto locationName = fmt::format(translate("Location {0}"), i + 1);
        locations[i] = Location(locations[i].GetURL(), locationName);
      }
    }
  }
}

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

std::vector<PluginItem> getPluginItems(
    const std::vector<std::string>& pluginNames,
    const gui::Game& game,
    std::string_view language) {
  const std::function<PluginItem(
      std::shared_ptr<const PluginInterface>, std::optional<short>, bool)>
      mapper = [&](std::shared_ptr<const PluginInterface> plugin,
                   std::optional<short> loadOrderIndex,
                   bool isActive) {
        return PluginItem(game.getSettings().getId(),
                          *plugin,
                          game,
                          loadOrderIndex,
                          isActive,
                          language);
      };

  return mapFromLoadOrderData(game, pluginNames, mapper);
}
}
