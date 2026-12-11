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

#include "gui/state/game/detection/generic.h"

#include "gui/state/game/detection/common.h"
#include "gui/state/game/detection/game_install.h"
#include "gui/state/game/detection/gog.h"
#include "gui/state/game/detection/registry.h"
#include "gui/state/logging.h"

#ifndef _WIN32
#include "gui/helpers.h"
#endif

namespace {
using loot::GameId;
using loot::GameInstall;
using loot::InstallSource;
using loot::RegistryRootKey;
using loot::RegistryValue;

std::vector<RegistryValue> getRegistryValues(const GameId gameId) {
  switch (gameId) {
    case GameId::tes3:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\Morrowind",
                            "Installed Path"}};
    case GameId::tes4:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\Oblivion",
                            "Installed Path"}};
    case GameId::nehrim:
      return {RegistryValue{
          RegistryRootKey::LOCAL_MACHINE,
          "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nehrim"
          " - At Fate's Edge_is1",
          "InstallLocation"}};
    case GameId::tes5:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\Skyrim",
                            "Installed Path"}};
    case GameId::enderal:
      return {RegistryValue{RegistryRootKey::CURRENT_USER,
                            "SOFTWARE\\SureAI\\Enderal",
                            "Install_Path"}};
    case GameId::tes5se:
      return {
          RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                        "Software\\Bethesda Softworks\\Skyrim Special Edition",
                        "Installed "
                        "Path"}};
    case GameId::enderalse:
      return {RegistryValue{RegistryRootKey::CURRENT_USER,
                            "SOFTWARE\\SureAI\\EnderalSE",
                            "Install_Path"}};
    case GameId::tes5vr:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\Skyrim VR",
                            "Installed Path"}};
    case GameId::fo3:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\Fallout3",
                            "Installed Path"}};
    case GameId::fonv:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\FalloutNV",
                            "Installed Path"}};
    case GameId::fo4:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\Fallout4",
                            "Installed Path"}};
    case GameId::fo4vr:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\Bethesda Softworks\\Fallout 4 VR",
                            "Installed Path"}};
    case GameId::starfield:
    case GameId::oblivionRemastered:
      return {};
    case GameId::openmw:
      return {RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\OpenMW.org\\OpenMW 0.48.0",
                            ""},
              RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\OpenMW.org\\OpenMW 0.49.0",
                            ""},
              RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\OpenMW.org\\OpenMW 0.50.0",
                            ""},
              RegistryValue{RegistryRootKey::LOCAL_MACHINE,
                            "Software\\OpenMW.org\\OpenMW 0.51.0",
                            ""}};
    default:
      throw std::logic_error("Unrecognised game ID");
  }
}

bool isSteamInstall(const GameId gameId,
                    const std::filesystem::path& installPath) {
  switch (gameId) {
    case GameId::tes3:
      return std::filesystem::exists(installPath / "steam_autocloud.vdf");
    case GameId::nehrim:
      return std::filesystem::exists(installPath / "steam_api.dll");
    case GameId::tes5:
    case GameId::tes5vr:
    case GameId::fo4vr:
      // Only released on Steam.
      return true;
    case GameId::tes4:
    case GameId::tes5se:
    case GameId::enderal:
    case GameId::enderalse:
    case GameId::fo3:
    case GameId::fonv:
    case GameId::fo4:
      // Most games have an installscript.vdf file in their Steam install.
      return std::filesystem::exists(installPath / "installscript.vdf");
    case GameId::starfield:
      return std::filesystem::exists(installPath / "steam_api64.dll");
    case GameId::openmw:
      return false;
    case GameId::oblivionRemastered:
      return std::filesystem::exists(installPath / "Engine" / "Binaries" /
                                     "ThirdParty" / "Steamworks" / "Steamv153" /
                                     "Win64" / "steam_api64.dll");
    default:
      throw std::logic_error("Unrecognised game ID");
  }
}

bool isGogInstall(const GameId gameId,
                  const std::filesystem::path& installPath) {
  const auto gogGameIds = loot::gog::getGogGameIds(gameId);

  for (const auto& gogGameId : gogGameIds) {
    const auto iconPath =
        installPath / std::filesystem::u8path("goggame-" + gogGameId + ".ico");

    if (std::filesystem::exists(iconPath)) {
      return true;
    }
  }

  return false;
}

