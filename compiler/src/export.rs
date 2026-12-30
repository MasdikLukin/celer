// Studio packages resources after compiling the entry point. All cross targets
// use Zig's own C++ runtime and adapters built for the matching target.
use std::{env, path::PathBuf, process::Command};

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Mac,
    Windows,
    Linux,
}
impl Target {
    pub fn host() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "linux") {
            Self::Linux
        } else {
            Self::Mac
        }
    }
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "macos" => Ok(Self::Mac),
            "windows" => Ok(Self::Windows),
            "linux" => Ok(Self::Linux),
            _ => Err(format!("Unknown export target: {name}")),
        }
    }
    pub fn compiler(self) -> Result<Command, String> {
        if self == Self::Mac {
            if Self::host() != Self::Mac {
                return Err("macOS exports require the macOS SDK".into());
            }
            return Ok(Command::new("/usr/bin/clang++"));
        }
        let zig = env::var_os("CELER_ZIG")
            .map(PathBuf::from)
            .or_else(|| {
                env::current_exe()
                    .ok()?
                    .parent()
                    .map(|p| {
                        p.join(if cfg!(windows) {
                            "ziglang/zig.exe"
                        } else {
                            "ziglang/zig"
                        })
                    })
                    .filter(|p| p.is_file())
            })
            .or_else(|| option_env!("CELER_EXPORT_ZIG").map(PathBuf::from))
            .filter(|p| p.is_absolute() && p.is_file())
            .ok_or("Export SDK missing")?;
        let mut c = Command::new(zig);
        c.args([
            "c++",
            "-target",
            if self == Self::Windows {
                "x86_64-windows-gnu"
            } else {
                "x86_64-linux-gnu.2.31"
            },
            if self == Self::Windows {
                "-static"
            } else {
                "-ldl"
            },
            "-s",
        ]);
        Ok(c)
    }
    pub fn adapter(self, name: &str) -> Result<&'static [u8], String> {
        macro_rules! obj {
            ($path:literal) => {
                include_bytes!(concat!(env!("OUT_DIR"), "/", $path)) as &[u8]
            };
        }
        let bytes = match (self, name) {
            (Self::Windows, "canvas.o") => obj!("windows-canvas.o"),
            (Self::Linux, "canvas.o") => obj!("linux-canvas.o"),
            (Self::Linux, "files.o") => obj!("linux-files.o"),
            (Self::Linux, "json.o") => obj!("linux-json.o"),
            (Self::Linux, "toml.o") => obj!("linux-toml.o"),
            (Self::Windows, "files.o") => obj!("windows-files.o"),
            (Self::Windows, "json.o") => obj!("windows-json.o"),
            (Self::Windows, "toml.o") => obj!("windows-toml.o"),
            _ => return Err("Unknown export adapter".into()),
        };
        if bytes.is_empty() {
            return Err("Export SDK missing".into());
        }
        Ok(bytes)
    }
}
