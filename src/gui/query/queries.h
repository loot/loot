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

#ifndef LOOT_GUI_QUERY_QUERIES
#define LOOT_GUI_QUERY_QUERIES

#include <functional>
#include <memory>
#include <string>

#include "gui/query/query.h"
#include "loot-cxx/src/lib.rs.h"

namespace loot {

class OpaqueQuery : public Query {
public:
  explicit OpaqueQuery(
      ::rust::Box<rust::QueryHandle>&& query,
      std::unique_ptr<std::function<void(std::string)>>&& progressCallback);

  QueryResult executeLogic() override;

private:
  ::rust::Box<rust::QueryHandle> query_;
  std::unique_ptr<std::function<void(std::string)>> progressCallback_;
};

}

#endif
