// One compilation per file. Each case runs in a fresh process so even a
// failing runtime check cannot abort the remaining cases or leak globals.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
pub fn run(
    command: &mut Command,
    tests: &[(usize, String)],
    selected: Option<usize>,
    src: &Path,
) -> Result<(), String> {
    let mut passed = 0;
    let mut failed = 0;
    for (line, name) in tests {
        if selected.is_some_and(|n| n != *line) {
            continue;
        }
        let mut child = Command::new(command.get_program());
        for (key, val) in command.get_envs() {
            if let Some(val) = val {
                child.env(key, val);
            }
        }
        let out = child
            .arg(line.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .output()
            .map_err(|e| e.to_string())?;
        let file = src.file_name().unwrap_or_default().to_string_lossy();
        for row in String::from_utf8_lossy(&out.stderr).lines() {
            if let Some(msg) = row
                .strip_prefix("Celer: ")
                .filter(|s| s.contains(":1: E0501"))
            {
                if msg
                    .split(':')
                    .next()
                    .is_some_and(|s| s.parse::<usize>().is_ok())
                {
                    eprintln!("{file}:{msg}");
                } else {
                    eprintln!("{msg}")
                }
            } else {
                eprintln!("{row}")
            }
        }
        if out.status.success() {
            passed += 1;
            println!("PASS {name}")
        } else {
            failed += 1;
            println!("FAIL {name} ({file}:{line})")
        }
    }
    println!("{passed} passed, {failed} failed");
    if failed == 0 {
        Ok(())
    } else {
        Err("Test failure".into())
    }
}
fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let kind = item.file_type().map_err(|e| e.to_string())?;
        let path = item.path();
        let name = item.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || name.ends_with(".app") {
            continue;
        }
        if kind.is_dir()
            && !matches!(
                name.as_ref(),
                "build" | "target" | "node_modules" | "vendor"
            )
        {
            collect(&path, files)?;
        } else if kind.is_file() && name.ends_with(".cel") {
            let src = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if crate::parser::contains_tests(&src).map_err(|e| format!("{}:{e}", path.display()))? {
                files.push(path)
            }
        }
    }
    Ok(())
}
pub fn discover() -> Result<(), String> {
    let mut files = vec![];
    collect(Path::new("."), &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err("No tests found".into());
    }
    let cli = env::current_exe().map_err(|e| e.to_string())?;
    let mut failed = false;
    for file in files {
        println!("{}", file.display());
        failed |= !Command::new(&cli)
            .arg("test")
            .arg(file)
            .status()
            .map_err(|e| e.to_string())?
            .success()
    }
    if failed {
        Err("Test suite failed".into())
    } else {
        Ok(())
    }
}