bool isEpicInstall(const GameId gameId,
                   const std::filesystem::path& installPath) {
  switch (gameId) {
    case GameId::tes5se:
      return std::filesystem::exists(installPath / "EOSSDK-Win64-Shipping.dll");
    case GameId::fo3:
      return std::filesystem::exists(installPath / "FalloutLauncherEpic.exe");
    case GameId::fonv:
      return std::filesystem::exists(installPath / "EOSSDK-Win32-Shipping.dll");
    case GameId::tes3:
    case GameId::tes4:
    case GameId::nehrim:
    case GameId::tes5:
    case GameId::tes5vr:
    case GameId::enderal:
    case GameId::enderalse:
    case GameId::fo4:
    case GameId::fo4vr:
    case GameId::starfield:
    case GameId::openmw:
    case GameId::oblivionRemastered:
      return false;
    default:
      throw std::logic_error("Unsupported GameId value");
  }
}

bool isMicrosoftInstall(const GameId gameId,
                        const std::filesystem::path& installPath) {
  switch (gameId) {
    case GameId::tes3:
    case GameId::tes4:
    case GameId::fo3:
    case GameId::fonv:
      // tes3, tes4, fo3 and fonv install paths are localised, with the
      // appxmanifest.xml file sitting in the parent directory.
      return std::filesystem::exists(installPath.parent_path() /
                                     "appxmanifest.xml");
    case GameId::tes5se:
    case GameId::fo4:
    case GameId::starfield:
    case GameId::oblivionRemastered:
      return std::filesystem::exists(installPath / "appxmanifest.xml");
    case GameId::nehrim:
    case GameId::tes5:
    case GameId::tes5vr:
    case GameId::enderal:
    case GameId::enderalse:
    case GameId::fo4vr:
    case GameId::openmw:
      return false;
    default:
      throw std::logic_error("Unsupported GameId value");
  }
}

std::optional<GameInstall> findGameInstallInRegistry(
    const loot::RegistryInterface& registry,
    const GameId gameId,
    const RegistryValue& registryValue) {
  const auto path = loot::readPathFromRegistry(registry, registryValue);

  if (path.has_value() &&
      loot::isValidGamePath(
          gameId, loot::getMasterFilename(gameId), path.value())) {
    // Need to check what source the game is from.
    // The generic registry keys are not written by EGS or the MS Store,
    // so treat anything other than Steam and GOG as unknown.

    if (isSteamInstall(gameId, path.value())) {
      return GameInstall{
          gameId, InstallSource::steam, path.value(), std::filesystem::path()};
    }

    if (isGogInstall(gameId, path.value())) {
      return GameInstall{
          gameId, InstallSource::gog, path.value(), std::filesystem::path()};
    }

    return GameInstall{
        gameId, InstallSource::unknown, path.value(), std::filesystem::path()};
  }

  return std::nullopt;
}

std::vector<GameInstall> findGameInstallsInRegistry(
    const loot::RegistryInterface& registry,
    const GameId gameId) {
  std::vector<GameInstall> installs;
  for (const auto& registryValue : getRegistryValues(gameId)) {
    const auto gameInstall =
        findGameInstallInRegistry(registry, gameId, registryValue);
    if (gameInstall.has_value()) {
      installs.push_back(gameInstall.value());
    }
  }

  return installs;
}

#ifdef _WIN32
std::optional<GameInstall> findSiblingGameInstall(const GameId gameId) {
  const auto path = std::filesystem::current_path().parent_path();

  if (!loot::isValidGamePath(gameId, loot::getMasterFilename(gameId), path)) {
    return std::nullopt;
  }

  if (isSteamInstall(gameId, path)) {
    return GameInstall{
        gameId, InstallSource::steam, path, std::filesystem::path()};
  }

  if (isGogInstall(gameId, path)) {
    return GameInstall{
        gameId, InstallSource::gog, path, std::filesystem::path()};
  }

  if (isEpicInstall(gameId, path)) {
    return GameInstall{
        gameId, InstallSource::epic, path, std::filesystem::path()};
  }

  if (isMicrosoftInstall(gameId, path)) {
    return GameInstall{
        gameId, InstallSource::microsoft, path, std::filesystem::path()};
  }

  return GameInstall{
      gameId, InstallSource::unknown, path, std::filesystem::path()};
}
#endif

