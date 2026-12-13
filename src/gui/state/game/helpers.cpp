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

#include <fmt/format.h>
#include <loot/api.h>

#include <QtCore/QDateTime>
#include <QtCore/QFile>
#include <QtCore/QJsonArray>
#include <QtCore/QJsonDocument>
#include <QtCore/QJsonObject>
#include <QtCore/QString>
#include <fstream>
#include <regex>

#include "gui/state/logging.h"
#include "gui/string_algorithms.h"
#include "gui/translate.h"
#include "loot-cxx/src/lib.rs.h"

namespace {
using loot::EdgeType;
using loot::GameId;
using loot::LoadOrderBackup;

constexpr std::string_view GHOST_EXTENSION = ".ghost";

::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}

std::optional<std::filesystem::path> getPathThatExists(
    GameId gameId,
    std::filesystem::path&& path) {
  if (std::filesystem::exists(path)) {
    return path;
  }

  if (gameId != GameId::openmw &&
      loot::hasPluginFileExtension(path.filename().u8string())) {
    path += GHOST_EXTENSION;

    if (std::filesystem::exists(path)) {
      return path;
    }
  }

  return std::nullopt;
}

template<typename I>
std::optional<std::filesystem::path> resolveGameFilePath(
    GameId gameId,
    const std::filesystem::path& filePath,
    const I begin,
    const I end) {
  for (auto it = begin; it != end; ++it) {
    const auto path = getPathThatExists(gameId, *it / filePath);
    if (path.has_value()) {
      return path;
    }
  }

  return std::nullopt;
}

std::string describeEdgeType(const EdgeType edgeType) {
  switch (edgeType) {
    case EdgeType::hardcoded:
      return "Hardcoded";
    case EdgeType::masterFlag:
      return "Master Flag";
    case EdgeType::master:
      return "Master";
    case EdgeType::masterlistRequirement:
      return "Masterlist Requirement";
    case EdgeType::userRequirement:
      return "User Requirement";
    case EdgeType::masterlistLoadAfter:
      return "Masterlist Load After";
    case EdgeType::userLoadAfter:
      return "User Load After";
    case EdgeType::masterlistGroup:
      return "Masterlist Group";
    case EdgeType::userGroup:
      return "User Group";
    case EdgeType::recordOverlap:
      return "Record Overlap";
    case EdgeType::assetOverlap:
      return "Asset Overlap";
    case EdgeType::tieBreak:
      return "Tie Break";
    case EdgeType::blueprintMaster:
      return "Blueprint Master";
    default:
      return "Unknown";
  }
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
  // As defined by <https://github.github.com/gfm/#ascii-punctuation-character>.
  static const std::regex ASCII_PUNCTUATION_CHARACTERS(
      "([!\"#$%&'()*+,\\-./:;<=>?@\\[\\\\\\]^_`{|}~])");
  std::string result;
  std::regex_replace(std::back_inserter(result),
                     text.begin(),
                     text.end(),
                     ASCII_PUNCTUATION_CHARACTERS,
                     "\\$1");
  return result;
}

std::string describeCycle(const std::vector<Vertex>& cycle) {
  std::string text = "\n\n";
  for (const auto& vertex : cycle) {
    text += vertex.GetName() + "\\\n";
    if (vertex.GetTypeOfEdgeToNextVertex().has_value()) {
      text += "&emsp;[" +
              describeEdgeType(vertex.GetTypeOfEdgeToNextVertex().value()) +
              "]\\\n";
    }
  }
  if (!cycle.empty()) {
    text += cycle[0].GetName();
  }

  return text;
}

