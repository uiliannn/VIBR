//! Who signed a file, when the platform can tell.
//!
//! The launcher only installs DLLs signed by the vendor that made them, so it
//! asks the platform for the display name of the signing certificate's subject
//! and compares it with the names it accepts. Windows answers through
//! Authenticode (`WinVerifyTrust`, in `apps/vitoriabr/src/nvidia.rs`); a test
//! answers with [`FakeVerifier`].

#![allow(dead_code)]

use std::path::Path;

/// `TRUST_E_NOSIGNATURE`, the platform code for a file with no signature at
/// all: what [`FakeVerifier`] reports for a file it does not know.
pub const TRUST_E_NOSIGNATURE: u32 = 0x800B_0100;

/// Why a file's signature could not be established.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureError {
    /// The file carries no valid signature. `status` is the platform's own
    /// verification code, 0 when it has none to report.
    Invalid { status: u32 },
    /// The platform cannot verify signatures for this file.
    Unsupported,
}

impl std::fmt::Display for SignatureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid { status } => write!(f, "no valid signature ({status:#x})"),
            Self::Unsupported => f.write_str("signature verification is not available here"),
        }
    }
}

impl std::error::Error for SignatureError {}

/// The platform's signature verifier.
pub trait SignatureVerifier {
    /// The display name of the signing certificate's subject, when `path`
    /// carries a valid signature.
    fn signer(&self, path: &Path) -> Result<String, SignatureError>;
}

/// A verifier that answers from a list, so callers can be tested without
/// WinVerifyTrust: a file the list does not name has no valid signature.
#[derive(Debug, Default, Clone)]
pub struct FakeVerifier {
    signed: Vec<(String, String)>,
}

impl FakeVerifier {
    /// A verifier where each `(file name, signer)` of `signed` carries a valid
    /// signature from that signer.
    pub fn new(signed: &[(&str, &str)]) -> Self {
        Self {
            signed: signed
                .iter()
                .map(|(file, signer)| ((*file).to_owned(), (*signer).to_owned()))
                .collect(),
        }
    }

    /// The same verifier with `file` signed by `signer`, replacing whatever it
    /// answered for that file before.
    pub fn with(mut self, file: &str, signer: &str) -> Self {
        let entry = (file.to_owned(), signer.to_owned());
        match self.signed.iter_mut().find(|(name, _)| *name == entry.0) {
            Some(existing) => *existing = entry,
            None => self.signed.push(entry),
        }
        self
    }
}

impl SignatureVerifier for FakeVerifier {
    fn signer(&self, path: &Path) -> Result<String, SignatureError> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.signed
            .iter()
            .find(|(file, _)| *file == name)
            .map(|(_, signer)| signer.clone())
            .ok_or(SignatureError::Invalid {
                status: TRUST_E_NOSIGNATURE,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fake_names_the_signer_of_the_files_it_knows() {
        let verifier = FakeVerifier::new(&[("sl.dlss.dll", "NVIDIA Corporation")]);
        assert_eq!(
            verifier.signer(Path::new("jogo/bin/x64/sl.dlss.dll")),
            Ok("NVIDIA Corporation".to_owned())
        );
        assert_eq!(
            verifier.signer(Path::new("jogo/bin/x64/sl.common.dll")),
            Err(SignatureError::Invalid {
                status: TRUST_E_NOSIGNATURE
            })
        );
    }

    #[test]
    fn a_fake_takes_more_files_as_it_goes() {
        let verifier = FakeVerifier::new(&[("a.dll", "A")]).with("b.dll", "B");
        assert_eq!(verifier.signer(Path::new("b.dll")), Ok("B".to_owned()));
    }

    #[test]
    fn a_fake_overrides_a_signer_it_already_had() {
        let verifier = FakeVerifier::new(&[("a.dll", "A")]).with("a.dll", "Contoso Ltd");
        assert_eq!(
            verifier.signer(Path::new("a.dll")),
            Ok("Contoso Ltd".to_owned())
        );
    }

    #[test]
    fn signature_errors_read_as_sentences() {
        assert_eq!(
            SignatureError::Invalid {
                status: 0x800B_0100
            }
            .to_string(),
            "no valid signature (0x800b0100)"
        );
        assert_eq!(
            SignatureError::Unsupported.to_string(),
            "signature verification is not available here"
        );
    }
}
