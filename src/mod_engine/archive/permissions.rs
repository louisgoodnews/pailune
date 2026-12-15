//! Fixes the permissions of an extracted tree so the user can read and write it.

use crate::error::Result;
use std::fs;
use std::path::Path;

/// Normalises file and directory permissions in `dest` (equivalent to `u+rwX`)
/// so archives created with broken attribute bits (missing write or traversal bits)
/// can be read, walked, and cleaned up by the user.
pub fn sanitize_permissions(dest: &Path) -> Result<()> {
    sanitize_recursive(dest)
}

/// Applies the permission fixes to every entry under a folder.
fn sanitize_recursive(dir: &Path) -> Result<()> {
    ensure_user_perms(dir, true);
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return Ok(()),
    };
    for entry in entries.filter_map(std::result::Result::ok) {
        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            sanitize_recursive(&path)?;
        } else {
            ensure_user_perms(&path, false);
        }
    }
    Ok(())
}

/// Makes sure the user can read and write a path after extraction.
fn ensure_user_perms(path: &Path, is_dir: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::symlink_metadata(path) {
            let current = meta.permissions().mode();
            let current_perms = current & 0o7777;
            // Equivalent to u+rwX: directories or files with any execute bit get u+rwx (0o700);
            // other files get u+rw (0o600).
            let desired = if is_dir || (current_perms & 0o111 != 0) {
                current_perms | 0o700
            } else {
                current_perms | 0o600
            };
            if current_perms != desired {
                let _ = fs::set_permissions(path, fs::Permissions::from_mode(desired));
            }
        }
    }
    #[cfg(not(unix))]
    {
        if let Ok(meta) = fs::symlink_metadata(path) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = fs::set_permissions(path, perms);
            }
        }
    }
}
