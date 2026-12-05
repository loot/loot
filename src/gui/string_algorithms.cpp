/*  LOOT

    A load order optimisation tool for
    Morrowind, Oblivion, Skyrim, Skyrim Special Edition, Skyrim VR,
    Fallout 3, Fallout: New Vegas, Fallout 4 and Fallout 4 VR.

    Copyright (C) 2026 Oliver Hamlet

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

#include "gui/string_algorithms.h"

#include "loot-cxx/src/lib.rs.h"

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}
}

namespace loot::str {
std::string join(const std::vector<std::string>& parts,
                 std::string_view separator) {
  std::vector<::rust::Str> strParts;
  for (const auto& part : parts) {
    strParts.push_back(asStr(part));
  }

  return std::string(loot::rust::join(
      ::rust::Slice<const ::rust::Str>(strParts), asStr(separator)));
}

std::vector<std::string> split(std::string_view input, char splitOn) {
  const auto rustVec =
      loot::rust::split(asStr(input), asStr(std::string_view(&splitOn, 1)));

  std::vector<std::string> parts;
  parts.reserve(rustVec.size());

  for (const auto& str : rustVec) {
    parts.push_back(std::string(str));
  }

  return parts;
}

bool endsWith(std::string_view input, std::string_view suffix) {
  return loot::rust::ends_with(asStr(input), asStr(suffix));
}

bool aciEndsWith(std::string_view input, std::string_view suffix) {
  return loot::rust::ends_with_ignore_ascii_case(asStr(input), asStr(suffix));
}

bool startsWith(std::string_view input, std::string_view prefix) {
  return loot::rust::starts_with(asStr(input), asStr(prefix));
}

bool aciStartsWith(std::string_view input, std::string_view prefix) {
  return loot::rust::starts_with_ignore_ascii_case(asStr(input), asStr(prefix));
}

bool contains(std::string_view haystack, std::string_view needle) {
  return loot::rust::contains(asStr(haystack), asStr(needle));
}

bool aciContains(std::string_view haystack, std::string_view needle) {
  return loot::rust::contains_ignore_ascii_case(asStr(haystack), asStr(needle));
}

std::string replaceAll(std::string_view haystack,
                       std::string_view needle,
                       std::string_view replacement) {
  return std::string(loot::rust::replace_all(
      asStr(haystack), asStr(needle), asStr(replacement)));
}

std::string trimAsciiWhitespace(std::string_view input) {
  return std::string(loot::rust::trim_ascii_whitespace(asStr(input)));
}

std::string toLowercase(std::string_view input) {
  return std::string(loot::rust::to_lowercase(asStr(input)));
}

std::string toUppercase(std::string_view input) {
  return std::string(loot::rust::to_uppercase(asStr(input)));
}
}
