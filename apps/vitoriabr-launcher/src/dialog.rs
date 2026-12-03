//! The Windows shell dialogs for choosing a folder (the user's game) or a file
//! (the engine, the cover), behind `vitoriabr_core::platform::Dialog`.

use std::path::PathBuf;

use crate::platform::{Dialog, DialogError, FileFilter, WindowHandle};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FILEOPENDIALOGOPTIONS, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog,
    IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::core::{HSTRING, PCWSTR};

/// `ERROR_CANCELLED` as an HRESULT: what closing the dialog reports. That is a
/// choice the user made, not a failure.
const CANCELLED: u32 = 0x8007_04C7;

/// The shell's folder and file dialogs.
pub struct WindowsDialog;

impl WindowsDialog {
    /// Shows the dialog and returns the chosen path, or `None` when the user
    /// cancelled.
    fn choose(
        &self,
        owner: WindowHandle,
        title: &str,
        extra: FILEOPENDIALOGOPTIONS,
        filter: Option<FileFilter<'_>>,
    ) -> Result<Option<PathBuf>, DialogError> {
        let failed = |what: &str, error: windows::core::Error| DialogError {
            reason: format!("{what}: {error}"),
        };
        // SAFETY: COM on the window's thread (a second call only returns S_FALSE);
        // the filter's texts live until the end of the call; the path's text is
        // freed with CoTaskMemFree after being copied.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                    .map_err(|error| failed("CoCreateInstance", error))?;
            let options = dialog
                .GetOptions()
                .map_err(|error| failed("GetOptions", error))?;
            dialog
                .SetOptions(options | FOS_FORCEFILESYSTEM | extra)
                .map_err(|error| failed("SetOptions", error))?;
            dialog
                .SetTitle(&HSTRING::from(title))
                .map_err(|error| failed("SetTitle", error))?;
            let texts =
                filter.map(|filter| (HSTRING::from(filter.name), HSTRING::from(filter.pattern)));
            if let Some((name, pattern)) = &texts {
                let spec = [COMDLG_FILTERSPEC {
                    pszName: PCWSTR(name.as_ptr()),
                    pszSpec: PCWSTR(pattern.as_ptr()),
                }];
                dialog
                    .SetFileTypes(&spec)
                    .map_err(|error| failed("SetFileTypes", error))?;
            }
            if let Err(error) = dialog.Show(Some(HWND(owner.0 as *mut _))) {
                return if error.code().0 as u32 == CANCELLED {
                    Ok(None)
                } else {
                    Err(failed("Show", error))
                };
            }
            let item = dialog
                .GetResult()
                .map_err(|error| failed("GetResult", error))?;
            let name = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|error| failed("GetDisplayName", error))?;
            let path = name.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(name.0 as *const _));
            Ok(path)
        }
    }
}

impl Dialog for WindowsDialog {
    fn pick_folder(
        &self,
        owner: WindowHandle,
        title: &str,
    ) -> Result<Option<PathBuf>, DialogError> {
        self.choose(owner, title, FOS_PICKFOLDERS, None)
    }

    fn pick_file(
        &self,
        owner: WindowHandle,
        title: &str,
        filter: FileFilter<'_>,
    ) -> Result<Option<PathBuf>, DialogError> {
        self.choose(owner, title, FOS_FILEMUSTEXIST, Some(filter))
    }
}

/// The folder the user chose, or `None` if they cancelled. `owner`: the
/// launcher's window.
pub fn pick_folder(owner: isize, title: &str) -> Option<String> {
    chosen(WindowsDialog.pick_folder(WindowHandle(owner), title))
}

/// A file of the `pattern` type (e.g. `*.exe`), or `None` if the user
/// cancelled.
pub fn pick_file(owner: isize, title: &str, name: &str, pattern: &str) -> Option<String> {
    let filter = FileFilter { name, pattern };
    chosen(WindowsDialog.pick_file(WindowHandle(owner), title, filter))
}

/// What the launcher's callers act on: a path, or nothing. A cancel and a
/// dialog that could not open end the same way for them — no path.
fn chosen(result: Result<Option<PathBuf>, DialogError>) -> Option<String> {
    result
        .ok()
        .flatten()
        .map(|path| path.to_string_lossy().into_owned())
}
