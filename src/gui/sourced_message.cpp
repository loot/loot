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

#include "gui/sourced_message.h"

#include <fmt/format.h>

#include "gui/state/game/helpers.h"
#include "gui/translate.h"
#include "loot-cxx/src/lib.rs.h"
#include "rust/cxx.h"
#include "loot/metadata/tag.h"

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}

loot::SourcedMessage toSourcedMessage(
    const loot::rust::SourcedMessage& message) {
  loot::SourcedMessage output;
  output.source = message.source;
  // This static cast is a bad idea, as it relies on the two MessageType enums
  // having the same values in the same order.
  // It's only temporary while there are two libloots.
  output.type = static_cast<loot::MessageType>(message.message_type);
  output.text = std::string(message.text);
  return output;
}

loot::rust::SourcedMessage toSourcedMessage(
    const loot::SourcedMessage& message) {
  loot::rust::SourcedMessage output;
  output.source = message.source;
  // This static cast is a bad idea, as it relies on the two MessageType enums
  // having the same values in the same order.
  // It's only temporary while there are two libloots.
  output.message_type = static_cast<loot::rust::MessageType>(message.type);
  output.text = std::string(message.text);
  return output;
}

loot::rust::MessageType convert(loot::MessageType messageType) {
  switch (messageType) {
    case loot::MessageType::say:
      return loot::rust::MessageType::Say;
    case loot::MessageType::warn:
      return loot::rust::MessageType::Warn;
    case loot::MessageType::error:
      return loot::rust::MessageType::Error;
    default:
      throw std::logic_error("Unsupported MessageType value");
  }
}

::rust::Box<loot::rust::MessageContent> convert(
    const loot::MessageContent& content) {
  return loot::rust::new_message_content(content.GetText(),
                                         content.GetLanguage());
}

const ::rust::Vec<::rust::Box<loot::rust::MessageContent>> convert(
    const std::vector<loot::MessageContent>& vec) {
  ::rust::Vec<::rust::Box<loot::rust::MessageContent>> output;
  for (const auto& element : vec) {
    output.push_back(convert(element));
  }

  return output;
}

::rust::Box<loot::rust::Message> convert(const loot::Message& message) {
  try {
    return loot::rust::multilingual_message(
        convert(message.GetType()),
        convert(message.GetContent()),
        message.GetCondition());
  } catch (const ::rust::Error& e) {
    throw std::runtime_error(e.what());
  }
}

const ::rust::Vec<::rust::Box<loot::rust::Message>> convert(
    const std::vector<loot::Message>& vec) {
  ::rust::Vec<::rust::Box<loot::rust::Message>> output;
  for (const auto& element : vec) {
    output.push_back(convert(element));
  }

  return output;
}

::rust::Box<loot::rust::Tag> convert(const loot::Tag& tag) {
  try {
    const auto suggestion = tag.IsAddition()
                                ? loot::rust::TagSuggestion::Addition
                                : loot::rust::TagSuggestion::Removal;
    return loot::rust::new_tag(tag.GetName(), suggestion, tag.GetCondition());
  } catch (const ::rust::Error& e) {
    throw std::runtime_error(e.what());
  }
}

::rust::Box<loot::rust::PluginCleaningData> convert(
    const loot::PluginCleaningData& data) {
  try {
    return loot::rust::new_plugin_cleaning_data(
        data.GetCRC(),
        data.GetCleaningUtility(),
        convert(data.GetDetail()),
        data.GetITMCount(),
        data.GetDeletedReferenceCount(),
        data.GetDeletedNavmeshCount(),
        data.GetCondition());
  } catch (const ::rust::Error& e) {
    throw std::runtime_error(e.what());
  }
}
}

namespace loot {
bool operator==(const SourcedMessage& lhs, const SourcedMessage& rhs) {
  return lhs.type == rhs.type && lhs.source == rhs.source &&
         lhs.text == rhs.text;
}

bool operator!=(const SourcedMessage& lhs, const SourcedMessage& rhs) {
  return !(lhs == rhs);
}

SourcedMessage createPlainTextSourcedMessage(const MessageType type,
                                             const MessageSource source,
                                             std::string_view text) {
  return SourcedMessage{type, source, escapeMarkdownASCIIPunctuation(text)};
}

std::string messagesAsMarkdown(const std::vector<SourcedMessage>& messages) {
  if (messages.empty()) {
    return "";
  }

  std::string content = "## Messages\n\n";

  for (const auto& message : messages) {
    content += "- ";

    if (message.type == MessageType::warn) {
      content += "Warning: ";
    } else if (message.type == MessageType::error) {
      content += "Error: ";
    } else {
      content += "Note: ";
    }

    content += message.text + "\n";
  }

  return content;
}

SourcedMessage toSourcedMessage(const PluginCleaningData& cleaningData,
                                const std::string_view language) {
  return ::toSourcedMessage(rust::create_dirty_edits_warning(
      *convert(cleaningData), asStr(language)));
}

std::vector<SourcedMessage> toSourcedMessages(
    const std::vector<Message>& messages,
    const MessageSource source,
    std::string_view language) {
  std::vector<SourcedMessage> pluginMessages;

  auto result = rust::to_sourced_messages(
      convert(messages), source, asStr(language));

  for (const auto& message : result) {
    pluginMessages.push_back(::toSourcedMessage(message));
  }

  return pluginMessages;
}
}
