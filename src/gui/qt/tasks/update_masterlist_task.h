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

#ifndef LOOT_GUI_QT_TASKS_UPDATE_MASTERLIST_TASK
#define LOOT_GUI_QT_TASKS_UPDATE_MASTERLIST_TASK

#include <QtNetwork/QNetworkAccessManager>

#include "gui/qt/tasks/network_task.h"
#include "gui/state/state_interface.h"

namespace loot {
class UpdatePreludeTask : public NetworkTask {
  Q_OBJECT
public:
  explicit UpdatePreludeTask(std::string_view preludeSource,
                             const std::filesystem::path& preludePath);

public slots:
  void execute() override;

private:
  std::string preludeSource;
  std::filesystem::path preludePath;

  QNetworkAccessManager* networkAccessManager{nullptr};

private slots:
  void onReplyFinished();
};

class UpdateMasterlistTask : public NetworkTask {
  Q_OBJECT
public:
  explicit UpdateMasterlistTask(const StateInterface& state);
  UpdateMasterlistTask(std::string_view gameFolderName,
                       std::string_view masterlistSource,
                       const std::filesystem::path& masterlistPath);

public slots:
  void execute() override;

private:
  std::string gameFolderName;
  std::string masterlistSource;
  std::filesystem::path masterlistPath;

  QNetworkAccessManager* networkAccessManager{nullptr};

private slots:
  void onReplyFinished();
};
}

#endif
