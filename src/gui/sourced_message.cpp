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
#include "libloot/convert.h"
#include "loot-cxx/src/lib.rs.h"
#include "loot/metadata/tag.h"
#include "rust/cxx.h"

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}

loot::SourcedMessage toSourcedMessage(
    const loot::rust::SourcedMessage& message) {
  loot::SourcedMessage output;
  output.source = message.source;
  output.type = loot::convert(message.message_type);
  output.text = std::string(message.text);
  return output;
}

std::string escapeMarkdownASCIIPunctuation(std::string_view text) {
  return std::string(
      loot::rust::escape_markdown_ascii_punctuation(asStr(text)));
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

std::vector<SourcedMessage> toSourcedMessages(
    const std::vector<Message>& messages,
    const MessageSource source,
    std::string_view language) {
  std::vector<SourcedMessage> pluginMessages;

  auto result = rust::to_sourced_messages(
      loot::convert<rust::Message, Message>(messages), source, asStr(language));

  for (const auto& message : result) {
    pluginMessages.push_back(::toSourcedMessage(message));
  }

  return pluginMessages;
}

std::vector<loot::SourcedMessage> toSourcedMessages(
    const ::rust::Vec<loot::rust::SourcedMessage>& in) {
  std::vector<loot::SourcedMessage> messages;
  for (auto& message : in) {
    messages.push_back(::toSourcedMessage(message));
  }

  return messages;
}
}
