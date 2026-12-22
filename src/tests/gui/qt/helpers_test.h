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

#ifndef LOOT_TESTS_GUI_QT_HELPERS_TEST
#define LOOT_TESTS_GUI_QT_HELPERS_TEST

#include <gtest/gtest.h>

#include "gui/qt/helpers.h"
#include "rust/cxx.h"
#include "tests/gui/test_helpers.h"

namespace loot {
namespace test {
class QtHelpersFixture : public FilesystemTest {
protected:
  QtHelpersFixture() :
      filePath_(rootPath_ / "Blank.esm"),
      fileMetadataPath_(rootPath_ / "Blank.esm.metadata.toml") {}

  void createTestFile() {
    std::filesystem::copy_file(getSourcePluginsPath(GameId::tes5) / "Blank.esm",
                               filePath_);
  }

  void createTestMetadataFile() {
    std::ofstream out(fileMetadataPath_);
    out << "blob_sha1 = \"686d51d2991e7359e636720c5cb04446257a42af\""
        << std::endl;
    out << "update_timestamp = \"2022-01-22\"";
    out.close();
  }

  std::filesystem::path filePath_;
  std::filesystem::path fileMetadataPath_;
};

class GetFileRevisionSummaryTest : public QtHelpersFixture {};

class UpdateFileWithDataTest : public QtHelpersFixture {};

class UpdateFileTest : public QtHelpersFixture {};

class ReadOldMessagesTest : public QtHelpersFixture {};

class WriteOldMessagesTest : public QtHelpersFixture {};

TEST_F(GetFileRevisionSummaryTest, shouldReturnTheFileRevisionIfItCanBeRead) {
  createTestFile();
  createTestMetadataFile();

  auto summary = getFileRevisionSummary(filePath_, FileType::Masterlist);

  EXPECT_EQ("686d51d", summary.id);
  EXPECT_EQ("2022-01-22", summary.date);
}

TEST_F(GetFileRevisionSummaryTest, shouldIndicateIfTheFileHasBeenEdited) {
  createTestMetadataFile();

  std::ofstream out(filePath_);
  out << "";
  out.close();

  auto summary = getFileRevisionSummary(filePath_, FileType::Masterlist);

  EXPECT_EQ("e69de29 (edited)", summary.id);
  EXPECT_EQ("2022-01-22 (edited)", summary.date);
}

TEST_F(GetFileRevisionSummaryTest,
       shouldDisplayErrorsIfTheMasterlistCannotBeRead) {
  auto summary = getFileRevisionSummary(rootPath_, FileType::Masterlist);

  EXPECT_EQ("N/A: No masterlist present", summary.id);
  EXPECT_EQ("N/A: No masterlist present", summary.date);
}

TEST_F(GetFileRevisionSummaryTest,
       shouldDisplayErrorsIfThePreludeCannotBeRead) {
  auto summary = getFileRevisionSummary(rootPath_, FileType::MasterlistPrelude);

  EXPECT_EQ("N/A: No masterlist prelude present", summary.id);
  EXPECT_EQ("N/A: No masterlist prelude present", summary.date);
}

TEST_F(GetFileRevisionSummaryTest,
       shouldDisplayErrorsIfTheMetadataCannotBeRead) {
  createTestFile();

  auto summary = getFileRevisionSummary(filePath_, FileType::Masterlist);

  EXPECT_EQ("Unknown: No revision metadata found", summary.id);
  EXPECT_EQ("Unknown: No revision metadata found", summary.date);
}

TEST_F(UpdateFileWithDataTest, shouldWriteToFileIfHashesAreDifferent) {
  createTestFile();

  auto data = QByteArray("new data");

  auto result = updateFileWithData(filePath_, data);

  auto revision = getFileRevisionSummary(filePath_, FileType::Masterlist);
  auto expectedDate = QDate::currentDate().toString(Qt::ISODate).toStdString();

  EXPECT_TRUE(result);
  EXPECT_EQ("6b98db5", revision.id);
  EXPECT_EQ(expectedDate, revision.date);
}

TEST_F(UpdateFileTest,
       shouldOverwriteDestinationWithSourceIfHashesAreDifferent) {
  createTestFile();

  auto sourceFilePath = rootPath_ / "source";

  std::ofstream out(sourceFilePath);
  out << "new data";
  out.close();

  auto result = updateFile(sourceFilePath, filePath_);
  auto newHash = getFileRevisionSummary(filePath_, FileType::Masterlist).id;

  EXPECT_TRUE(result);
  EXPECT_EQ("6b98db5", newHash);
}

TEST(isValidUrl, shouldBeFalseForALocalWindowsPath) {
  auto result = isValidUrl("C:\\Users\\user\\file");

  EXPECT_FALSE(result);
}

TEST(isValidUrl, shouldBeFalseForALocalLinuxPath) {
  auto result = isValidUrl("/home/user/file");

  EXPECT_FALSE(result);
}

TEST(isValidUrl, shouldBeTrueForAHttpUrl) {
  auto result = isValidUrl("http://example.com/file");

  EXPECT_TRUE(result);
}

TEST(isValidUrl, shouldBeTrueForAHttpsUrl) {
  auto result = isValidUrl("https://example.com/file");

  EXPECT_TRUE(result);
}

TEST_F(ReadOldMessagesTest, shouldReadOldMessagesFromAJsonFile) {
  const auto jsonPath = rootPath_ / "messages.json";

  std::ofstream out(jsonPath);
  out << "{\"messages\":["
      << "{\"text\":\"general message\"},"
      << "{\"pluginName\":\"plugin name\",\"text\":\"plugin message\"}"
      << "]}";
  out.close();

  std::vector<rust::ParentedMessage> expectedMessages{
      rust::ParentedMessage{"", "general message"},
      rust::ParentedMessage{"plugin name", "plugin message"}};

  // ::rust::Vec doesn't have an == operator.
  std::vector<rust::ParentedMessage> messages;
  for (auto&& message : readOldMessages(jsonPath)) {
    messages.push_back(message);
  }

  EXPECT_EQ(expectedMessages, messages);
}

TEST_F(WriteOldMessagesTest, shouldWriteOldMessagesToAJsonFile) {
  const auto jsonPath = rootPath_ / "messages.json";

  ::rust::Vec<rust::ParentedMessage> messages{
      rust::ParentedMessage{"", "general message"},
      rust::ParentedMessage{"plugin name", "plugin message"}};

  writeOldMessages(jsonPath, std::move(messages));

  std::stringstream expected;
  expected << "{"
           << "\"messages\":["
           << "{"
           << "\"text\":\"general message\""
           << "},"
           << "{"
           << "\"pluginName\":\"plugin name\","
           << "\"text\":\"plugin message\""
           << "}"
           << "]"
           << "}";

  std::ifstream in(jsonPath);
  std::stringstream buffer;
  buffer << in.rdbuf();
  const auto contents = buffer.str();

  EXPECT_EQ(expected.str(), contents);
}

}
}

#endif
