pub mod core;
pub mod traits;

use crate::common::model::FileEntry;
use crate::common::tool_data::CommonToolData;

#[derive(Default, Clone)]
pub struct Info {
    pub number_of_files_without_hard_links: usize,
}

pub struct NoHardLinks {
    common_data: CommonToolData,
    information: Info,
    files_without_hard_links: Vec<FileEntry>,
}

impl Default for NoHardLinks {
    fn default() -> Self {
        Self::new()
    }
}

impl NoHardLinks {
    pub const fn get_files_without_hard_links(&self) -> &Vec<FileEntry> {
        &self.files_without_hard_links
    }

    pub const fn get_information(&self) -> &Info {
        &self.information
    }
}