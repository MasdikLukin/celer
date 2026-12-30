mod build_cache;
mod diagnostics;
mod export;
mod testing;
use export::Target;
mod math;
mod parser;
mod value;
use std::{
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};
// Cargo encodes a fourth release component as build metadata.
fn version() -> String {
    env!("CARGO_PKG_VERSION").replace('+', ".")
}

// Always encode source bytes as LLVM hex escapes, including quotes and NUL.
fn llvm(body: &[parser::Print]) -> String {
    let mut ir = String::new();
    ir.push_str(
        "declare i32 @printf(ptr, ...)\n@fmt = private constant [4 x i8] c\"%s\\0A\\00\"\n",
    );
    let mut main = String::from("define i32 @main() {\n");
    for (i, parser::Print(s)) in body.iter().enumerate() {
        write!(ir, "@s{i} = private constant [{} x i8] c\"", s.len() + 1).unwrap();
        for b in s.bytes() {
            write!(ir, "\\{b:02X}").unwrap()
        }
        ir.push_str("\\00\"\n");
        writeln!(main, "  call i32 (ptr, ...) @printf(ptr @fmt, ptr @s{i})").unwrap();
    }
    ir + &main + "  ret i32 0\n}\n"
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn temp(parent: &Path) -> Result<Temp, String> {
    #[cfg(unix)]
    use std::os::unix::fs::DirBuilderExt;
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = parent.join(format!(".celer-{}-{t}", std::process::id()));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(&dir).map_err(|e| e.to_string())?;
    Ok(Temp(dir))
}
fn run() -> Result<(), String> {
    let mut args: Vec<_> = env::args().skip(1).collect();
    let bench = args.first().is_some_and(|s| s == "bench");
    if bench {
        args[0] = "run".into();
        if args.len() == 1 {
            args.push(
                if Path::new("src/main.cel").exists() {
                    "src/main.cel"
                } else {
                    "main.cel"
                }
                .into(),
            )
        }
    }
    let usage = "celer bench [file.cel] · celer test [file.cel] [--line N]   ·   celer run|build|check|analyze <файл.cel>   ·   celer export <file.cel> macos|windows|linux   ·   celer version";
    let test_build = args.first().is_some_and(|a| a == "build-tests");
    let testing = test_build || args.first().is_some_and(|a| a == "test");
    if !test_build && testing && args.len() == 1 {
        return testing::discover();
    }
    let selected = if testing && args.get(2).is_some_and(|arg| arg == "--line") {
        let n = args
            .get(3)
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or_else(|| usage.to_string())?;
        args.drain(2..4);
        Some(n)
    } else {
        None
    };
    let export = if args.first().is_some_and(|a| a == "export") && matches!(args.len(), 3 | 6) {
        let target = Target::parse(&args.remove(2))?;
        args[0] = "build".into();
        Some(target)
    } else {
        None
    };
    match args.first().map(String::as_str) {
        Some("version" | "--version" | "-V") => {
            println!("Celer {}", version());
            return Ok(());
        }
        Some("build-tests" | "test" | "run" | "build" | "check" | "analyze")
            if args.len() == 2 || (args.len() == 5 && args[2] == "--snapshot") => {}
        None | Some("--help" | "-h") => {
            println!("{usage}");
            return Ok(());
        }
        _ => return Err(usage.into()),
    }
    let src = Path::new(&args[1]);
    if src.extension().and_then(|s| s.to_str()) != Some("cel") {
        return Err("Ожидается файл .cel".into());
    }
    let text = fs::read_to_string(src).map_err(|e| format!("{}: {e}", src.display()))?;
    let analyze = args[0] == "analyze";
    let origin = args.get(3).map(Path::new).unwrap_or(src);
    let project = parser::modules::Modules::load(origin, text, args.get(4).map(PathBuf::from))
        .map_err(|e| {
            let file = origin.file_name().unwrap_or_default().to_string_lossy();
            let local = e.strip_prefix(&format!("{file}:"));
            let text = if local.is_some() {
                fs::read_to_string(src).unwrap_or_default()
            } else {
                String::new()
            };
            let line = local
                .and_then(|m| m.split(':').next()?.parse::<usize>().ok())
                .unwrap_or(1);
            let row = text.lines().nth(line.saturating_sub(1)).unwrap_or_default();
            if analyze && local.is_none() {
                format!("1:1: E0401 · {e}")
            } else {
                diagnostics::render(&e, row, analyze)
            }
        })?;
    let offset = project.offset();
    if analyze {
        project.hints()
    }
    let body = parser::analyze(
        &project.source,
        Some(&project),
        testing,
        &|line, name, ty| {
            if analyze && line > offset {
                println!(
                    "{}\t{name}\t{}",
                    line - offset,
                    parser::modules::clean(&ty.label()).replace('@', "")
                );
            }
        },
    )
    .map_err(|e| {
        let msg = project.location(&e, analyze);
        let line = e
            .split(':')
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1);
        if analyze && line <= offset {
            return msg;
        }
        let row = project
            .source
            .lines()
            .nth(line.saturating_sub(1))
            .unwrap_or_default();
        let entry = if analyze || line <= offset {
            String::new()
        } else {
            format!("{}:", src.file_name().unwrap().to_string_lossy())
        };
        let source = project.original_line(line, row);
        let mut rendered = diagnostics::render(&format!("{entry}{msg}"), &source, analyze);
        if analyze && project.source.len() < 256000 && line > offset {
            // Limit recovery to independent statement errors. Keep the first fix intact.
            let mut lines: Vec<String> = project.source.lines().map(str::to_string).collect();
            let mut previous = line;
            for _ in 0..7 {
                let Some(row) = lines.get_mut(previous - 1) else {
                    break;
                };
                if row.trim_end().ends_with(':') || row.trim_start().starts_with("func ") {
                    break;
                }
                *row = format!("{}pass", &row[..row.len() - row.trim_start().len()]);
                let patched = lines.join("\n");
                let Err(next) = parser::analyze(&patched, Some(&project), testing, &|_, _, _| {})
                else {
                    break;
                };
                let Some(n) = next.split(':').next().and_then(|s| s.parse::<usize>().ok()) else {
                    break;
                };
                if n <= previous || n > lines.len() {
                    break;
                }
                let details =
                    diagnostics::render(&project.location(&next, true), &lines[n - 1], true);
                if let Some(header) = details.lines().next() {
                    write!(rendered, "\n@issue\t{header}").unwrap();
                }
                previous = n;
            }
        }
        rendered
    })?;
    if analyze || test_build {
        for (n, name) in &body.tests {
            if selected.is_none_or(|line| line == *n) {
                println!("@test\t{n}\t{name}")
            }
        }
    }
    if analyze {
        project.imported_help(&body.calls);
        for (line, col, target) in body.calls {
            if line > offset && target > offset {
                println!("@call\t{}\t{col}\t{}", line - offset, target - offset)
            }
        }
        for w in body.warnings {
            if w.split(':')
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .is_some_and(|n| n > offset)
            {
                println!("{}", project.location(&w, true))
            }
        }
        return Ok(());
    }
    for warning in &body.warnings {
        eprintln!("{}", project.location(warning, false))
    }
    if args[0] == "check" {
        return Ok(());
    }
    if testing
        && !body
            .tests
            .iter()
            .any(|(n, _)| selected.is_none_or(|line| line == *n))
    {
        return Err("No matching tests".into());
    }
    let build = test_build || args[0] == "build";
    let root = if build {
        env::current_dir().map_err(|e| e.to_string())?.join("build")
    } else {
        env::temp_dir()
    };
    if build {
        fs::create_dir_all(&root).map_err(|e| e.to_string())?
    }
    let stage = temp(&root)?;
    let graphics = project.canvas.is_some();
    let target = export.unwrap_or_else(Target::host);
    let cross = target != Target::Mac;
    let input = stage.0.join(if export.is_some() || cross {
        "main.cpp"
    } else {
        "main.ll"
    });
    let exe = stage.0.join(if target == Target::Windows {
        "program.exe"
    } else {
        "program"
    });
    // Even constant-only programs need a native main for foreign targets.
    let native = body.native.or_else(|| {
        (export.is_some() || cross).then(|| {
            let mut program = String::new();
            for parser::Print(line) in &body.prints {
                program.push_str("std::puts(\"");
                for byte in line.bytes() {
                    write!(program, "\\x{byte:02x}").unwrap()
                }
                program.push_str("\");\n");
            }
            program
        })
    });
    let command = if let Some(code) = native {
        // Native types have canonical spellings in the emitted translation unit.
        // Avoid pulling in string and floating point support for integer programs.

        let stdlib = project.io.keys().any(|k| parser::modules::standard(k));
        let io = project.io.keys().any(|k| !parser::modules::standard(k));
        let regex = u8::from(project.io.contains_key("std.regex"));
        let extra = if stdlib {
            include_str!("standard.hpp")
        } else {
            ""
        };
        let math_header = if code.contains("cel_nm::") || body.globals.contains("cel_nm::") {
            include_str!("native_math.hpp")
        } else {
            ""
        };
        let collections = stdlib
            || io
            || code.contains("cel_")
            || body
                .globals
                .match_indices("cel_")
                .any(|(i, _)| !body.globals[i..].starts_with("cel_failure"));
        let tables = u8::from(
            [&code, &body.globals]
                .iter()
                .any(|s| s.contains("cel_dict<") || s.contains("cel_set<")),
        );
        let text = u8::from(
            graphics || collections || code.contains("str") || body.globals.contains("str"),
        );
        let real = u8::from(
            !math_header.is_empty()
                || stdlib
                || graphics
                || io
                || [&code, &body.globals]
                    .iter()
                    .any(|s| s.contains("f32") || s.contains("f64")),
        );
        let mut cmd = target.compiler()?;
        cmd.args(["-std=c++17", "-O2"]);
        let (header, finish) = if graphics {
            let adapter = stage.0.join("canvas.o");
            if cross {
                fs::write(&adapter, target.adapter("canvas.o")?).map_err(|e| e.to_string())?;
                let lib = stage.0.join("libraylib.a");
                let bytes: &[u8] = if target == Target::Windows {
                    include_bytes!("../../canvas/vendor/raylib/windows.a")
                } else {
                    include_bytes!("../../canvas/vendor/raylib/linux.a")
                };
                fs::write(&lib, bytes).map_err(|e| e.to_string())?;
                cmd.arg(&adapter).arg(lib);
                if target == Target::Windows {
                    cmd.args(["-lwinmm", "-lgdi32", "-lopengl32", "-luser32", "-lshell32"]);
                }
            } else {
                fs::write(
                    &adapter,
                    include_bytes!(concat!(env!("OUT_DIR"), "/canvas.o")),
                )
                .map_err(|e| e.to_string())?;
                cmd.arg(adapter).args([
                    "-framework",
                    "Cocoa",
                    "-framework",
                    "Metal",
                    "-framework",
                    "QuartzCore",
                    "-framework",
                    "MetalKit",
                    "-framework",
                    "AVFoundation",
                ]);
            }
            (
                include_str!(concat!(env!("OUT_DIR"), "/canvas.hpp")),
                "Canvas::finish();",
            )
        } else {
            ("", "")
        };
        let mut io_header = "";
        let begin = "try {";
        let end = r#"} catch(const cel_failure& e){std::fprintf(stderr,"Celer: %s%s\n",e.what(),e.trace.c_str());return 1;}catch(const std::exception& e){std::fprintf(stderr,"Celer: %s\n",e.what());return 1;}"#;
        let runtime = include_str!("runtime.hpp")
            .replace("#include \"errors.hpp\"", include_str!("errors.hpp"));
        let express = if [&code, &body.globals].iter().any(|s| s.contains("cel_ex_")) {
            include_str!("express.hpp")
                .replace("#include \"unicode.inc\"", include_str!("unicode.inc"))
        } else {
            String::new()
        };
        let safety = if [&code, &body.globals].iter().any(|s| {
            [
                "cel_maybe",
                "cel_parse",
                "cel_result",
                "cel_error",
                "cel_null",
                "cel_guard",
                "cel_catch",
                "cel_attempt",
            ]
            .iter()
            .any(|k| s.contains(k))
        }) {
            include_str!("safety.hpp")
        } else {
            ""
        };
        if io {
            let mut link = |name: &str, bytes: &[u8]| -> Result<(), String> {
                let object = stage.0.join(name);
                let bytes = if cross { target.adapter(name)? } else { bytes };
                fs::write(&object, bytes).map_err(|e| e.to_string())?;
                cmd.arg(object);
                Ok(())
            };
            link(
                "files.o",
                include_bytes!(concat!(env!("OUT_DIR"), "/files.o")),
            )?;
            if project.io.contains_key("std.json") {
                link(
                    "json.o",
                    include_bytes!(concat!(env!("OUT_DIR"), "/json.o")),
                )?;
            }
            if project.io.contains_key("std.toml") {
                link(
                    "toml.o",
                    include_bytes!(concat!(env!("OUT_DIR"), "/toml.o")),
                )?;
            }
            if !cross && cfg!(target_os = "macos") {
                cmd.arg("-Wl,-dead_strip");
            }
            io_header = include_str!(concat!(env!("OUT_DIR"), "/io.hpp"));
        }
        let (startup, init) = if export.is_some() {
            if graphics {
                cmd.arg("-DCELER_APP");
            }
            (include_str!("export.hpp"), "export_init();")
        } else {
            ("", "")
        };
        if !cross {
            cmd.args(["-x", "c++"]);
        }
        let params = if testing { "int argc,char** argv" } else { "" };
        let file = format!(
            "#include <string>\n#define CELER_TABLES {tables}\n#define CELER_TEXT {text}\n#define CELER_REAL {real}\n{}\n{}\n{}\n{math_header}\n{safety}\n{express}\n#include <optional>\n#define CELER_REGEX {regex}\n{extra}\n{header}\n{io_header}\n{}\n{startup}\nint main({params}){{{begin}{init}\n{}\n{finish}\n{end}}}",
            runtime,include_str!("text.hpp"),
            if collections {include_str!("collections.hpp")} else {""},
            body.globals,
            code
        );
        fs::write(&input, file).map_err(|e| e.to_string())?;
        cmd
    } else {
        fs::write(&input, llvm(&body.prints)).map_err(|e| e.to_string())?;
        let mut cmd = Command::new("/usr/bin/clang");
        cmd.args(["-x", "ir", "-Wno-override-module", "-O2"]);
        cmd
    };
    if env::var_os("CELER_INCREMENTAL").is_some()
        && !graphics
        && project.io.is_empty()
        && !testing
        && export.is_none()
        && project.offset() > 0
        && !body.globals.contains("static bool ready")
    {
        build_cache::modules(command, &input, &exe, target)?;
    } else {
        build_cache::compile(command, &input, &exe, target)?;
    }
    if build {
        let mut filename = src.file_stem().unwrap().to_owned();
        if target == Target::Windows {
            filename.push(".exe");
        }
        let out = if let Some(target) = export {
            let folder = root.join(match target {
                Target::Mac => "macos",
                Target::Windows => "windows",
                Target::Linux => "linux",
            });
            fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            if graphics {
                println!("@canvas");
            }
            folder.join(filename)
        } else {
            root.join(filename)
        };
        fs::rename(exe, &out).map_err(|e| e.to_string())?;
        println!("{}", out.display());
    } else {
        let mut run = Command::new(exe);
        if project.canvas.is_some() || !project.io.is_empty() {
            run.env(
                "CELER_ASSETS",
                origin
                    .canonicalize()
                    .map_err(|e| e.to_string())?
                    .parent()
                    .unwrap(),
            );
        }
        if testing {
            return testing::run(&mut run, &body.tests, selected, src);
        }
        if bench {
            return build_cache::bench(&mut run);
        }
        let status = run.status().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(status.to_string());
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
