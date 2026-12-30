// Build the platform adapter once, then embed it in the portable CLI bundle.
// Programs that don't import canvas never link the adapter or frameworks.
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=compiler/src/errors.hpp");
    println!("cargo:rerun-if-changed=canvas");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    build_io(&out);
    println!("cargo:rerun-if-env-changed=CELER_ZIG");
    let zig = env::var_os("CELER_ZIG").map(PathBuf::from);
    if let Some(path) = &zig {
        assert!(path.is_absolute());
        println!("cargo:rustc-env=CELER_EXPORT_ZIG={}", path.display());
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let mut header = String::from(
        "#pragma once\n#include <string>\n#include <cstdint>\nnamespace Canvas {\nvoid finish();\n",
    );
    header += "}\n";
    header += include_str!("canvas/object.hpp");
    header += "\nnamespace Canvas {\n";
    let ty = |t: &str| match t {
        "str" => "const std::string&",
        "int" => "int64_t",
        "float" => "double",
        "bool" => "bool",
        "void" => "void",
        _ => "Handle",
    };
    let mut api = include_str!("canvas/api.txt").to_string();
    for row in include_str!("canvas/methods.txt").lines() {
        let (owners, signature) = row.split_once(' ').unwrap();
        for owner in owners.split(',') {
            api += &format!("{owner}.{signature}\n");
        }
    }
    fs::write(out.join("api.txt"), &api).unwrap();
    for row in api.lines() {
        let (name, rest) = row.split_once('(').unwrap();
        let (params, result) = rest.split_once(") ").unwrap();
        let mut args = params
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| ty(s.split_once(':').unwrap().1.split('=').next().unwrap()))
            .collect::<Vec<_>>();
        let name = if let Some((_, method)) = name.split_once('.') {
            args.insert(0, "Handle");
            format!("obj_{method}")
        } else {
            name.into()
        };
        header += &format!("{} {name}({});\n", ty(result), args.join(","));
    }
    header += "}\n";
    fs::write(out.join("canvas.hpp"), header).unwrap();
    for (platform, triple) in [
        ("windows", "x86_64-windows-gnu"),
        ("linux", "x86_64-linux-gnu.2.31"),
    ] {
        let mut jobs = vec![];
        for name in ["canvas", "files", "json", "toml"] {
            let object = out.join(format!("{platform}-{name}.o"));
            if let Some(path) = &zig {
                jobs.push(
                    Command::new(path)
                        .args(["c++", "-target", triple, "-std=c++17", "-O2", "-c", "-I"])
                        .arg(&out)
                        .arg(if name == "canvas" {
                            "canvas/opengl.cpp".into()
                        } else {
                            format!("compiler/io/{name}.cpp")
                        })
                        .arg("-o")
                        .arg(object)
                        .spawn()
                        .unwrap(),
                );
            } else {
                fs::write(object, []).unwrap();
            }
        }
        for mut job in jobs {
            assert!(job.wait().unwrap().success(), "Export SDK build failed");
        }
    }
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "macos" {
        let status = Command::new("/usr/bin/clang++")
            .args([
                "-O2",
                "-std=c++17",
                "-fobjc-arc",
                "-c",
                "canvas/macos.mm",
                "-I",
            ])
            .arg(&out)
            .arg("-o")
            .arg(out.join("canvas.o"))
            .status()
            .unwrap();
        assert!(status.success(), "Canvas build failed");
    } else {
        fs::write(out.join("canvas.o"), []).unwrap()
    }
}

// Build small adapters separately so plain file operations never pull in a parser.
fn build_io(out: &std::path::Path) {
    println!("cargo:rerun-if-changed=compiler/io");
    for file in ["runtime.hpp", "text.hpp", "collections.hpp"] {
        println!("cargo:rerun-if-changed=compiler/src/{file}");
    }
    let mut header = include_str!("compiler/io/runtime.hpp").to_string();
    let native = |ty: &str| match ty {
        "str" => "str",
        "int" => "i64",
        "bool" => "bool",
        "float" => "f64",
        "void" => "void",
        "File" => "File",
        "Json" => "Json",
        "Toml" => "Toml",
        "list[u8]" => "Bytes",
        "list[int]" => "cel_list<i64>",
        "list[str]" => "Strings",
        "list[list[str]]" => "Rows",
        _ => panic!("unknown IO type {ty}"),
    };
    for row in include_str!("compiler/io/api.txt").lines() {
        let (module, sig) = row.split_once(' ').unwrap();
        let (name, rest) = sig.split_once('(').unwrap();
        let (params, result) = rest.split_once(") ").unwrap();
        let mut args = Vec::new();
        if let Some((owner, _)) = name.split_once('.') {
            args.push(format!("const {owner}&"));
        }
        for p in params.split(',').filter(|s| !s.is_empty()) {
            let t = p.split_once(':').unwrap().1.split('=').next().unwrap();
            let ty = native(t);
            args.push(if matches!(t, "int" | "float" | "bool") {
                ty.into()
            } else {
                format!("const {ty}&")
            });
        }
        header += &format!(
            "{} {module}_{}({});\n",
            native(result),
            name.replace('.', "_"),
            args.join(",")
        );
    }
    header += "}\n";
    fs::write(out.join("io.hpp"), header).unwrap();
    for library in ["toml", "json"] {
        let license = fs::read_to_string(format!("compiler/io/vendor/LICENSE.{library}")).unwrap();
        let source=format!("__attribute__((used)) static const char license_{library}[] = R\"MIT({license})MIT\";\n");
        fs::write(out.join(format!("{library}_license.hpp")), source).unwrap();
    }
    let mut builds = vec![];
    for name in ["files", "json", "toml"] {
        builds.push(
            Command::new("/usr/bin/clang++")
                .args(["-std=c++17", "-O2", "-c", "-I"])
                .arg(out)
                .arg(format!("compiler/io/{name}.cpp"))
                .arg("-o")
                .arg(out.join(format!("{name}.o")))
                .spawn()
                .unwrap(),
        );
    }
    for mut child in builds {
        assert!(child.wait().unwrap().success(), "IO adapter build failed");
    }
}
