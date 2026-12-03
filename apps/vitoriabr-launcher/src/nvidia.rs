//! Official NVIDIA Streamline v2.14.16 files (DLSS and frame generation): all 8 must exist and carry a valid
//! Authenticode signature from "NVIDIA Corporation". The engine re-checks `sl.interposer.dll` and only loads from
//! this folder plus System32, with no online update.

use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::platform::{SignatureError, SignatureVerifier};

/// Errors produced while validating NVIDIA/D3D12 DLL sets.
#[derive(Debug, thiserror::Error)]
pub enum NvidiaError {
    /// A required DLL is missing from the target directory.
    #[error("missing {name} in {}", dir.display())]
    MissingDll { dir: PathBuf, name: String },

    /// The D3D12 directory itself is absent.
    #[error("missing D3D12 directory at {}", dir.display())]
    MissingD3d12Dir { dir: PathBuf },

    /// A DLL was signed by an unexpected party.
    #[error("{name} signed by \"{actual}\", expected one of [{expected}]")]
    WrongSigner {
        name: String,
        actual: String,
        expected: String,
    },

    /// WinVerifyTrust rejected the file or returned a non-zero status.
    #[error("{} has no valid signature ({status:#x})", path.display())]
    InvalidSignature { path: PathBuf, status: u32 },

    /// The D3D12 directory could not be listed.
    #[error("cannot read {}: {reason}", dir.display())]
    ReadDirFailed { dir: PathBuf, reason: String },

    /// An unexpected entry was found inside the D3D12 directory.
    #[error("unexpected entry in D3D12 directory: {name}")]
    UnexpectedEntry { name: String },
}

pub const DLLS: [&str; 8] = [
    "sl.interposer.dll",
    "sl.common.dll",
    "sl.dlss.dll",
    "sl.dlss_g.dll",
    "sl.reflex.dll",
    "sl.pcl.dll",
    "nvngx_dlss.dll",
    "nvngx_dlssg.dll",
];

/// Accepted signer for NVIDIA Streamline DLLs.
const SIGNER: &str = "NVIDIA Corporation";

pub const D3D12_DLLS: [&str; 2] = ["d3d12core.dll", "d3d12sdklayers.dll"];
const MICROSOFT_SIGNERS: [&str; 2] = ["Microsoft Corporation", "Microsoft Windows"];

/// Returns `Ok` when all 8 DLLs are present in `dir` and signed by NVIDIA; otherwise describes why validation failed.
pub fn check(dir: &Path) -> Result<(), NvidiaError> {
    check_with(dir, &WindowsVerifier)
}

/// [`check`], with the signature decided by `verifier` instead of WinVerifyTrust: what tests use, and what a platform
/// with another signature story would pass in.
pub fn check_with(dir: &Path, verifier: &dyn SignatureVerifier) -> Result<(), NvidiaError> {
    for name in DLLS {
        let path = dir.join(name);
        if !path.is_file() {
            return Err(NvidiaError::MissingDll {
                dir: dir.to_path_buf(),
                name: name.to_owned(),
            });
        }
        let who = verifier
            .signer(&path)
            .map_err(|error| signature_error(&path, error))?;
        if who != SIGNER {
            return Err(NvidiaError::WrongSigner {
                name: name.to_owned(),
                actual: who,
                expected: SIGNER.to_owned(),
            });
        }
    }
    Ok(())
}

/// Returns `Ok` when `dir` contains the official `D3D12Core.dll` and every DLL present is part of the Agility SDK
/// signed by Microsoft.
pub fn check_d3d12(dir: &Path) -> Result<(), NvidiaError> {
    check_d3d12_with(dir, &WindowsVerifier)
}

/// [`check_d3d12`], with the signature decided by `verifier` instead of WinVerifyTrust.
pub fn check_d3d12_with(dir: &Path, verifier: &dyn SignatureVerifier) -> Result<(), NvidiaError> {
    if !dir.is_dir() {
        return Err(NvidiaError::MissingD3d12Dir {
            dir: dir.to_path_buf(),
        });
    }
    if !dir.join("D3D12Core.dll").is_file() {
        return Err(NvidiaError::MissingDll {
            dir: dir.to_path_buf(),
            name: "D3D12Core.dll".to_owned(),
        });
    }
    let entries = std::fs::read_dir(dir).map_err(|e| NvidiaError::ReadDirFailed {
        dir: dir.to_path_buf(),
        reason: e.to_string(),
    })?;
    for entry in entries {
        let entry = entry.map_err(|e| NvidiaError::ReadDirFailed {
            dir: dir.to_path_buf(),
            reason: e.to_string(),
        })?;
        let path = entry.path();
        if path.is_dir() {
            return Err(NvidiaError::UnexpectedEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
            });
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".dll") {
            if !D3D12_DLLS.contains(&lower.as_str()) {
                return Err(NvidiaError::UnexpectedEntry { name });
            }
            let who = verifier
                .signer(&path)
                .map_err(|error| signature_error(&path, error))?;
            if !MICROSOFT_SIGNERS.contains(&who.as_str()) {
                return Err(NvidiaError::WrongSigner {
                    name,
                    actual: who,
                    expected: MICROSOFT_SIGNERS.join(", "),
                });
            }
        } else if !lower.ends_with(".txt") {
            return Err(NvidiaError::UnexpectedEntry { name });
        }
    }
    Ok(())
}

