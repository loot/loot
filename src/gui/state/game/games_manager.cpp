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

#include "gui/state/game/games_manager.h"

#include "gui/state/game/detection.h"
#include "gui/state/logging.h"

namespace {
bool gameNeedsRecreating(const loot::GameSettings& currentSettings,
                         const loot::GameSettings& newSettings) {
  return currentSettings.getGamePath() != newSettings.getGamePath() ||
         currentSettings.getGameLocalPath() != newSettings.getGameLocalPath() ||
         currentSettings.getMasterFilename() != newSettings.getMasterFilename();
}
}

namespace loot {
void GamesManager::updateCurrentGameSettings(
    const std::vector<GameSettings>& gamesSettings) {
  std::lock_guard<std::recursive_mutex> guard(mutex_);

  auto logger = getLogger();
  if (logger) {
    logger->debug("Detecting installed games.");
  }

  std::optional<std::string> currentGameFolder;
  if (currentGame_.has_value()) {
    currentGameFolder = currentGame_.value().getSettings().getFolderName();
  }

  bool currentGameSeen = false;
  for (const auto& gameSettings : gamesSettings) {
    if (isInstalled(gameSettings)) {
      if (gameSettings.getFolderName() == currentGameFolder) {
        currentGameSeen = true;

        if (gameNeedsRecreating(getCurrentGame().getSettings(), gameSettings)) {
          setCurrentGame(GameSettings(gameSettings));
        } else {
          if (logger) {
            logger->trace("Updating settings for game with folder name: {}",
                          gameSettings.getFolderName());
          }

          auto& currentGame = getCurrentGame();

          currentGame.setName(gameSettings.getName());
          currentGame.setMinimumHeaderVersion(
              gameSettings.getMinimumHeaderVersion());
          currentGame.setMasterlistSource(gameSettings.getMasterlistSource());
        }
      }
    } else if (logger) {
      logger->info(
          "Could not find paths for game with LOOT folder name \"{}\".",
          gameSettings.getFolderName());
    }
  }

  if (currentGame_.has_value() && !currentGameSeen) {
    const auto folderName = currentGame_.value().getSettings().getFolderName();

    if (logger) {
      logger->debug("The current game \"{}\" is not installed", folderName);
    }

    currentGame_ = std::nullopt;

    throw GameDetectionError("The current game \"" + folderName +
                             "\" is not installed");
  }
}

bool GamesManager::hasCurrentGame() const {
  std::lock_guard<std::recursive_mutex> guard(mutex_);

  return currentGame_.has_value();
}

gui::Game& GamesManager::getCurrentGame() {
  std::lock_guard<std::recursive_mutex> guard(mutex_);

  if (!currentGame_.has_value()) {
    throw std::runtime_error("No current game to get.");
  }

  return currentGame_.value();
}

const gui::Game& GamesManager::getCurrentGame() const {
  std::lock_guard<std::recursive_mutex> guard(mutex_);

  if (!currentGame_.has_value()) {
    throw std::runtime_error("No current game to get.");
  }

  return currentGame_.value();
}

void GamesManager::setCurrentGame(GameSettings&& gameSettings) {
  std::lock_guard<std::recursive_mutex> guard(mutex_);

  auto logger = getLogger();
  if (logger) {
    logger->debug("Setting the current game to that with folder: {}",
                  gameSettings.getFolderName());
  }

  if (!isInstalled(gameSettings)) {
    logger->error(
        "Cannot set the current game: the game with folder \"{}\" is not "
        "installed.",
        gameSettings.getFolderName());
    throw GameDetectionError(
        fmt::format("The game with folder \"{}\" cannot be found.",
                    gameSettings.getFolderName()));
  }

  currentGame_ = createGameObject(std::move(gameSettings));

  if (logger) {
    logger->debug("The current game is now: {}",
                  currentGame_->getSettings().getFolderName());
  }
}
}
