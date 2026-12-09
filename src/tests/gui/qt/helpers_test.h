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

class CalculateGitBlobHashTest : public QtHelpersFixture {};

class GetFileRevisionTest : public QtHelpersFixture {};

class GetFileRevisionSummaryTest : public QtHelpersFixture {};

class UpdateFileWithDataTest : public QtHelpersFixture {};

class UpdateFileTest : public QtHelpersFixture {};

class ReadOldMessagesTest : public QtHelpersFixture {};

class WriteOldMessagesTest : public QtHelpersFixture {};

TEST(calculateGitBlobHash, shouldCalculateTheSameHashAsGitDoesForABlob) {
  auto data = QByteArray("some text to hash");
  auto hash = calculateGitBlobHash(data);

  EXPECT_EQ("f0cdcd7eb1d4118095dc0fd8bf4dd448a73354c0", hash);
}

TEST_F(CalculateGitBlobHashTest, shouldCalculateTheSameHashForAFileAsGitDoes) {
  auto file = getSourcePluginsPath(GameId::tes5) / "Blank.esm";
  auto hash = calculateGitBlobHash(file);

  EXPECT_EQ("686d51d2991e7359e636720c5cb04446257a42af", hash);
}

TEST_F(CalculateGitBlobHashTest, shouldReplaceCRLFWithLFBeforeCalculatingHash) {
  auto file = rootPath_ / "text.txt";

  // On Windows the \n is written out as \r\n.
  std::ofstream out(file);
  out << "First line\n";
  out << "Second line\n";
  out.close();

  auto hash = calculateGitBlobHash(file);

  EXPECT_EQ("7d91453217afc429984c4706e8df22aaac47c9ce", hash);
}

TEST_F(GetFileRevisionTest, shouldThrowIfGivenPathIsNotARegularFile) {
  createTestFile();

  EXPECT_THROW(getFileRevision(rootPath_), ::rust::Error);
}

TEST_F(GetFileRevisionTest,
       shouldThrowIfGivenPathHasNoCorrespondingMetadataFile) {
  createTestFile();

  EXPECT_THROW(getFileRevision(filePath_), ::rust::Error);
}

TEST_F(GetFileRevisionTest, shouldThrowIfMetadataIsMissingHashProperty) {
  createTestFile();

  std::ofstream out(fileMetadataPath_);
  out << "update_timestamp = \"2022-01-22\"";
  out.close();

  EXPECT_THROW(getFileRevision(filePath_), ::rust::Error);
}

TEST_F(GetFileRevisionTest, shouldThrowIfMetadataIsMissingTimestampProperty) {
  createTestFile();

  std::ofstream out(fileMetadataPath_);
  out << "blob_sha1 = \"686d51d2991e7359e636720c5cb04446257a42af\"";
  out.close();

  EXPECT_THROW(getFileRevision(filePath_), ::rust::Error);
}

TEST_F(GetFileRevisionTest,
       shouldReturnUnsuffixedIfFileHashEqualsRecordedHash) {
  createTestFile();
  createTestMetadataFile();

  auto revision = getFileRevision(filePath_);

  EXPECT_EQ("686d51d", revision.id);
  EXPECT_EQ("2022-01-22", revision.date);
  EXPECT_FALSE(revision.is_modified);
}

TEST_F(GetFileRevisionTest,
       shouldReturnWithEditedSuffixesIfFileHashDoesNotEqualRecordedHash) {
  createTestMetadataFile();

  std::ofstream out(filePath_);
  out << "";
  out.close();

  auto revision = getFileRevision(filePath_);

  EXPECT_EQ("e69de29 (edited)", revision.id);
  EXPECT_EQ("2022-01-22 (edited)", revision.date);
  EXPECT_FALSE(revision.is_modified);
}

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

  auto originalHash = calculateGitBlobHash(filePath_);

  auto data = QByteArray("new data");
  auto dataHash = calculateGitBlobHash(data);

  auto result = updateFileWithData(filePath_, data);
  auto newHash = calculateGitBlobHash(filePath_);

  EXPECT_TRUE(result);
  EXPECT_NE(originalHash, newHash);
  EXPECT_EQ(dataHash, newHash);
}

TEST_F(UpdateFileWithDataTest, shouldWriteMetadataFileIfHashesAreDifferent) {
  createTestFile();

  auto data = QByteArray("new data");
  auto dataHash = calculateGitBlobHash(data).substr(0, 7);

  auto result = updateFileWithData(filePath_, data);

  EXPECT_TRUE(result);
  EXPECT_TRUE(std::filesystem::exists(fileMetadataPath_));

  auto revision = getFileRevision(filePath_);
  auto expectedDate = QDate::currentDate().toString(Qt::ISODate).toStdString();

  EXPECT_EQ(dataHash, revision.id);
  EXPECT_EQ(expectedDate, revision.date);
}

