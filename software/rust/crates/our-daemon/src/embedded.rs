use std::fs;
use std::path::{Path, PathBuf};

#[cfg(test)]
use our_contracts::DataBundle;

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

#[cfg(target_os = "windows")]
fn default_user_data_dir_platform() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("OpenUniversalRadio").join("data");
    }
    std::env::temp_dir().join("open-universal-radio-data")
}

#[cfg(target_os = "macos")]
fn default_user_data_dir_platform() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("OpenUniversalRadio")
            .join("data");
    }
    std::env::temp_dir().join("open-universal-radio-data")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn default_user_data_dir_platform() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("open-universal-radio").join("data");
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("open-universal-radio")
            .join("data");
    }
    std::env::temp_dir().join("open-universal-radio-data")
}

pub fn resolve_or_extract_data_dir(requested: &Path) -> anyhow::Result<PathBuf> {
    if requested.join("hardfloor.yaml").is_file() {
        return Ok(requested.to_path_buf());
    }

    let target_dir = if requested == Path::new("data") {
        default_user_data_dir_platform()
    } else {
        requested.to_path_buf()
    };

    fs::create_dir_all(&target_dir)?;
    fs::create_dir_all(target_dir.join("recordings"))?;

    for (rel, bytes) in EMBEDDED_DATA_FILES {
        let mut dest = target_dir.clone();
        for comp in rel.split('/') {
            if !comp.is_empty() {
                dest.push(comp);
            }
        }
        if !dest.exists() {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&dest, bytes)?;
        }
    }

    Ok(target_dir)
}

pub fn lookup_embedded_ui(rel_path: &str) -> Option<&'static [u8]> {
    let trimmed = rel_path.trim_start_matches('/').replace('\\', "/");
    let key = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed.as_str()
    };
    EMBEDDED_UI_FILES
        .iter()
        .find(|(path, _)| *path == key)
        .map(|(_, bytes)| *bytes)
}

pub fn has_embedded_ui() -> bool {
    lookup_embedded_ui("index.html").is_some()
}

#[cfg(test)]
mod tests {
    #[test]
    fn extracts_schema_valid_data_bundle_and_preserves_user_edits() {
        assert!(!super::EMBEDDED_DATA_FILES.is_empty());
        let temp_dir = tempfile::tempdir().expect("create tempdir");
        let target = temp_dir.path().join("our_data");

        let resolved = super::resolve_or_extract_data_dir(&target).expect("extract embedded data");
        assert_eq!(resolved, target);
        assert!(resolved.join("hardfloor.yaml").is_file());

        let bundle = super::DataBundle::load_from_dir(&resolved).expect("load extracted DataBundle");
        assert!(bundle.hardfloor.entries.len() >= 50);
        assert!(bundle.profiles.len() >= 18);
        assert!(bundle.tasks.len() >= 12);
        assert!(bundle.scenarios.len() >= 6);
        assert!(bundle.packs.len() >= 6);

        let custom_marker = "# user custom note\n";
        let cfg_path = resolved.join("config").join("default_config.yaml");
        let mut modified = super::fs::read_to_string(&cfg_path).expect("read config");
        modified.push_str(custom_marker);
        super::fs::write(&cfg_path, &modified).expect("write user edit");

        let resolved_again = super::resolve_or_extract_data_dir(&target).expect("re-resolve existing data dir");
        assert_eq!(resolved_again, target);
        let after = super::fs::read_to_string(&cfg_path).expect("re-read config");
        assert!(after.ends_with(custom_marker));

        let another_sub = temp_dir.path().join("partial_data");
        super::fs::create_dir_all(another_sub.join("config")).expect("create partial dir");
        super::fs::write(
            another_sub.join("config").join("default_config.yaml"),
            &modified,
        )
        .expect("seed user file without hardfloor");
        super::resolve_or_extract_data_dir(&another_sub).expect("extract missing files only");
        let preserved = super::fs::read_to_string(another_sub.join("config").join("default_config.yaml"))
            .expect("read preserved config");
        assert_eq!(preserved, modified);
    }
}