std::vector<std::string> checkForRemovedPlugins(
    const std::vector<std::string>& pluginNamesBefore,
    const std::vector<std::string>& pluginNamesAfter) {
  // Plugin name case won't change, so can compare strings
  // without normalising case.
  std::set<std::string> pluginsSet(pluginNamesAfter.cbegin(),
                                   pluginNamesAfter.cend());

  std::vector<std::string> removedPlugins;
  for (std::string pluginName : pluginNamesBefore) {
    if (str::aciEndsWith(pluginName, GHOST_EXTENSION)) {
      pluginName =
          pluginName.substr(0, pluginName.size() - GHOST_EXTENSION.size());
    }

    if (pluginsSet.count(pluginName) == 0) {
      removedPlugins.push_back(pluginName);
    }
  }

  return removedPlugins;
}

std::vector<Tag> readBashTagsFile(std::istream& in) {
  std::vector<Tag> tags;
  for (std::string line; std::getline(in, line);) {
    if (line.empty() || line[0] == '#') {
      continue;
    }

    line = line.substr(0, line.find('#'));

    const auto entries = str::split(line, ',');

    for (const auto& entry : entries) {
      const auto trimmed = str::trimAsciiWhitespace(entry);

      if (trimmed.empty()) {
        continue;
      }

      if (trimmed[0] == '-') {
        tags.push_back(Tag(trimmed.substr(1), false));
      } else {
        tags.push_back(Tag(trimmed));
      }
    }
  }

  return tags;
}

std::vector<Tag> readBashTagsFile(const std::filesystem::path& dataPath,
                                  std::string_view pluginName) {
  static constexpr size_t PLUGIN_EXTENSION_LENGTH = 4;
  pluginName.remove_suffix(PLUGIN_EXTENSION_LENGTH);
  const auto filePath =
      dataPath / "BashTags" / fmt::format("{}.txt", pluginName);

  if (!std::filesystem::exists(filePath)) {
    return {};
  }

  std::ifstream in(filePath);

  return readBashTagsFile(in);
}

std::vector<std::string> getTagConflicts(const std::vector<Tag>& tags1,
                                         const std::vector<Tag>& tags2) {
  std::set<std::string> additions1;
  std::set<std::string> additions2;
  std::set<std::string> removals1;
  std::set<std::string> removals2;

  for (const auto& tag : tags1) {
    if (tag.IsAddition()) {
      additions1.insert(tag.GetName());
    } else {
      removals1.insert(tag.GetName());
    }
  }

  for (const auto& tag : tags2) {
    if (tag.IsAddition()) {
      additions2.insert(tag.GetName());
    } else {
      removals2.insert(tag.GetName());
    }
  }

  std::vector<std::string> conflicts;

  std::set_intersection(additions1.begin(),
                        additions1.end(),
                        removals2.begin(),
                        removals2.end(),
                        std::back_inserter(conflicts));

  std::set_intersection(additions2.begin(),
                        additions2.end(),
                        removals1.begin(),
                        removals1.end(),
                        std::back_inserter(conflicts));

  std::sort(conflicts.begin(), conflicts.end());

  return conflicts;
}

bool hasPluginFileExtension(std::string_view filename) {
  return str::aciEndsWith(filename, ".esp") ||
         str::aciEndsWith(filename, ".esm") ||
         str::aciEndsWith(filename, ".esl") ||
         str::aciEndsWith(filename, ".omwaddon") ||
         str::aciEndsWith(filename, ".omwgame") ||
         str::aciEndsWith(filename, ".omwscripts");
}

std::optional<std::filesystem::path> resolveGameFilePath(
    GameId gameId,
    const std::vector<std::filesystem::path>& externalDataPaths,
    const std::filesystem::path& dataPath,
    std::string_view filename) {
  const auto filePath = std::filesystem::u8path(filename);

  const auto externalPath =
      gameId == GameId::openmw
          ? ::resolveGameFilePath(gameId,
                                  filePath,
                                  externalDataPaths.rbegin(),
                                  externalDataPaths.rend())
          : ::resolveGameFilePath(gameId,
                                  filePath,
                                  externalDataPaths.begin(),
                                  externalDataPaths.end());

  if (externalPath.has_value()) {
    return externalPath;
  }

  return getPathThatExists(gameId, dataPath / filePath);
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
