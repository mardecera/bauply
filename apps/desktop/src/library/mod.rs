//! Escaneo de carpetas y metadatos de pistas de audio.

mod format;
mod scan;
mod track;

pub use format::{format_clock, format_track_length};
pub use scan::scan_folder;
pub use track::{file_title, rename_file_to_title, write_track_metadata, Scan, Track};

/// Máximo de pistas que se conservan en un escaneo.
pub const MAX_TRACKS: usize = 4000;
