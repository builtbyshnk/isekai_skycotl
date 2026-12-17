#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn is_process_running(process_names: &[String]) -> Result<bool, String> {
    let normalized_names = normalize_process_names(process_names);
    if normalized_names.is_empty() {
        return Ok(false);
    }

    let processes = process_list()?;
    Ok(processes
        .iter()
        .any(|process| process_matches(process, &normalized_names)))
}

fn strip_exe(name: &str) -> &str {
    name.strip_suffix(".exe").unwrap_or(name)
}

fn normalize_process_names(process_names: &[String]) -> Vec<String> {
    process_names
        .iter()
        .map(|name| name.trim().trim_matches('"').to_ascii_lowercase())
        .filter(|name| !name.is_empty())
        .collect()
}

fn process_matches(process: &str, normalized_names: &[String]) -> bool {
    let process = process
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(process)
        .to_ascii_lowercase();

    normalized_names
        .iter()
        .any(|name| process == name.as_str() || process == strip_exe(name))
}

#[cfg(target_os = "windows")]
fn process_list() -> Result<Vec<String>, String> {
    let mut command = std::process::Command::new("tasklist");
    command
        .args(["/FO", "CSV", "/NH"])
        .creation_flags(CREATE_NO_WINDOW);

    let output = command
        .output()
        .map_err(|error| format!("failed to run tasklist: {error}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout
        .lines()
        .filter_map(|line| line.split(',').next())
        .map(|name| name.trim().trim_matches('"').to_string())
        .filter(|name| !name.is_empty())
        .collect())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn process_list() -> Result<Vec<String>, String> {
    let output = std::process::Command::new("ps")
        .args(["-axo", "comm="])
        .output()
        .map_err(|error| format!("failed to run ps: {error}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout
        .lines()
        .filter_map(|line| line.rsplit('/').next())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn process_list() -> Result<Vec<String>, String> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_process_names_case_insensitively_and_without_exe() {
        let names =
            normalize_process_names(&["Sky.exe".to_string(), "Sky-Win64-Shipping.exe".to_string()]);
        assert!(process_matches("sky", &names));
        assert!(process_matches(
            "/Applications/Sky.app/Contents/MacOS/Sky",
            &names
        ));
        assert!(!process_matches("discord", &names));
    }
}
