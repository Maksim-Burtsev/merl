use std::cell::RefCell;
use std::path::{Path, PathBuf};

type Asked = (PathBuf, usize, String, bool, Option<usize>);

thread_local! {
    static ASKED: RefCell<Vec<Asked>> = const { RefCell::new(Vec::new()) };
}

pub(super) struct Typing;

impl Typing {
    pub(super) fn begin(
        file: &Path,
        line0: usize,
        name: &str,
        above: bool,
        col: Option<usize>,
    ) -> Option<Self> {
        let asked = (file.to_path_buf(), line0, name.to_owned(), above, col);
        ASKED.with_borrow_mut(|open| {
            if open.contains(&asked) {
                return None;
            }
            open.push(asked);
            Some(Self)
        })
    }
}

impl Drop for Typing {
    fn drop(&mut self) {
        ASKED.with_borrow_mut(|open| {
            open.pop();
        });
    }
}
