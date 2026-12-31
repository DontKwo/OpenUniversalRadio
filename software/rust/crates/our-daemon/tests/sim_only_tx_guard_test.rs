use std::fs;
use std::path::PathBuf;

fn daemon_sources() -> Vec<(String, String)> {
    let src_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    for entry in fs::read_dir(&src_dir).expect("src dir") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            out.push((name, fs::read_to_string(&path).expect("read source")));
        }
    }
    assert!(out.len() >= 5, "expected the daemon sources, found {}", out.len());
    out
}

// Backs the README statement that this version keys only the simulator.
#[test]
fn only_the_simulator_hal_is_ever_keyed() {
    for (name, text) in daemon_sources() {
        for (idx, line) in text.lines().enumerate() {
            if line.contains("set_tx_active(true)") {
                assert!(
                    line.contains("sim_hal.set_tx_active(true)"),
                    "{name}:{} keys a non-simulator HAL: {}",
                    idx + 1,
                    line.trim()
                );
            }
        }
    }
}

#[test]
fn no_daemon_path_writes_transmit_samples_to_a_hal() {
    for (name, text) in daemon_sources() {
        for (idx, line) in text.lines().enumerate() {
            assert!(!line.contains("write_tx_iq("), "{name}:{} writes TX IQ: {}", idx + 1, line.trim());
        }
    }
}
