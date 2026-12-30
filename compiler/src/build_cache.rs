// Cache immutable linked programs. A cache miss or a read-only home is harmless.
// Compare the complete generated source on hit, including imported module bodies.
use super::*;
use std::hash::{Hash, Hasher};
pub fn compile(
    mut command: Command,
    input: &Path,
    exe: &Path,
    target: Target,
) -> Result<(), String> {
    let key = (|| {
        if env::var_os("CELER_NO_CACHE").is_some() {
            return None;
        }
        let mut root = PathBuf::from(env::var_os(if cfg!(windows) {
            "LOCALAPPDATA"
        } else {
            "HOME"
        })?);
        if !root.is_absolute() {
            return None;
        }
        root.push(".celer/cache/native");
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        let code = fs::read(input).ok()?;
        code.hash(&mut hash);
        (target as u8).hash(&mut hash);
        exe.extension().hash(&mut hash);
        version().hash(&mut hash);
        for path in [
            env::current_exe().ok()?,
            PathBuf::from(command.get_program()),
        ] {
            path.hash(&mut hash);
            fs::metadata(path).ok()?.modified().ok()?.hash(&mut hash);
        }
        for var in [
            "SDKROOT",
            "MACOSX_DEPLOYMENT_TARGET",
            "CPLUS_INCLUDE_PATH",
            "CPATH",
            "LIBRARY_PATH",
            "DEVELOPER_DIR",
        ] {
            env::var_os(var).hash(&mut hash)
        }
        Some((root, format!("{:016x}", hash.finish()), code))
    })();
    if let Some((root, k, code)) = &key {
        let dir = root.join(k);
        if fs::read(dir.join("source")).is_ok_and(|x| x == *code)
            && fs::copy(dir.join("binary"), exe).is_ok()
        {
            if env::var_os("CELER_CACHE_TRACE").is_some() {
                eprintln!("cache hit {k}")
            }
            return Ok(());
        }
    }
    let result = command
        .arg(input)
        .arg("-o")
        .arg(exe)
        .output()
        .map_err(|e| format!("Native compiler: {e}"))?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    if let Some((root, k, code)) = key {
        if fs::create_dir_all(&root).is_ok() {
            if let Ok(stage) = temp(&root) {
                if fs::copy(exe, stage.0.join("binary")).is_ok()
                    && fs::write(stage.0.join("source"), code).is_ok()
                {
                    let _ = fs::rename(&stage.0, root.join(k));
                }
            }
        }
    }
    Ok(())
}
pub fn bench(cmd: &mut Command) -> Result<(), String> {
    use std::{process::Stdio, time::Instant};
    let mut samples = Vec::new();
    cmd.stdin(Stdio::null()).stdout(Stdio::null());
    for i in 0..10 {
        let begin = Instant::now();
        let status = cmd.status().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(status.to_string());
        }
        if i != 0 {
            samples.push(begin.elapsed().as_secs_f64() * 1000.)
        }
    }
    samples.sort_by(f64::total_cmp);
    println!(
        "9 runs + 1 warmup (ms) · min {:.3} · median {:.3} · mean {:.3} · max {:.3}",
        samples[0],
        samples[4],
        samples.iter().sum::<f64>() / 9.,
        samples[8]
    );
    Ok(())
}

// Opt-in separate compilation for source-only modules. Reuse objects only
// when both the body and all visible type/function declarations are unchanged.
pub fn modules(link: Command, input: &Path, exe: &Path, target: Target) -> Result<(), String> {
    let source = fs::read_to_string(input).map_err(|e| e.to_string())?;
    let Some((defs, entry)) = source.split_once("// CELER_ENTRY\n") else {
        return compile(link, input, exe, target);
    };
    let mut pieces = defs.split("// CELER_UNIT ");
    let external = |s: &str| {
        s.lines()
            .map(|l| {
                if l.starts_with("static ") && l.contains(" fn") {
                    &l[7..]
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    };
    let header = external(pieces.next().unwrap());
    let mut units = std::collections::BTreeMap::new();
    for part in pieces {
        let (id, body) = part.split_once('\n').ok_or("Invalid module index")?;
        units
            .entry(id.parse::<usize>().map_err(|e| e.to_string())?)
            .or_insert_with(String::new)
            .push_str(&external(body));
    }
    units.insert(0, entry.to_owned());
    let mut linker = target.compiler()?;
    for (idx, body) in units {
        let file = input.with_file_name(format!("unit{idx}.cpp"));
        let object = file.with_extension("o");
        fs::write(&file, header.clone() + &body).map_err(|e| e.to_string())?;
        let mut cmd = target.compiler()?;
        cmd.args(["-O2", "-std=c++17", "-c"]);
        compile(cmd, &file, &object, target)?;
        linker.arg(object);
    }
    let output = linker
        .arg("-o")
        .arg(exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(())
}
