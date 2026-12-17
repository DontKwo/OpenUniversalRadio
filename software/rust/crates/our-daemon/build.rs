use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn collect_files(
    dir: &Path,
    prefix: &str,
    yaml_only: bool,
    skip_recordings: bool,
    out: &mut Vec<(String, String)>,
) -> std::io::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();

    for path in entries {
        let Some(name_os) = path.file_name() else {
            continue;
        };
        let name = name_os.to_string_lossy();
        if skip_recordings && prefix.is_empty() && name == "recordings" {
            continue;
        }
        let rel = if prefix.is_empty() {
            name.to_string()
        } else {
            format!("{}/{}", prefix, name)
        };
        if path.is_dir() {
            collect_files(&path, &rel, yaml_only, skip_recordings, out)?;
        } else if path.is_file() {
            if yaml_only {
                let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
                if ext != "yaml" && ext != "yml" {
                    continue;
                }
            }
            out.push((rel, name.to_string()));
        }
    }
    Ok(())
}

fn write_asset_table(
    buf: &mut String,
    const_name: &str,
    base_rel_to_manifest: &str,
    items: &[(String, String)],
) {
    buf.push_str(&format!(
        "pub const {}: &[(&str, &[u8])] = &[\n",
        const_name
    ));
    for (rel, _) in items {
        let manifest_rel = format!("{}/{}", base_rel_to_manifest, rel);
        buf.push_str(&format!(
            "    ({:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?}))),\n",
            rel, manifest_rel
        ));
    }
    buf.push_str("];\n");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let app_version = env::var("OUR_RELEASE_VERSION")
        .ok()
        .map(|s| s.trim().trim_start_matches(['v', 'V']).to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.3.0".to_string()));
    println!("cargo:rustc-env=OUR_APP_VERSION={}", app_version);
    println!("cargo:rerun-if-env-changed=OUR_RELEASE_VERSION");

    let data_dir = manifest_dir.join("../../../../data");
    let ui_dist_dir = manifest_dir.join("../../../ui/dist");

    let mut data_files: Vec<(String, String)> = Vec::new();
    collect_files(&data_dir, "", true, true, &mut data_files)?;
    if data_files.is_empty() {
        return Err(format!("No YAML data files found under {}", data_dir.display()).into());
    }

    let mut ui_files: Vec<(String, String)> = Vec::new();
    collect_files(&ui_dist_dir, "", false, false, &mut ui_files)?;

    let mut generated = String::new();
    write_asset_table(&mut generated, "EMBEDDED_DATA_FILES", "/../../../../data", &data_files);
    write_asset_table(&mut generated, "EMBEDDED_UI_FILES", "/../../../ui/dist", &ui_files);

    fs::write(out_dir.join("embedded_assets.rs"), generated)?;

    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "cargo:rerun-if-changed=../../../../data")?;
    writeln!(stdout, "cargo:rerun-if-changed=../../../ui/dist")?;
    writeln!(stdout, "cargo:rerun-if-changed=../../../../assets/icon.ico")?;
    for (rel, _) in &data_files {
        writeln!(stdout, "cargo:rerun-if-changed=../../../../data/{}", rel)?;
    }
    for (rel, _) in &ui_files {
        writeln!(stdout, "cargo:rerun-if-changed=../../../ui/dist/{}", rel)?;
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon_path = manifest_dir.join("../../../../assets/icon.ico");
        if icon_path.is_file() {
            let icon_norm = icon_path
                .canonicalize()
                .unwrap_or(icon_path)
                .to_string_lossy()
                .replace('\\', "/");
            let rc_path = out_dir.join("our_icon.rc");
            let res_path = out_dir.join("our_icon.res");
            let rc_body = format!("1 ICON \"{}\"\n", icon_norm.trim_start_matches("//?/"));
            if fs::write(&rc_path, rc_body).is_ok() {
                if let Ok(st) = std::process::Command::new("rc")
                    .args(["/nologo", "/fo"])
                    .arg(&res_path)
                    .arg(&rc_path)
                    .status()
                {
                    if st.success() && res_path.is_file() {
                        writeln!(
                            stdout,
                            "cargo:rustc-link-arg-bin=our-daemon={}",
                            res_path.display()
                        )?;
                    }
                }
            }
        }
    }

    Ok(())
}
