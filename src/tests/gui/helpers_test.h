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
#ifndef LOOT_TESTS_GUI_HELPERS_TEST
#define LOOT_TESTS_GUI_HELPERS_TEST

#include <gtest/gtest.h>

#include "gui/helpers.h"
#include "tests/common_game_test_fixture.h"

namespace loot {
namespace test {
TEST(GetPreferredUILanguages, shouldReturnAtLeastOneLanguage) {
  EXPECT_FALSE(getPreferredUILanguages().empty());
}

// MSVC interprets source files in the default code page, so
// for me u8"\xC3\x9C" != u8"\u00DC", which is a lot of fun.
// To avoid insanity, write non-ASCII characters as \uXXXX escapes.
// \u03a1 is greek rho uppercase 'Ρ'
// \u03c1 is greek rho lowercase 'ρ'
// \u03f1 is greek rho 'ϱ'
// \u0130 is turkish 'İ'
// \u0131 is turkish 'ı'

TEST(CompareFilenames, shouldBeCaseInsensitiveAndLocaleInvariant) {
  // ICU sees all three greek rhos as case-insensitively equal, unlike Windows.
  // A small enough deviation that it should hopefully be insignificant.

  EXPECT_EQ(0, compareFilenames("i", "I"));
  EXPECT_EQ(-1, compareFilenames("i", u8"\u0130"));
  EXPECT_EQ(-1, compareFilenames("i", u8"\u0131"));
  EXPECT_EQ(-1, compareFilenames("I", u8"\u0130"));
  EXPECT_EQ(-1, compareFilenames("I", u8"\u0131"));
  EXPECT_EQ(-1, compareFilenames(u8"\u0130", u8"\u0131"));
  EXPECT_EQ(0, compareFilenames(u8"\u03f1", u8"\u03a1"));
  EXPECT_EQ(0, compareFilenames(u8"\u03f1", u8"\u03c1"));
  EXPECT_EQ(0, compareFilenames(u8"\u03a1", u8"\u03c1"));

  // Set locale to Turkish.
  std::locale::global(std::locale("tr_TR.UTF-8"));

  EXPECT_EQ(0, compareFilenames("i", "I"));
  EXPECT_EQ(-1, compareFilenames("i", u8"\u0130"));
  EXPECT_EQ(-1, compareFilenames("i", u8"\u0131"));
  EXPECT_EQ(-1, compareFilenames("I", u8"\u0130"));
  EXPECT_EQ(-1, compareFilenames("I", u8"\u0131"));
  EXPECT_EQ(-1, compareFilenames(u8"\u0130", u8"\u0131"));
  EXPECT_EQ(0, compareFilenames(u8"\u03f1", u8"\u03a1"));
  EXPECT_EQ(0, compareFilenames(u8"\u03f1", u8"\u03c1"));
  EXPECT_EQ(0, compareFilenames(u8"\u03a1", u8"\u03c1"));

  // Set locale to Greek.
  std::locale::global(std::locale("el_GR.UTF-8"));

  EXPECT_EQ(0, compareFilenames("i", "I"));
  EXPECT_EQ(-1, compareFilenames("i", u8"\u0130"));
  EXPECT_EQ(-1, compareFilenames("i", u8"\u0131"));
  EXPECT_EQ(-1, compareFilenames("I", u8"\u0130"));
  EXPECT_EQ(-1, compareFilenames("I", u8"\u0131"));
  EXPECT_EQ(-1, compareFilenames(u8"\u0130", u8"\u0131"));
  EXPECT_EQ(0, compareFilenames(u8"\u03f1", u8"\u03a1"));
  EXPECT_EQ(0, compareFilenames(u8"\u03f1", u8"\u03c1"));
  EXPECT_EQ(0, compareFilenames(u8"\u03a1", u8"\u03c1"));

  // Reset locale.
  std::locale::global(std::locale(""));
}
}
}

#endif
