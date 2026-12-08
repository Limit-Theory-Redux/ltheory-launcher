//! The game's settings file, `user.ini`, as the launcher reads, edits and resets it. The game reads
//! it at start and writes it with its current settings when they change; a missing file means the
//! game's defaults. Every change made here keeps the previous file as `user_backup.ini`, the backup
//! the game itself keeps.

use std::{
    io::Write,
    path::{Path, PathBuf},
};

/// The largest `user.ini` the launcher opens in its editor.
const MAX_CONFIG_BYTES: u64 = 1024 * 1024;

/// The backup next to `config_path`.
pub fn backup_path(config_path: &Path) -> PathBuf {
    config_path.with_file_name("user_backup.ini")
}

/// The file's text, or `None` when there is no file yet.
pub fn read(config_path: &Path) -> Result<Option<String>, String> {
    let metadata = match std::fs::metadata(config_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not read the game config: {error}")),
    };
    if metadata.len() > MAX_CONFIG_BYTES {
        return Err("The game config is too large to edit in the launcher".to_string());
    }
    std::fs::read_to_string(config_path)
        .map(Some)
        .map_err(|error| format!("Could not read the game config: {error}"))
}

/// Replaces the file with `contents`: the previous file becomes the backup, and the new one is
/// written next to it first and then moved into place, so a failed write leaves the old file.
pub fn write(config_path: &Path, contents: &str) -> Result<(), String> {
    if contents.len() as u64 > MAX_CONFIG_BYTES {
        return Err("The game config is too large".to_string());
    }
    let folder = config_path
        .parent()
        .ok_or_else(|| "The game config has no folder".to_string())?;
    std::fs::create_dir_all(folder)
        .map_err(|error| format!("Could not create the game's data folder: {error}"))?;
    let mut staged = tempfile::Builder::new()
        .prefix(".user-ini-")
        .tempfile_in(folder)
        .map_err(|error| format!("Could not save the game config: {error}"))?;
    staged
        .write_all(contents.as_bytes())
        .and_then(|()| staged.as_file().sync_all())
        .map_err(|error| format!("Could not save the game config: {error}"))?;
    if config_path.exists() {
        std::fs::copy(config_path, backup_path(config_path))
            .map_err(|error| format!("Could not back up the game config: {error}"))?;
    }
    staged
        .persist(config_path)
        .map_err(|error| format!("Could not save the game config: {}", error.error))?;
    Ok(())
}

/// Moves the file to the backup, so the game starts from its defaults. `false` when there was no
/// file to reset.
pub fn reset(config_path: &Path) -> Result<bool, String> {
    if !config_path.exists() {
        return Ok(false);
    }
    std::fs::rename(config_path, backup_path(config_path))
        .map_err(|error| format!("Could not reset the game config: {error}"))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_and_resets_keep_the_previous_file_as_backup() {
        let folder = tempfile::tempdir().unwrap();
        let config = folder.path().join("data").join("user.ini");
        assert_eq!(read(&config).unwrap(), None);
        assert!(!reset(&config).unwrap());

        write(&config, "[graphics]\nvsync=true\n").unwrap();
        assert_eq!(
            read(&config).unwrap().as_deref(),
            Some("[graphics]\nvsync=true\n")
        );
        assert!(!backup_path(&config).exists());

        write(&config, "[graphics]\nvsync=false\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(backup_path(&config)).unwrap(),
            "[graphics]\nvsync=true\n"
        );

        assert!(reset(&config).unwrap());
        assert_eq!(read(&config).unwrap(), None);
        assert_eq!(
            std::fs::read_to_string(backup_path(&config)).unwrap(),
            "[graphics]\nvsync=false\n"
        );
        // Nothing but the file and its backup is left in the folder.
        assert_eq!(
            std::fs::read_dir(config.parent().unwrap()).unwrap().count(),
            1
        );
    }

    #[test]
    fn refuses_files_too_large_to_edit() {
        let folder = tempfile::tempdir().unwrap();
        let config = folder.path().join("user.ini");
        std::fs::write(&config, vec![b'x'; MAX_CONFIG_BYTES as usize + 1]).unwrap();
        assert!(read(&config).is_err());
        assert!(write(&config, &"x".repeat(MAX_CONFIG_BYTES as usize + 1)).is_err());
    }
}
