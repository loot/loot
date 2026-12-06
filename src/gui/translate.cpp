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

#include "gui/translate.h"

#include "loot-cxx/src/lib.rs.h"

namespace {
::rust::Str as_str(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}
}

namespace loot {
std::string translate(std::string_view text) {
  return std::string(loot::rust::translate(as_str(text)));
}

std::string translate(std::string_view singularText,
                      std::string_view pluralText,
                      unsigned int count) {
  return std::string(loot::rust::translate_with_plural(
      as_str(singularText), as_str(pluralText), count));
}

std::string translate(std::string_view singularText,
                      std::string_view pluralText,
                      size_t count) {
  return std::string(loot::rust::translate_with_plural(
      as_str(singularText), as_str(pluralText), static_cast<uint32_t>(count)));
}
}
