//! The platform's dialogs for choosing a folder or a file.
//!
//! The launcher asks for three things this way — the title's folder, the
//! engine's folder, and the files it installs from — so the seam is one trait
//! with two choices. Windows shows them through the shell's `IFileOpenDialog`
//! (the adapter is `apps/vitoriabr/src/dialog.rs`); a test answers with
//! [`FakeDialog`].

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;

/// The window a dialog is modal to, as the platform handed it out. Carried as
/// an integer so no toolkit handle type leaks into the trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WindowHandle(pub isize);

impl WindowHandle {
    /// No owner: the dialog stands on its own.
    pub const NONE: WindowHandle = WindowHandle(0);
}

/// A filter of the file dialog: the name it lists and the pattern it accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileFilter<'a> {
    /// Shown in the dialog's file-type list, e.g. `"Pacote do VitoriaBR"`.
    pub name: &'a str,
    /// Semicolon-separated patterns, e.g. `"*.png;*.jpg"`.
    pub pattern: &'a str,
}

/// Why a dialog could not be shown at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogError {
    /// The platform's own description.
    pub reason: String,
}

impl std::fmt::Display for DialogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the dialog could not be shown: {}", self.reason)
    }
}

impl std::error::Error for DialogError {}

/// What a dialog call answers: the chosen path, or `None` when the user
/// cancelled.
pub type Picked = Result<Option<PathBuf>, DialogError>;

/// The platform's folder and file dialogs.
///
/// A choice the user made is `Ok(Some(path))`; a choice the user cancelled is
/// `Ok(None)`, which is not an error; `Err` is the dialog itself failing to
/// open.
pub trait Dialog {
    /// Asks for a folder.
    fn pick_folder(&self, owner: WindowHandle, title: &str) -> Picked;

    /// Asks for a file the `filter` accepts.
    fn pick_file(&self, owner: WindowHandle, title: &str, filter: FileFilter<'_>) -> Picked;
}

/// A dialog that answers from a list, so callers can be tested without a
/// window or COM: each call takes the next answer, and a call past the end of
/// the list cancels.
#[derive(Debug, Default)]
pub struct FakeDialog {
    answers: RefCell<VecDeque<Option<PathBuf>>>,
    asked: RefCell<Vec<(String, String)>>,
}

impl FakeDialog {
    /// A dialog that answers with `answers` in order.
    pub fn new(answers: Vec<Option<&str>>) -> Self {
        Self {
            answers: RefCell::new(answers.into_iter().map(|a| a.map(PathBuf::from)).collect()),
            asked: RefCell::new(Vec::new()),
        }
    }

    /// Every request made so far, as `(title, filter pattern)`; a folder pick
    /// has an empty pattern.
    pub fn asked(&self) -> Vec<(String, String)> {
        self.asked.borrow().clone()
    }

    fn next(&self, title: &str, pattern: &str) -> Result<Option<PathBuf>, DialogError> {
        self.asked
            .borrow_mut()
            .push((title.to_owned(), pattern.to_owned()));
        Ok(self.answers.borrow_mut().pop_front().flatten())
    }
}

impl Dialog for FakeDialog {
    fn pick_folder(&self, _owner: WindowHandle, title: &str) -> Picked {
        self.next(title, "")
    }

    fn pick_file(&self, _owner: WindowHandle, title: &str, filter: FileFilter<'_>) -> Picked {
        self.next(title, filter.pattern)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fake_answers_in_order_and_remembers_the_questions() {
        let dialog = FakeDialog::new(vec![Some("/jogo"), None, Some("/capa.png")]);
        assert_eq!(
            dialog.pick_folder(WindowHandle::NONE, "jogo"),
            Ok(Some(PathBuf::from("/jogo")))
        );
        assert_eq!(dialog.pick_folder(WindowHandle::NONE, "motor"), Ok(None));
        assert_eq!(
            dialog.pick_file(
                WindowHandle(7),
                "capa",
                FileFilter {
                    name: "Imagens",
                    pattern: "*.png",
                },
            ),
            Ok(Some(PathBuf::from("/capa.png")))
        );
        assert_eq!(
            dialog.asked(),
            vec![
                ("jogo".to_owned(), String::new()),
                ("motor".to_owned(), String::new()),
                ("capa".to_owned(), "*.png".to_owned()),
            ]
        );
    }

    #[test]
    fn a_fake_without_answers_cancels() {
        let dialog = FakeDialog::default();
        assert_eq!(dialog.pick_folder(WindowHandle::NONE, "jogo"), Ok(None));
    }

    #[test]
    fn a_dialog_error_reads_as_a_sentence() {
        let error = DialogError {
            reason: "CoCreateInstance failed".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "the dialog could not be shown: CoCreateInstance failed"
        );
    }
}
