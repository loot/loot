/*  LOOT

    A load order optimisation tool for Oblivion, Skyrim, Fallout 3 and
    Fallout: New Vegas.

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
#ifndef LOOT_GUI_STRING_ALGORITHM
#define LOOT_GUI_STRING_ALGORITHM

#include <string>
#include <string_view>
#include <vector>

namespace loot::str {
std::string join(const std::vector<std::string>& parts,
                 std::string_view separator);

std::vector<std::string> split(std::string_view input, char splitOn);

bool endsWith(std::string_view input, std::string_view suffix);

// ASCII case-insensitive only.
bool aciEndsWith(std::string_view input, std::string_view suffix);

bool startsWith(std::string_view input, std::string_view prefix);

// ASCII case-insensitive only.
bool aciStartsWith(std::string_view input, std::string_view prefix);

bool contains(std::string_view haystack, std::string_view needle);

// ASCII case-insensitive only.
bool aciContains(std::string_view haystack, std::string_view needle);

std::string replaceAll(const std::string& haystack,
                       std::string_view needle,
                       std::string_view replacement);

std::string trimAsciiWhitespace(const std::string& input);

std::string toLowercase(const std::string& input);

std::string toUppercase(const std::string& input);
}

#endif
