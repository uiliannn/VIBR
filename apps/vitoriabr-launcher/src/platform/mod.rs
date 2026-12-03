//! The operating-system services the runtime asks for, behind traits.
//!
//! Everything here is the seam between the tree and Windows: the dialogs the
//! launcher shows, the Authenticode check on the DLLs it accepts, and the font
//! machinery the on-screen text is set with. Each is a trait, so the rest of
//! the tree — and the tests — can stand a fake in for a window, COM, GDI or
//! WinVerifyTrust.
//!
//! The adapters live where the platform calls already are: `apps/vitoriabr`
//! implements [`dialog`] and [`signature`], and `vitoriabr-gpu`'s host UI
//! implements [`font`] with GDI. Nothing here knows about `windows`; the types
//! are plain Rust, and a platform that has none of this can return "no" rather
//! than fail to build.
//!
//! The dot font in `vitoriabr-gpu`'s `host/font.rs` is not here on purpose: it
//! is a table of 5x7 bitmaps, not a platform service, and needs no seam.

#![allow(unused_imports)]

pub mod dialog;
pub mod signature;

pub use dialog::{Dialog, DialogError, FakeDialog, FileFilter, Picked, WindowHandle};
pub use signature::{FakeVerifier, SignatureError, SignatureVerifier};
