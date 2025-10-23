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

#include "gui/qt/style.h"

#include <QtCore/QFile>
#include <QtCore/QTextStream>
#include <set>

#include "gui/qt/helpers.h"
#include "gui/state/logging.h"
#include "gui/string_algorithms.h"

namespace {
static constexpr std::string_view QSS_SUFFIX = ".theme.qss";

std::optional<QString> loadStyleSheet(const QString& resourcePath) {
  QFile file(resourcePath);
  if (!file.exists()) {
    return std::nullopt;
  }

  if (!file.open(QFile::ReadOnly | QFile::Text)) {
    const auto logger = loot::getLogger();
    if (logger) {
      logger->error("Failed to open stylesheet at {} due to error {}: {}",
                    resourcePath.toStdString(),
                    static_cast<int>(file.error()),
                    file.errorString().toStdString());
    }
    return std::nullopt;
  }
  QTextStream ts(&file);
  return ts.readAll();
}
}

namespace loot {
std::optional<QString> loadStyleSheet(const std::filesystem::path& themesPath,
                                      std::string_view themeName) {
  // First try loading the theme from the filesystem, then try loading from
  // built-in resources, then fall back to the default theme (which itself
  // will load from filesystem then built-in resources).
  const auto logger = getLogger();

  if (logger) {
    logger->debug("Loading style sheet for the \"{}\" theme...", themeName);
  }

  const auto filesystemPath =
      (themesPath / fmt::format("{}{}", themeName, QSS_SUFFIX));
  auto styleSheet =
      ::loadStyleSheet(QString::fromStdString(filesystemPath.u8string()));
  if (styleSheet.has_value()) {
    return styleSheet.value();
  }

  if (logger) {
    logger->debug(
        "Failed to find the style sheet for the \"{}\" theme in the "
        "filesystem, attempting to load from built-in resources...",
        themeName);
  }

  const auto builtInPath =
      QString(":/themes/%1.theme.qss").arg(fromUtf8(themeName));
  styleSheet = ::loadStyleSheet(builtInPath);
  if (styleSheet.has_value()) {
    return styleSheet.value();
  }

  if (logger) {
    logger->error(
        "Failed to find the style sheet for the \"{}\" theme in the filesystem "
        "or built-in resources.",
        themeName);
  }

  return std::nullopt;
}

std::vector<std::string> findThemes(const std::filesystem::path& themesPath) {
  std::set<std::string> themes(
      {"default", "default-light", "default-dark", "dark"});

  if (!std::filesystem::is_directory(themesPath)) {
    return {themes.begin(), themes.end()};
  }

  const auto logger = getLogger();
  for (const auto& entry : std::filesystem::directory_iterator(themesPath)) {
    if (!entry.is_regular_file()) {
      continue;
    }

    const auto filename = entry.path().filename().u8string();
    if (!str::aciEndsWith(filename, QSS_SUFFIX)) {
      continue;
    }

    if (logger) {
      logger->debug("Found theme QSS file: {}", filename);
    }

    std::string_view themeFullName(filename);
    themeFullName.remove_suffix(QSS_SUFFIX.size());

    std::string themeName;
    if (str::endsWith(themeFullName, LIGHT_THEME_SUFFIX)) {
      themeFullName.remove_suffix(LIGHT_THEME_SUFFIX.size());
      themeName = themeFullName;
    } else if (str::endsWith(themeFullName, DARK_THEME_SUFFIX)) {
      themeFullName.remove_suffix(DARK_THEME_SUFFIX.size());
      themeName = themeFullName;
    } else {
      themeName = themeFullName;
    }

    themes.insert(std::string(themeFullName));
    themes.insert(themeName);
  }

  return {themes.begin(), themes.end()};
}
}
