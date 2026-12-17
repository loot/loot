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

#include "gui/state/game/helpers.h"

#include "gui/state/logging.h"
#include "loot-cxx/src/lib.rs.h"

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}

std::string_view asStringView(::rust::Str str) {
  return std::string_view(str.data(), str.size());
}

::rust::Vec<::rust::Box<loot::rust::Tag>> convertTags(
    const std::vector<loot::Tag>& tags) {
  ::rust::Vec<::rust::Box<loot::rust::Tag>> output;
  for (const auto& tag : tags) {
    auto suggestion = tag.IsAddition() ? loot::rust::TagSuggestion::Addition
                                       : loot::rust::TagSuggestion::Removal;
    output.push_back(
        loot::rust::new_tag(tag.GetName(), suggestion, tag.GetCondition()));
  }

  return output;
}
}

namespace loot {
void backupLoadOrder(const std::vector<std::string>& loadOrder,
                     const std::filesystem::path& backupDirectory) {
  std::vector<::rust::Str> loadOrderStrs;
  for (const auto& string : loadOrder) {
    loadOrderStrs.push_back(::rust::Str(string));
  }
  rust::create_automatic_load_order_backup(
      ::rust::Slice<const ::rust::Str>(loadOrderStrs),
      backupDirectory.u8string());
}

void backupLoadOrder(const std::vector<std::string>& loadOrder,
                     const std::filesystem::path& backupDirectory,
                     std::string_view name) {
  std::vector<::rust::Str> loadOrderStrs;
  for (const auto& string : loadOrder) {
    loadOrderStrs.push_back(::rust::Str(string));
  }

  rust::create_named_load_order_backup(
      ::rust::Slice<const ::rust::Str>(loadOrderStrs),
      backupDirectory.u8string(),
      ::rust::Str(name.data(), name.size()));
}

std::vector<LoadOrderBackup> findLoadOrderBackups(
    const std::filesystem::path& backupDirectory) {
  auto backups = rust::find_load_order_backups(backupDirectory.u8string());

  std::vector<LoadOrderBackup> results;
  for (const auto& backup : backups) {
    LoadOrderBackup result;
    result.path = std::string(backup.name);
    result.name = std::string(backup.name);
    result.unixTimestampMs = backup.unix_timestamp_ms;
    result.autoDelete = backup.auto_delete;

    for (const auto& str : backup.load_order) {
      result.loadOrder.push_back(std::string(str));
    }

    results.push_back(result);
  }

  return results;
}

std::string escapeMarkdownASCIIPunctuation(std::string_view text) {
  return std::string(rust::escape_markdown_ascii_punctuation(asStr(text)));
}

std::string describeCycle(const std::vector<Vertex>& cycle) {
  ::rust::Vec<::rust::Box<rust::Vertex>> vertexes;
  for (const auto& vertex : cycle) {
    auto optional = vertex.GetTypeOfEdgeToNextVertex();
    // This static cast is a bad idea, as it relies on the two EdgeType enums
    // having the same values in the same order.
    // It's only temporary while there are two libloots.
    rust::EdgeType edgeType =
        optional.has_value() ? static_cast<rust::EdgeType>(optional.value())
                             : rust::EdgeType::None;
    vertexes.push_back(rust::new_vertex(vertex.GetName(), edgeType));
  }

  return std::string(rust::describe_cycle(std::move(vertexes)));
}

std::vector<std::string> checkForRemovedPlugins(
    const std::vector<std::string>& pluginNamesBefore,
    const std::vector<std::string>& pluginNamesAfter) {
  std::vector<::rust::Str> beforeStrs;
  std::vector<::rust::Str> afterStrs;

  for (const auto& string : pluginNamesBefore) {
    beforeStrs.push_back(::rust::Str(string));
  }
  for (const auto& string : pluginNamesAfter) {
    afterStrs.push_back(::rust::Str(string));
  }

  auto result = rust::find_removed_plugin_names(
      ::rust::Slice<const ::rust::Str>(beforeStrs),
      ::rust::Slice<const ::rust::Str>(afterStrs));

  std::vector<std::string> removedPlugins;
  for (const auto& string : result) {
    removedPlugins.push_back(std::string(string));
  }

  return removedPlugins;
}

std::vector<Tag> readBashTagsFile(const std::filesystem::path& dataPath,
                                  std::string_view pluginName) {
  auto tags = rust::read_bash_tags_file(dataPath.u8string(), asStr(pluginName));

  std::vector<Tag> output;
  for (const auto& tag : tags) {
    output.push_back(Tag(asStringView(tag.name()),
                         tag.is_addition(),
                         asStringView(tag.condition())));
  }

  return output;
}

std::vector<std::string> getTagConflicts(const std::vector<Tag>& tags1,
                                         const std::vector<Tag>& tags2) {
  auto result = rust::get_tag_conflicts(convertTags(tags1), convertTags(tags2));

  std::vector<std::string> conflicts;
  for (const auto& string : result) {
    conflicts.push_back(std::string(string));
  }

  return conflicts;
}

bool hasPluginFileExtension(GameId gameId, std::string_view filename) {
  return rust::has_plugin_file_extension(gameId, asStr(filename));
}

std::optional<std::filesystem::path> resolveGameFilePath(
    GameId gameId,
    const std::vector<std::filesystem::path>& externalDataPaths,
    const std::filesystem::path& dataPath,
    std::string_view filename) {
  std::vector<std::string> externalStrings;
  std::vector<::rust::Str> externalStrs;

  for (const auto& path : externalDataPaths) {
    externalStrings.push_back(path.u8string());
    externalStrs.push_back(::rust::Str(externalStrings.back()));
  }

  auto result = rust::resolve_game_file_path(
      gameId,
      ::rust::Slice<const ::rust::Str>(externalStrs),
      dataPath.u8string(),
      asStr(filename));

  if (result.empty()) {
    return std::nullopt;
  }

  return std::filesystem::u8path(result.begin(), result.end());
}

bool isOfficialPlugin(const GameId gameId, const std::string& pluginName) {
  try {
    return rust::is_official_plugin(gameId, asStr(pluginName));
  } catch (const std::exception& e) {
    const auto logger = getLogger();
    if (logger) {
      logger->error("Exception thrown in isOfficialPlugin() for {}: {}",
                    pluginName,
                    e.what());
    }
  }

  return false;
}
}
