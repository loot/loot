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
#ifndef LOOT_GUI_STATE_LOGGING
#define LOOT_GUI_STATE_LOGGING

#ifdef _MSC_VER
// Qt typedef's a uint type in the global namespace that spdlog shadows, just
// disable the warning.
#pragma warning(disable : 4459)
#include <spdlog/logger.h>
#pragma warning(default : 4459)
#else
#include <spdlog/logger.h>
#endif

#include <filesystem>
#include <memory>

namespace loot {
std::shared_ptr<spdlog::logger> getLogger();

void setUpLogging(const std::filesystem::path& logFilePath);

void enableDebugLogging(bool enable);
}

#endif
