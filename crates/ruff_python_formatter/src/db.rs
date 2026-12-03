use ruff_db::{Db as SourceDb, files::File};

use crate::PyFormatOptions;

pub trait Db: SourceDb {
    /// Returns the formatting options
    fn format_options(&self, file: File) -> PyFormatOptions;
}
