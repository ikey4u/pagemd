//! Display-only views of large JSON documents.
//!
//! [`Document`] validates the text once and keeps a compact byte-offset
//! entry per value; keys, strings and numbers are read from the original
//! text only when shown. [`Outline`] turns expanded entries into rows and
//! groups long arrays and objects into nested ranges of at most
//! [`GROUP_LIMIT`] rows. The HTML page and the native GPUI view share them.
mod display;
mod html;
mod index;
mod outline;

use std::{
    io::Read,
    path::Path,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

pub use display::{
    badge, bytes, compact_count, count, group_size, match_ranges, pretty,
    scalar, search, summary, Pretty, GROUP_LIMIT,
};
pub use html::{render_html, render_page, CSS, SCRIPT};
pub use index::{Children, Document, Error, Kind, NodeId};
pub use outline::{Entry, Label, Outline, Row};

/// Shared loading progress, readable while a background load runs.
#[derive(Default)]
pub struct Progress {
    /// Bytes read from the file.
    pub read: AtomicU64,
    /// Bytes indexed.
    pub indexed: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
}

impl Progress {
    /// Reading and indexing each count as half of the work.
    pub fn fraction(&self) -> f32 {
        let total = self.total.load(Ordering::Relaxed).max(1) as f64;
        let read = self.read.load(Ordering::Relaxed) as f64;
        let indexed = self.indexed.load(Ordering::Relaxed) as f64;
        (((read + indexed) / (2. * total)) as f32).clamp(0., 1.)
    }
}

/// Read and index a file, reporting into `progress`.
pub fn load_file(path: &Path, progress: &Progress) -> Result<Document, String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let total = file.metadata().map_err(|e| e.to_string())?.len();
    progress.total.store(total, Ordering::Relaxed);
    let mut bytes = Vec::with_capacity(total as usize);
    let mut chunk = vec![0; 8 << 20];
    loop {
        if progress.cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled.to_string());
        }
        let read = file.read(&mut chunk).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read]);
        progress.read.store(bytes.len() as u64, Ordering::Relaxed);
    }
    progress.total.store(bytes.len() as u64, Ordering::Relaxed);
    index_bytes(bytes, progress)
}

/// Index text that is already in memory, reporting into `progress`.
pub fn index_bytes(
    bytes: Vec<u8>,
    progress: &Progress,
) -> Result<Document, String> {
    let len = bytes.len() as u64;
    progress.total.store(len, Ordering::Relaxed);
    progress.read.store(len, Ordering::Relaxed);
    let document = Document::from_bytes_with_progress(bytes, |at| {
        progress.indexed.store(at, Ordering::Relaxed);
        !progress.cancel.load(Ordering::Relaxed)
    })
    .map_err(|error| error.to_string())?;
    progress.indexed.store(len, Ordering::Relaxed);
    Ok(document)
}
