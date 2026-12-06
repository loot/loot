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

namespace loot {
std::string translate(const char* text) {
  return std::string(rust::translate(::rust::Str(text)));
}

std::string translate(const char* singularText,
                      const char* pluralText,
                      unsigned int count) {
  return std::string(rust::translate_with_plural(
      ::rust::Str(singularText), ::rust::Str(pluralText), count));
}

std::string translate(const char* singularText,
                      const char* pluralText,
                      size_t count) {
  return std::string(rust::translate_with_plural(::rust::Str(singularText),
                                                 ::rust::Str(pluralText),
                                                 static_cast<uint32_t>(count)));
}
}