/// The Windows Authenticode verifier: `WinVerifyTrust`, without any online
/// revocation checks.
pub struct WindowsVerifier;

impl SignatureVerifier for WindowsVerifier {
    fn signer(&self, path: &Path) -> Result<String, SignatureError> {
        verify(path)
    }
}

/// A signature failure as this launcher reports it.
fn signature_error(path: &Path, error: SignatureError) -> NvidiaError {
    let status = match error {
        SignatureError::Invalid { status } => status,
        SignatureError::Unsupported => 0,
    };
    NvidiaError::InvalidSignature {
        path: path.to_path_buf(),
        status,
    }
}

/// Returns the display name of the signer of `path` when its Authenticode signature is valid (without performing
/// any online revocation checks).
fn verify(path: &Path) -> Result<String, SignatureError> {
    use windows_sys::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
    use windows_sys::Win32::Security::WinTrust::*;
    let file: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: file.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: structures are fully populated and live across both calls; the second call closes state opened by the first.
    let code = unsafe { WinVerifyTrust(std::ptr::null_mut(), &mut action, (&raw mut data).cast()) };
    let mut name = String::new();
    if code == 0 {
        // SAFETY: verification state remains open until the WTD_STATEACTION_CLOSE below.
        unsafe {
            let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
            if !provider.is_null() {
                let signer = WTHelperGetProvSignerFromChain(provider, 0, 0, 0);
                if !signer.is_null() && (*signer).csCertChain > 0 && !(*signer).pasCertChain.is_null() {
                    let cert = (*(*signer).pasCertChain).pCert;
                    let mut buf = [0u16; 256];
                    let n = CertGetNameStringW(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, std::ptr::null(), buf.as_mut_ptr(), buf.len() as u32);
                    if n > 1 {
                        name = String::from_utf16_lossy(&buf[..n as usize - 1]);
                    }
                }
            }
        }
    }
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: mirrors the earlier verification call to release state.
    unsafe { WinVerifyTrust(std::ptr::null_mut(), &mut action, (&raw mut data).cast()) };
    if code != 0 {
        return Err(SignatureError::Invalid {
            status: code as u32,
        });
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::FakeVerifier;

    /// A scratch directory, removed when the test ends.
    struct Dir(PathBuf);

    impl Dir {
        fn new(tag: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("VitoriaBR-nvidia-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("a scratch directory");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        /// Writes a file called `name` with no signature at all.
        fn put(&self, name: &str) {
            std::fs::write(self.0.join(name), b"x").expect("a file");
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A verifier that calls every shipped DLL NVIDIA's.
    fn nvidia_signed() -> FakeVerifier {
        FakeVerifier::new(&DLLS.map(|name| (name, SIGNER)))
    }

    #[test]
    fn eight_nvidia_signed_dlls_pass() {
        let dir = Dir::new("eight");
        for name in DLLS {
            dir.put(name);
        }
        check_with(dir.path(), &nvidia_signed()).expect("all eight are present and signed");
    }

    #[test]
    fn a_missing_dll_is_named() {
        let dir = Dir::new("missing");
        for name in DLLS.into_iter().skip(1) {
            dir.put(name);
        }
        match check_with(dir.path(), &nvidia_signed()) {
            Err(NvidiaError::MissingDll { name, .. }) => assert_eq!(name, DLLS[0]),
            other => panic!("expected a missing DLL, got {other:?}"),
        }
    }

    #[test]
    fn another_signer_is_refused() {
        let dir = Dir::new("signer");
        for name in DLLS {
            dir.put(name);
        }
        let verifier = nvidia_signed().with(DLLS[0], "Contoso Ltd");
        match check_with(dir.path(), &verifier) {
            Err(NvidiaError::WrongSigner { name, actual, .. }) => {
                assert_eq!(name, DLLS[0]);
                assert_eq!(actual, "Contoso Ltd");
            }
            other => panic!("expected a wrong signer, got {other:?}"),
        }
    }

    #[test]
    fn an_unsigned_dll_is_refused() {
        let dir = Dir::new("unsigned");
        for name in DLLS {
            dir.put(name);
        }
        // A verifier that knows only the first seven.
        let mut verifier = FakeVerifier::default();
        for name in &DLLS[..7] {
            verifier = verifier.with(name, SIGNER);
        }
        match check_with(dir.path(), &verifier) {
            Err(NvidiaError::InvalidSignature { path, .. }) => {
                assert!(path.ends_with(DLLS[7]), "{path:?}");
            }
            other => panic!("expected an invalid signature, got {other:?}"),
        }
    }

    #[test]
    fn a_microsoft_signed_agility_sdk_passes() {
        let dir = Dir::new("d3d12");
        dir.put("D3D12Core.dll");
        dir.put("d3d12SDKLayers.dll");
        let verifier = FakeVerifier::new(&[
            ("D3D12Core.dll", "Microsoft Corporation"),
            ("d3d12SDKLayers.dll", "Microsoft Windows"),
        ]);
        check_d3d12_with(dir.path(), &verifier).expect("both are Microsoft's");
    }

    #[test]
    fn a_d3d12_dll_signed_by_someone_else_is_refused() {
        let dir = Dir::new("d3d12-bad");
        dir.put("D3D12Core.dll");
        let verifier = FakeVerifier::new(&[("D3D12Core.dll", "Contoso Ltd")]);
        assert!(matches!(
            check_d3d12_with(dir.path(), &verifier),
            Err(NvidiaError::WrongSigner { .. })
        ));
    }
}
