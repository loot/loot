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

namespace {
using loot::getLogger;

static constexpr const char* METADATA_ID_KEY = "blob_sha1";
static constexpr const char* METADATA_DATE_KEY = "update_timestamp";
static constexpr int SHORT_HASH_LENGTH = 7;

std::filesystem::path getFileMetadataPath(std::filesystem::path filePath) {
  static constexpr const char* METADATA_PATH_SUFFIX = ".metadata.toml";

  filePath += METADATA_PATH_SUFFIX;
  return filePath;
}

void writeFileRevision(const std::filesystem::path& filePath,
                       std::string_view id,
                       std::string_view date) {
  auto metadataPath = getFileMetadataPath(filePath);

  auto logger = getLogger();
  if (logger) {
    logger->info("Writing file revision info for {} with ID {} and date {}",
                 metadataPath.u8string(),
                 id,
                 date);
  }

  const auto table =
      toml::table{{METADATA_ID_KEY, id}, {METADATA_DATE_KEY, date}};

  std::ofstream out(metadataPath);
  if (!out.is_open()) {
    throw std::runtime_error(metadataPath.u8string() +
                             " could not be opened for writing");
  }

  out << table;
}

bool isFileUpToDate(const std::filesystem::path& filePath,
                    std::string_view expectedHash) {
  if (!std::filesystem::exists(filePath)) {
    return false;
  }

  auto logger = getLogger();

  try {
    auto existingFileHash = loot::calculateGitBlobHash(filePath);

    if (logger) {
      logger->debug("Calculated blob hash for file at {}: {}",
                    filePath.u8string(),
                    existingFileHash);
    }

    return expectedHash == existingFileHash;
  } catch (const std::exception& e) {
    if (logger) {
      logger->error(
          "Caught exception when getting file revision, assuming file is not "
          "up to date: {}",
          e.what());
    }

    return false;
  }
}
}

namespace loot {
FileRevisionSummary FileRevision::toSummary() const {
  FileRevisionSummary summary;
  summary.id = id.substr(0, SHORT_HASH_LENGTH);
  summary.date = date;

  if (is_modified) {
    auto suffix =
        " " +
        /* translators: this text is displayed if LOOT has detected that the
           masterlist has been modified since it was downloaded. */
        translate("(edited)");
    summary.date += suffix;
    summary.id += suffix;
  }

  return summary;
}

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

  revision.id = calculateGitBlobHash(filePath);

  auto metadataPath = getFileMetadataPath(filePath);

  // Don't use toml::parse_file() as it just uses a std stream,
  // which don't support UTF-8 paths on Windows.
  std::ifstream in(metadataPath);
  if (!in.is_open()) {
    throw std::runtime_error(metadataPath.u8string() +
                             " could not be opened for parsing");
  }

  const auto metadata = toml::parse(in, metadataPath.u8string());

  auto hash = metadata[METADATA_ID_KEY].value<std::string>();
  auto timestamp = metadata[METADATA_DATE_KEY].value<std::string>();

  if (!hash.has_value()) {
    throw std::runtime_error("blob_sha1 field is missing");
  }

  if (!timestamp.has_value()) {
    throw std::runtime_error("update_timestamp field is missing");
  }

  revision.is_modified = revision.id != hash.value();
  revision.date = timestamp.value();

  return revision;
}

FileRevisionSummary getFileRevisionSummary(
    const std::filesystem::path& filePath,
    FileType fileType) {
  auto logger = getLogger();

  try {
    if (std::filesystem::is_regular_file(filePath)) {
      return getFileRevision(filePath).toSummary();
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
  auto logger = getLogger();

  auto newHash = calculateGitBlobHash(data);
  auto hasChanged = !isFileUpToDate(filePath, newHash);

  if (hasChanged) {
    if (filePath.has_parent_path()) {
      std::filesystem::create_directories(filePath.parent_path());
    }

    QFile masterlist(QString::fromStdString(filePath.u8string()));
    if (!masterlist.open(QIODevice::WriteOnly)) {
      if (logger) {
        logger->error("Failed to open masterlist at {} due to error {}: {}",
                      filePath.u8string(),
                      static_cast<int>(masterlist.error()),
                      masterlist.errorString().toStdString());
      }
      return false;
    }
    masterlist.write(data);
    masterlist.close();
  }

  if (logger) {
    auto logMessage = hasChanged ? "Updated file at {}, new blob hash is {}"
                                 : "{} is already up to date with blob hash {}";
    logger->debug(logMessage, filePath.u8string(), newHash);
  }

  // Update the metadata file even if the file is up to date, as the
  // update timestamp may have changed.
  auto updateTimestamp =
      QDate::currentDate().toString(Qt::ISODate).toStdString();
  writeFileRevision(filePath, newHash, updateTimestamp);

  return hasChanged;
}

bool updateFile(const std::filesystem::path& source,
                const std::filesystem::path& destination) {
  const auto logger = getLogger();
  if (logger) {
    logger->info("Updating file at \"{}\" using file at \"{}\"",
                 destination.u8string(),
                 source.u8string());
  }

  if (source.empty()) {
    throw std::invalid_argument("source path is empty");
  }

  const auto newHash = calculateGitBlobHash(source);
  const auto hasChanged = !isFileUpToDate(destination, newHash);

  if (hasChanged) {
    if (destination.has_parent_path()) {
      std::filesystem::create_directories(destination.parent_path());
    }

    std::filesystem::copy_file(
        source, destination, std::filesystem::copy_options::overwrite_existing);
  }

  if (logger) {
    const auto logMessage = hasChanged
                                ? "Updated file at {}, new blob hash is {}"
                                : "{} is already up to date with blob hash {}";
    logger->debug(logMessage, destination.u8string(), newHash);
  }

  // Update the metadata file even if the file is up to date, as the
  // update timestamp may have changed.
  const auto updateTimestamp =
      QDate::currentDate().toString(Qt::ISODate).toStdString();
  writeFileRevision(destination, newHash, updateTimestamp);

  return hasChanged;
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
