use anyhow::Result;

const TARGET_PREFIX: &str = "orbiter-harness:";

#[cfg(windows)]
mod win_cred {
    use super::TARGET_PREFIX;
    use anyhow::{anyhow, Result};
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Security::Credentials::{
        CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
        CRED_TYPE_GENERIC,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn set_secret(profile_name: &str, secret: &str) -> Result<()> {
        let mut target = to_wide(&format!("{TARGET_PREFIX}{profile_name}"));
        let mut user = to_wide(profile_name);
        let mut blob = secret.as_bytes().to_vec();

        let cred = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(target.as_mut_ptr()),
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            UserName: PWSTR(user.as_mut_ptr()),
            ..Default::default()
        };

        unsafe {
            CredWriteW(&cred, 0)
                .map_err(|e| anyhow!("Windows Credential Manager CredWriteW failed: {e}"))?;
        }
        Ok(())
    }

    pub fn get_secret(profile_name: &str) -> Option<String> {
        let target = to_wide(&format!("{TARGET_PREFIX}{profile_name}"));
        let mut ptr: *mut CREDENTIALW = std::ptr::null_mut();
        unsafe {
            if CredReadW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, 0, &mut ptr).is_err()
                || ptr.is_null()
            {
                return None;
            }
            let cred = &*ptr;
            let slice = std::slice::from_raw_parts(
                cred.CredentialBlob,
                cred.CredentialBlobSize as usize,
            );
            let out = String::from_utf8(slice.to_vec()).ok();
            CredFree(ptr as *const _);
            out.filter(|s| !s.trim().is_empty())
        }
    }

    pub fn delete_secret(profile_name: &str) -> Result<()> {
        let target = to_wide(&format!("{TARGET_PREFIX}{profile_name}"));
        unsafe {
            let _ = CredDeleteW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, 0);
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod win_cred {
    use anyhow::Result;
    pub fn set_secret(_profile_name: &str, _secret: &str) -> Result<()> {
        anyhow::bail!("OS keyring on non-Windows: set API key via environment variable")
    }
    pub fn get_secret(_profile_name: &str) -> Option<String> {
        None
    }
    pub fn delete_secret(_profile_name: &str) -> Result<()> {
        Ok(())
    }
}

pub fn set_secret(profile_name: &str, secret: &str) -> Result<()> {
    win_cred::set_secret(profile_name, secret)
}

pub fn get_secret(profile_name: &str) -> Option<String> {
    win_cred::get_secret(profile_name)
}

pub fn delete_secret(profile_name: &str) -> Result<()> {
    win_cred::delete_secret(profile_name)
}

/// Resolve API key from: (1) explicit env var on profile, (2) Windows Credential Manager, (3) provider default env var.
pub fn resolve_api_key(
    profile_name: &str,
    explicit_env: Option<&str>,
    default_env: &str,
) -> Option<String> {
    if let Some(env_name) = explicit_env {
        if let Ok(val) = std::env::var(env_name) {
            if !val.trim().is_empty() {
                return Some(val);
            }
        }
    }
    if let Some(val) = get_secret(profile_name) {
        return Some(val);
    }
    if let Ok(val) = std::env::var(default_env) {
        if !val.trim().is_empty() {
            return Some(val);
        }
    }
    None
}
