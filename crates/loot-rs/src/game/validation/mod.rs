mod bash_tags;
mod messages;

pub use bash_tags::{get_tag_conflicts, read_bash_tags_file};
pub use messages::create_dirty_edits_warning;
