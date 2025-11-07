use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use fun_time::fun_time;

use crate::common::dir_traversal::{Collect, DirTraversalBuilder};
use crate::common::model::{CheckingMethod, FileEntry, ToolType};
use crate::common::progress_data::{CurrentStage, ProgressData};
use crate::common::tool_data::CommonToolData;
use crate::tools::no_hard_links::{Info, NoHardLinks};

impl NoHardLinks {
    pub fn new() -> Self {
        Self {
            common_data: CommonToolData::new(ToolType::NoHardLinks),
            information: Info::default(),
            files_without_hard_links: Vec::new(),
        }
    }

    #[fun_time(message = "find_no_hard_links", level = "debug")]
    pub fn find_no_hard_links(&mut self, stop_flag: &Arc<AtomicBool>, progress_sender: Option<&Sender<ProgressData>>) -> bool {
        // First, collect all files recursively
        let traversal = DirTraversalBuilder::new()
            .common_data(&self.common_data)
            .stop_flag(stop_flag)
            .progress_sender(progress_sender)
            .checking_method(CheckingMethod::None)
            .collect(Collect::Files)
            .group_by(|fe| fe.path.clone());

        let result = traversal.build().run();

        let mut all_files = match result {
            crate::common::dir_traversal::DirTraversalResult::SuccessFiles { grouped_file_entries, .. } => {
                grouped_file_entries.into_values().flatten().collect::<Vec<FileEntry>>()
            }
            crate::common::dir_traversal::DirTraversalResult::Stopped => {
                return false;
            }
        };

        // Group files by their inode/file_id
        #[cfg(target_family = "unix")]
        let mut inode_map: HashMap<u64, Vec<FileEntry>> = HashMap::new();
        
        #[cfg(target_family = "windows")]
        let mut inode_map: HashMap<u128, Vec<FileEntry>> = HashMap::new();

        for file in &all_files {
            #[cfg(target_family = "unix")]
            if let Ok(meta) = fs::metadata(&file.path) {
                let inode = meta.ino();
                inode_map.entry(inode).or_default().push(file.clone());
            }
            
            #[cfg(target_family = "windows")]
            if let Ok(meta) = file_id::get_high_res_file_id(&file.path) {
                if let file_id::FileId::HighRes { file_id, .. } = meta {
                    inode_map.entry(file_id).or_default().push(file.clone());
                }
            }
        }

        // Find all files that have only one occurrence (no hard links)
        let mut files_without_hard_links = vec![];
        for (_, files) in &inode_map {
            if files.len() == 1 {
                files_without_hard_links.push(files[0].clone());
            }
        }

        // Now, we need to find all files that are in directories without any hard links
        // To do this, we'll:
        // 1. Collect all directories that contain at least one file with hard links
        // 2. Exclude files that are in those directories
        let mut directories_with_hard_links: HashSet<PathBuf> = HashSet::new();
        
        for (_, files) in &inode_map {
            if files.len() > 1 {
                for file in files {
                    if let Some(parent_dir) = file.path.parent() {
                        directories_with_hard_links.insert(parent_dir.to_path_buf());
                    }
                }
            }
        }

        // Now, filter the files to only include those not in directories with hard links
        let mut result_files = vec![];
        for file in files_without_hard_links {
            if let Some(parent_dir) = file.path.parent() {
                if !directories_with_hard_links.contains(parent_dir) {
                    result_files.push(file);
                }
            }
        }

        self.files_without_hard_links = result_files;
        self.information.number_of_files_without_hard_links = self.files_without_hard_links.len();

        true
    }
}