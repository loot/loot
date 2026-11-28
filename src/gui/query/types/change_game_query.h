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

#ifndef LOOT_GUI_QUERY_CHANGE_GAME_QUERY
#define LOOT_GUI_QUERY_CHANGE_GAME_QUERY

#include "gui/query/types/get_game_data_query.h"

namespace loot {
class ChangeGameQuery : public Query {
public:
  ChangeGameQuery(GamesManager& gamesManager,
                  GameSettings&& gameSettings,
                  std::filesystem::path&& preludePath,
                  std::string&& language,
                  std::function<void(std::string)>&& sendProgressUpdate) :
      gamesManager_(&gamesManager),
      preludePath_(std::move(preludePath)),
      gameSettings_(std::move(gameSettings)),
      language_(std::move(language)),
      sendProgressUpdate_(std::move(sendProgressUpdate)) {}

  QueryResult executeLogic() override {
    gamesManager_->setCurrentGame(std::move(gameSettings_));

    GetGameDataQuery subQuery(gamesManager_->getCurrentGame(),
                              std::move(preludePath_),
                              std::move(language_),
                              std::move(sendProgressUpdate_));

    return subQuery.executeLogic();
  }

private:
  GamesManager* gamesManager_;
  std::filesystem::path preludePath_;
  GameSettings gameSettings_;
  std::string language_;
  std::function<void(std::string)> sendProgressUpdate_;
};
}

#endif
