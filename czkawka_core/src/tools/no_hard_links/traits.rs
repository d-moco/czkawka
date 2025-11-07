use std::io::prelude::*;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use fun_time::fun_time;

use crate::common::model::WorkContinueStatus;
use crate::common::progress_data::ProgressData;
use crate::common::tool_data::{CommonData, CommonToolData, DeleteItemType, DeleteMethod};
use crate::common::traits::{AllTraits, DebugPrint, DeletingItems, PrintResults, Search};
use crate::tools::no_hard_links::{Info, NoHardLinks};

impl AllTraits for NoHardLinks {}

impl Search for NoHardLinks {
    #[fun_time(message = "find_no_hard_links", level = "info")]
    fn search(&mut self, stop_flag: &Arc<AtomicBool>, progress_sender: Option<&Sender<ProgressData>>) {
        self.prepare_items();
        if self.find_no_hard_links(stop_flag, progress_sender) == false {
            self.common_data.stopped_search = true;
            return;
        }
        if self.delete_files(stop_flag, progress_sender) == WorkContinueStatus::Stop {
            self.common_data.stopped_search = true;
            return;
        }
        self.debug_print();
    }
}

impl DebugPrint for NoHardLinks {
    #[expect(clippy::print_stdout)]
    fn debug_print(&self) {
        if !cfg!(debug_assertions) {
            return;
        }
        println!("---------------DEBUG PRINT---------------");
        println!("Files without hard links list size - {}", self.files_without_hard_links.len());
        self.debug_print_common();
        println!("-----------------------------------------");
    }
}

impl PrintResults for NoHardLinks {
    fn write_results<T: Write>(&self, writer: &mut T) -> std::io::Result<()> {
        writeln!(
            writer,
            "Results of searching {:?} with excluded directories {:?} and excluded items {:?}",
            self.common_data.directories.included_directories,
            self.common_data.directories.excluded_directories,
            self.common_data.excluded_items.get_excluded_items()
        )?;

        if !self.files_without_hard_links.is_empty() {
            writeln!(writer, "Found {} files without hard links in their directories.", self.information.number_of_files_without_hard_links)?;
            for file_entry in &self.files_without_hard_links {
                writeln!(writer, "\"{}\"", file_entry.path.to_string_lossy())?;
            }
        } else {
            write!(writer, "Not found any files without hard links in their directories.")?;
        }

        Ok(())
    }

    fn save_results_to_file_as_json(&self, file_name: &str, pretty_print: bool) -> std::io::Result<()> {
        self.save_results_to_file_as_json_internal(file_name, &self.files_without_hard_links, pretty_print)
    }
}

impl CommonData for NoHardLinks {
    type Info = Info;
    type Parameters = ();

    fn get_information(&self) -> Self::Info {
        self.information.clone()
    }
    
    fn get_params(&self) -> Self::Parameters {}
    
    fn get_cd(&self) -> &CommonToolData {
        &self.common_data
    }
    
    fn get_cd_mut(&mut self) -> &mut CommonToolData {
        &mut self.common_data
    }
    
    fn found_any_broken_files(&self) -> bool {
        self.information.number_of_files_without_hard_links > 0
    }
}

impl DeletingItems for NoHardLinks {
    #[fun_time(message = "delete_files", level = "debug")]
    fn delete_files(&mut self, stop_flag: &Arc<AtomicBool>, progress_sender: Option<&Sender<ProgressData>>) -> WorkContinueStatus {
        match self.common_data.delete_method {
            DeleteMethod::Delete => self.delete_simple_elements_and_add_to_messages(stop_flag, progress_sender, DeleteItemType::DeletingFiles(self.files_without_hard_links.clone())),
            DeleteMethod::None => WorkContinueStatus::Continue,
            _ => unreachable!(),
        }
    }
}