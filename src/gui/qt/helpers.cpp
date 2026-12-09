/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet
    Copyright (C) 2021 sibir-ine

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

#include "gui/qt/helpers.h"

#include <fmt/format.h>
#include <toml++/toml.h>

#include <QtCore/QCryptographicHash>
#include <QtCore/QDate>
#include <QtCore/QFile>
#include <QtCore/QJsonArray>
#include <QtCore/QJsonDocument>
#include <QtCore/QJsonObject>
#include <QtCore/QPoint>
#include <QtCore/QUrl>
#include <QtGui/QClipboard>
#include <QtGui/QDesktopServices>
#include <QtGui/QGuiApplication>
#include <QtGui/QPainter>
#include <QtWidgets/QToolTip>
#include <QtWidgets/QWidget>
#include <fstream>

#ifndef _WIN32
#include <QtCore/QProcess>
#endif

#include "gui/state/logging.h"
#include "gui/translate.h"
#include "loot-cxx/src/lib.rs.h"

namespace loot {
QString qTranslate(const char* text) {
  return QString::fromStdString(translate(text));
}

QString fromUtf8(std::string_view text) {
  return QString::fromUtf8(text.data(), static_cast<qsizetype>(text.size()));
}

void scaleCardHeading(QLabel& label) {
  // Scale the current font size by a multiplier to respect Windows' font
  // scaling, which setting the font size in QSS doesn't do.
  static constexpr double NAME_FONT_SIZE_MULTIPLIER = 1.143;
  QFont headingFont = label.font();
  const auto headingFontSize = headingFont.pointSizeF();
  headingFont.setPointSizeF(headingFontSize * NAME_FONT_SIZE_MULTIPLIER);
  label.setFont(headingFont);
}

std::string calculateGitBlobHash(const QByteArray& data) {
  auto sizeString = std::to_string(data.size());
  auto hasher = QCryptographicHash(QCryptographicHash::Sha1);

  static constexpr QByteArrayView HEADER_PREFIX = QByteArrayView("blob ");

  hasher.addData(HEADER_PREFIX);
  hasher.addData(QByteArrayView(sizeString.c_str(),
                                static_cast<qsizetype>(sizeString.size()) + 1));

  hasher.addData(data);

  return QString(hasher.result().toHex()).toStdString();
}

std::string calculateGitBlobHash(const std::filesystem::path& filePath) {
  QFile file(QString::fromStdString(filePath.u8string()));

  auto result = file.open(QIODevice::ReadOnly);
  if (!result) {
    throw std::runtime_error(filePath.u8string() + " is not a regular file");
  }

  QByteArray fileContent = file.readAll();

  // Files in LOOT's repositories are committed with LF line endings, but if the
  // file being read is from the working directory of a local Git repository
  // that has autocrlf enabled, it will have CRLF line endings, so the
  // hash won't match the value calculated by Git unless the line endings
  // are replaced.
  fileContent.replace(QByteArray("\r\n"), QByteArray("\n"));

  return calculateGitBlobHash(fileContent);
}

FileRevision getFileRevision(const std::filesystem::path& filePath) {
  FileRevision revision;

  auto rev = rust::read_file_revision(filePath.u8string());
  revision.id = std::string(rev.id);
  revision.date = std::string(rev.date);

  return revision;
}

FileRevisionSummary getFileRevisionSummary(
    const std::filesystem::path& filePath,
    FileType fileType) {
  auto logger = getLogger();

  try {
    if (std::filesystem::is_regular_file(filePath)) {
      FileRevisionSummary revision;

      auto rev = rust::read_file_revision(filePath.u8string());
      revision.id = std::string(rev.id);
      revision.date = std::string(rev.date);

      return revision;
    }

    if (logger) {
      if (fileType == FileType::Masterlist) {
        logger->warn("No masterlist present at {}", filePath.u8string());
      } else {
        logger->warn("No masterlist prelude present at {}",
                     filePath.u8string());
      }
    }

    auto text = fileType == FileType::Masterlist
                    ? translate("N/A: No masterlist present")
                    :
                    /* translators: N/A is an abbreviation for Not Applicable.
                       A masterlist is a database that contains information
                       for various mods. */
                    translate("N/A: No masterlist prelude present");

    return FileRevisionSummary{text, text};
  } catch (const std::exception&) {
    if (logger) {
      logger->warn("Failed to read metadata for: {}",
                   filePath.parent_path().u8string());
    }
    auto text = translate("Unknown: No revision metadata found");
    return FileRevisionSummary{text, text};
  }
}

bool updateFileWithData(const std::filesystem::path& filePath,
                        const QByteArray& data) {
  return rust::update_file_with_data(
      filePath.u8string(),
      ::rust::Slice(reinterpret_cast<const uint8_t*>(data.data()),
                    static_cast<size_t>(data.size())));
}

bool updateFile(const std::filesystem::path& source,
                const std::filesystem::path& destination) {
  return rust::update_file(source.u8string(), destination.u8string());
}

bool isValidUrl(std::string_view location) {
  auto url = QUrl(fromUtf8(location), QUrl::StrictMode);
  auto scheme = url.scheme().toStdString();
  return url.isValid() && !url.isLocalFile() &&
         (scheme == "http" || scheme == "https");
}

std::optional<QByteArray> readHttpResponse(QNetworkReply* reply) {
  auto statusCode =
      reply->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt();

  auto data = reply->readAll();
  reply->deleteLater();

  static constexpr int HTTP_STATUS_OK = 200;
  static constexpr int HTTP_STATUS_BAD_REQUEST = 400;

  if (statusCode < HTTP_STATUS_OK || statusCode >= HTTP_STATUS_BAD_REQUEST) {
    auto logger = getLogger();
    if (logger) {
      logger->error(
          "Error while checking for LOOT updates: unexpected HTTP response "
          "status code: {}. Response body is: {}",
          statusCode,
          QString::fromUtf8(data).toStdString());
    }

    return std::nullopt;
  }

  return data;
}

void showInvalidRegexTooltip(QWidget& widget, std::string_view details) {
  auto message =
      fmt::format(translate("Invalid regular expression: {0}"), details);

  QToolTip::showText(widget.mapToGlobal(QPoint(0, 0)),
                     QString::fromStdString(message),
                     &widget);
}

void copyToClipboard(std::string_view text) {
  const auto clipboard = QGuiApplication::clipboard();
  if (!clipboard) {
    const auto logger = getLogger();
    if (logger) {
      logger->error("Could not get QClipboard object");
    }

    return;
  }

  clipboard->setText(fromUtf8(text));
}

void openInDefaultApplication(const std::filesystem::path& path) {
#ifdef _WIN32
  const auto urlString = "file:///" + path.u8string();

  const auto logger = getLogger();
  if (logger) {
    logger->trace("Attempting to request that the OS open the URL {}",
                  urlString);
  }

  const auto success =
      QDesktopServices::openUrl(QUrl(QString::fromStdString(urlString)));

  if (!success) {
    if (logger) {
      logger->error("Failed to request that the OS to open the URL {}",
                    urlString);
    }
  }
#else
  const auto logger = getLogger();
  if (logger) {
    logger->trace("Attempting to request that the OS open the path {}",
                  path.u8string());
  }

  const auto argument = QString::fromStdString(path.u8string());

  QProcess process;
  process.start("/usr/bin/xdg-open", {argument});

  if (!process.waitForFinished()) {
    if (logger) {
      logger->error("Failed to run /usr/bin/xdg-open with the argument {}",
                    path.u8string());
    }
  }
#endif
}

std::vector<HiddenMessage> readOldMessages(
    const std::filesystem::path& filePath) {
  if (!std::filesystem::exists(filePath)) {
    return {};
  }

  QFile file(QString::fromStdString(filePath.u8string()));

  auto result = file.open(QIODevice::ReadOnly);
  if (!result) {
    throw std::runtime_error(filePath.u8string() + " is not a regular file");
  }

  QByteArray fileContent = file.readAll();

  const auto json = QJsonDocument::fromJson(fileContent).object();

  std::vector<HiddenMessage> messages;
  for (const auto& jsonMessage : json["messages"].toArray()) {
    const auto object = jsonMessage.toObject();
    HiddenMessage message;
    if (object.contains("pluginName")) {
      message.pluginName = object["pluginName"].toString().toStdString();
    }
    message.text = object["text"].toString().toStdString();
    messages.push_back(message);
  }

  return messages;
}

void writeOldMessages(const std::filesystem::path& filePath,
                      const std::vector<HiddenMessage>& oldMessages) {
  if (filePath.has_parent_path()) {
    std::filesystem::create_directories(filePath.parent_path());
  }

  QFile file(QString::fromStdString(filePath.u8string()));

  auto result = file.open(QIODevice::WriteOnly);
  if (!result) {
    throw std::runtime_error(filePath.u8string() +
                             " could not be opened for writing");
  }

  QJsonArray messages;
  for (const auto& oldMessage : oldMessages) {
    QJsonObject jsonMessage;
    if (oldMessage.pluginName.has_value()) {
      jsonMessage["pluginName"] =
          QString::fromStdString(oldMessage.pluginName.value());
    }
    jsonMessage["text"] = QString::fromStdString(oldMessage.text);

    messages.push_back(jsonMessage);
  }

  QJsonObject root;
  root["messages"] = messages;

  file.write(QJsonDocument(root).toJson());
}
}
