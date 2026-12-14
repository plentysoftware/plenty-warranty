//! A pretend phone for tests: a clock that can be moved, a folder, and what was asked of it.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use warranty::remind::Notice;

use crate::phone::Phone;

/// The pretend phone.
pub struct Fake {
    /// Now (ms).
    pub now: Cell<i64>,
    /// The app's folder.
    pub dir: Option<PathBuf>,
    /// Notifications shown.
    pub shown: RefCell<Vec<Notice>>,
    /// Jobs asked for.
    pub jobs: RefCell<Vec<String>>,
    /// Times the widget was drawn again.
    pub widgets: Cell<usize>,
}

impl Fake {
    /// A phone in Brisbane at `now`, with `dir` as its app folder.
    pub fn new(now: i64, dir: Option<PathBuf>) -> Fake {
        Fake {
            now: Cell::new(now),
            dir,
            shown: RefCell::new(Vec::new()),
            jobs: RefCell::new(Vec::new()),
            widgets: Cell::new(0),
        }
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
    fn zone(&self) -> String {
        "Australia/Brisbane".into()
    }
    fn seed(&self) -> u64 {
        42
    }
    fn app_dir(&self) -> Option<PathBuf> {
        self.dir.clone()
    }
    fn show(&self, notice: &Notice) {
        self.shown.borrow_mut().push(notice.clone());
    }
    fn widgets_changed(&self) {
        self.widgets.set(self.widgets.get() + 1);
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.into());
    }
}
