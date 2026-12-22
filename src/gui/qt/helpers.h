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

#ifndef LOOT_GUI_QT_HELPERS
#define LOOT_GUI_QT_HELPERS

#include <loot/metadata/message_content.h>

#include <QtCore/QByteArray>
#include <QtCore/QMetaType>
#include <QtCore/QString>
#include <QtNetwork/QNetworkReply>
#include <QtWidgets/QLabel>
#include <filesystem>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "gui/state/game/game_settings.h"
#include "loot-cxx/src/lib.rs.h"

namespace loot {
enum class FileType { Masterlist, MasterlistPrelude };

struct FileRevisionSummary {
  std::string id;
  std::string date;
};

QString qTranslate(const char* text);

QString fromUtf8(std::string_view text);

QString fromUtf8(::rust::Str text);

std::string getGenericErrorMessage();

void scaleCardHeading(QLabel& label);

FileRevisionSummary getFileRevisionSummary(
    const std::filesystem::path& filePath,
    FileType fileType);

bool updateFileWithData(const std::filesystem::path& filePath,
                        const QByteArray& data);

bool updateFile(const std::filesystem::path& source,
                const std::filesystem::path& destination);

bool isValidUrl(std::string_view location);

std::optional<QByteArray> readHttpResponse(QNetworkReply* reply);

void showInvalidRegexTooltip(QWidget& widget, std::string_view details);

void copyToClipboard(std::string_view text);

void openInDefaultApplication(const std::filesystem::path& path);

::rust::Vec<rust::ParentedMessage> readOldMessages(
    const std::filesystem::path& filePath);

void writeOldMessages(const std::filesystem::path& filePath,
                      ::rust::Vec<rust::ParentedMessage>&& messages);
}

Q_DECLARE_METATYPE(loot::MessageContent);

#endif