#ifndef _WIN32
std::vector<GameInstall> findOpenMWLinuxInstalls() {
  static const std::array<std::filesystem::path, 6> OPENMW_PATHS = {
      // Ubuntu, Debian
      "/usr/games",
      // Ubuntu, Debian from inside a Flatpak sandbox
      "/run/host/usr/games",
      // Arch, OpenSUSE
      "/usr/bin",
      // Arch, OpenSUSE from inside a Flatpak sandbox
      "/run/host/usr/bin",
      // System Flatpak
      "/var/lib/flatpak/app/org.openmw.OpenMW/current/active/files/bin",
      // User Flatpak
      loot::getUserProfilePath() /
          ".local/share/flatpak/app/org.openmw.OpenMW/current/active/"
          "files/bin"};

  std::vector<GameInstall> installs;
  const auto masterFilename = loot::getMasterFilename(GameId::openmw);
  for (const auto& path : OPENMW_PATHS) {
    if (loot::isValidGamePath(GameId::openmw, masterFilename, path)) {
      installs.push_back(GameInstall{GameId::openmw,
                                     InstallSource::unknown,
                                     path,
                                     std::filesystem::path()});
    }
  }

  return installs;
}
#endif
}

namespace loot::generic {
bool isMicrosoftInstall(const GameId gameId,
                        const std::filesystem::path& installPath) {
  return ::isMicrosoftInstall(gameId, installPath);
}

std::vector<GameInstall> findGameInstalls(const RegistryInterface& registry,
                                          const GameId gameId) {
  std::vector<GameInstall> installs;

#ifdef _WIN32
  try {
    // Only run on Windows because it assumes the current user's %LOCALAPPDATA%
    // path is used.
    const auto sibling = findSiblingGameInstall(gameId);
    if (sibling.has_value()) {
      installs.push_back(sibling.value());
    }
  } catch (const std::exception& e) {
    const auto logger = getLogger();
    if (logger) {
      logger->error("Error while checking for a sibling install of game {}: {}",
                    getGameName(gameId),
                    e.what());
    }
  }
#else
  if (gameId == GameId::openmw) {
    installs = findOpenMWLinuxInstalls();
  }
#endif

  try {
    for (auto registryInstall : findGameInstallsInRegistry(registry, gameId)) {
      installs.push_back(registryInstall);
    }
  } catch (const std::exception& e) {
    const auto logger = getLogger();
    if (logger) {
      logger->error(
          "Error while trying to find {} using a generic Registry key: {}",
          getGameName(gameId),
          e.what());
    }
  }

  return installs;
}

// Check if the given game settings resolve to an installed game, and
// detect its ID and install source.
std::optional<GameInstall> detectGameInstall(const GameSettings& settings) {
  try {
    if (!isValidGamePath(settings.getId(),
                         settings.getMasterFilename(),
                         settings.getGamePath())) {
      return std::nullopt;
    }

    const auto gameId = settings.getId();
    const auto installPath = settings.getGamePath();

    if (isSteamInstall(gameId, installPath)) {
      return GameInstall{gameId,
                         InstallSource::steam,
                         installPath,
                         settings.getGameLocalPath()};
    }

    if (isGogInstall(gameId, installPath)) {
      return GameInstall{
          gameId, InstallSource::gog, installPath, settings.getGameLocalPath()};
    }

    if (isEpicInstall(gameId, installPath)) {
      return GameInstall{gameId,
                         InstallSource::epic,
                         installPath,
                         settings.getGameLocalPath()};
    }

    if (::isMicrosoftInstall(gameId, installPath)) {
      return GameInstall{gameId,
                         InstallSource::microsoft,
                         installPath,
                         settings.getGameLocalPath()};
    }

    return GameInstall{gameId,
                       InstallSource::unknown,
                       installPath,
                       settings.getGameLocalPath()};
  } catch (const std::exception& e) {
    const auto logger = getLogger();
    logger->error(
        "Error while detecting install for game with folder name {}: {}",
        settings.getFolderName(),
        e.what());

    return std::nullopt;
  }
}
}