TEST_F(UpdateFileWithDataTest, shouldWriteMetadataFileEvenIfHashIsUnchanged) {
  auto data = QByteArray("new data");
  auto dataHash = calculateGitBlobHash(data).substr(0, 7);

  std::ofstream out(filePath_);
  out << data.data();
  out.close();

  auto result = updateFileWithData(filePath_, data);

  EXPECT_FALSE(result);
  EXPECT_TRUE(std::filesystem::exists(fileMetadataPath_));

  auto revision = getFileRevision(filePath_);
  auto expectedDate = QDate::currentDate().toString(Qt::ISODate).toStdString();

  EXPECT_EQ(dataHash, revision.id);
  EXPECT_EQ(expectedDate, revision.date);
}

TEST_F(UpdateFileTest,
       shouldOverwriteDestinationWithSourceIfHashesAreDifferent) {
  createTestFile();

  auto originalHash = calculateGitBlobHash(filePath_);

  auto sourceFilePath = rootPath_ / "source";

  std::ofstream out(sourceFilePath);
  out << "new data";
  out.close();

  auto dataHash = calculateGitBlobHash(sourceFilePath);

  auto result = updateFile(sourceFilePath, filePath_);
  auto newHash = calculateGitBlobHash(filePath_);

  EXPECT_TRUE(result);
  EXPECT_NE(originalHash, newHash);
  EXPECT_EQ(dataHash, newHash);
}

TEST_F(UpdateFileTest, shouldWriteMetadataFileIfHashesAreDifferent) {
  createTestFile();

  auto sourceFilePath = rootPath_ / "source";

  std::ofstream out(sourceFilePath);
  out << "new data";
  out.close();

  auto dataHash = calculateGitBlobHash(sourceFilePath).substr(0, 7);

  auto result = updateFile(sourceFilePath, filePath_);

  EXPECT_TRUE(result);
  EXPECT_TRUE(std::filesystem::exists(fileMetadataPath_));

  auto revision = getFileRevision(filePath_);
  auto expectedDate = QDate::currentDate().toString(Qt::ISODate).toStdString();

  EXPECT_EQ(dataHash, revision.id);
  EXPECT_EQ(expectedDate, revision.date);
}

TEST_F(UpdateFileTest, shouldWriteMetadataFileEvenIfHashIsUnchanged) {
  createTestFile();

  auto sourceFilePath = rootPath_ / "source";

  std::ofstream out(sourceFilePath);
  out << "new data";
  out.close();

  auto dataHash = calculateGitBlobHash(sourceFilePath).substr(0, 7);

  std::filesystem::copy_file(sourceFilePath,
                             filePath_,
                             std::filesystem::copy_options::overwrite_existing);

  auto result = updateFile(sourceFilePath, filePath_);

  EXPECT_FALSE(result);
  EXPECT_TRUE(std::filesystem::exists(fileMetadataPath_));

  auto revision = getFileRevision(filePath_);
  auto expectedDate = QDate::currentDate().toString(Qt::ISODate).toStdString();

  EXPECT_EQ(dataHash, revision.id);
  EXPECT_EQ(expectedDate, revision.date);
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

  std::vector<HiddenMessage> expectedMessages{
      HiddenMessage{std::nullopt, "general message"},
      HiddenMessage{"plugin name", "plugin message"}};

  EXPECT_EQ(expectedMessages, readOldMessages(jsonPath));
}

TEST_F(WriteOldMessagesTest, shouldWriteOldMessagesToAJsonFile) {
  const auto jsonPath = rootPath_ / "messages.json";

  std::vector<HiddenMessage> messages{
      HiddenMessage{std::nullopt, "general message"},
      HiddenMessage{"plugin name", "plugin message"}};

  writeOldMessages(jsonPath, messages);

  std::stringstream expected;
  expected << "{\n"
           << "    \"messages\": [\n"
           << "        {\n"
           << "            \"text\": \"general message\"\n"
           << "        },\n"
           << "        {\n"
           << "            \"pluginName\": \"plugin name\",\n"
           << "            \"text\": \"plugin message\"\n"
           << "        }\n"
           << "    ]\n"
           << "}\n";

  std::ifstream in(jsonPath);
  std::stringstream buffer;
  buffer << in.rdbuf();
  const auto contents = buffer.str();

  EXPECT_EQ(expected.str(), contents);
}

}
}

#endif
