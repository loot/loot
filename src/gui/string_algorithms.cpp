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

#include <boost/algorithm/string/classification.hpp>
#include <boost/algorithm/string/join.hpp>
#include <boost/algorithm/string/predicate.hpp>
#include <boost/algorithm/string/replace.hpp>
#include <boost/algorithm/string/split.hpp>
#include <boost/algorithm/string/trim.hpp>
#include <boost/locale/conversion.hpp>

namespace loot::str {
std::string join(const std::vector<std::string>& parts,
                 std::string_view separator) {
  return boost::join(parts, separator);
}

std::vector<std::string> split(std::string_view input, char splitOn) {
  std::vector<std::string> parts;
  return boost::split(
      parts, input, boost::is_any_of(std::string_view(&splitOn, 1)));
}

bool endsWith(std::string_view input, std::string_view suffix) {
  return boost::ends_with(input, suffix);
}

bool aciEndsWith(std::string_view input, std::string_view suffix) {
  return boost::iends_with(input, suffix);
}

bool startsWith(std::string_view input, std::string_view prefix) {
  return boost::starts_with(input, prefix);
}

bool aciStartsWith(std::string_view input, std::string_view prefix) {
  return boost::istarts_with(input, prefix);
}

bool contains(std::string_view haystack, std::string_view needle) {
  return boost::contains(haystack, needle);
}

bool aciContains(std::string_view haystack, std::string_view needle) {
  return boost::icontains(haystack, needle);
}

std::string replaceAll(const std::string& haystack,
                       std::string_view needle,
                       std::string_view replacement) {
  return boost::replace_all_copy(haystack, needle, replacement);
}

std::string trimAsciiWhitespace(const std::string& input) {
  return boost::trim_copy(input);
}

std::string toLowercase(const std::string& input) {
  return boost::locale::to_lower(input);
}

std::string toUppercase(const std::string& input) {
  return boost::locale::to_upper(input);
}
}
