use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn collect_yaml_files(dir: &Path, prefix: &str, out: &mut Vec<String>) -> std::io::Result<()> {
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
        if prefix.is_empty() && name == "recordings" {
            continue;
        }
        let rel = if prefix.is_empty() {
            name.to_string()
        } else {
            format!("{}/{}", prefix, name)
        };
        if path.is_dir() {
            collect_yaml_files(&path, &rel, out)?;
        } else if path.is_file() {
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            if ext == "yaml" || ext == "yml" {
                out.push(rel);
            }
        }
    }
    Ok(())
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

    let data_dir = manifest_dir.join("../../../../data");
    let mut yaml_files: Vec<String> = Vec::new();
    collect_yaml_files(&data_dir, "", &mut yaml_files)?;
    if yaml_files.is_empty() {
        return Err(format!("No YAML data files found under {}", data_dir.display()).into());
    }

    let mut generated = String::from("pub const EMBEDDED_DATA_YAML: &[(&str, &str)] = &[\n");
    for rel in &yaml_files {
        let manifest_rel = format!("/../../../../data/{}", rel);
        generated.push_str(&format!(
            "    ({:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?}))),\n",
            rel, manifest_rel
        ));
    }
    generated.push_str("];\n");

    fs::write(out_dir.join("embedded_data.rs"), generated)?;
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "cargo:rerun-if-changed=../../../../data")?;
    writeln!(stdout, "cargo:rerun-if-env-changed=OUR_RELEASE_VERSION")?;
    Ok(())
}
