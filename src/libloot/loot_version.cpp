#include "loot/loot_version.h"

#include "loot-cxx/src/lib.rs.h"

namespace loot {

LOOT_API std::string GetLiblootVersion() {
  return std::string(loot::rust::libloot_version());
}

LOOT_API std::string GetLiblootRevision() {
  return std::string(loot::rust::libloot_revision());
}
}
