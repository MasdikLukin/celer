"""Fetch pinned desktop runtimes into the release staging folder on macOS."""
import hashlib,subprocess
from pathlib import Path
base=Path("target/v013")
base.mkdir(parents=True,exist_ok=True)
def fetch(url,digest):
    path=base/url.split("/")[-1]
    if not path.exists():
        subprocess.run(["curl","-fLsS",url,"-o",str(path)],check=True)
    if hashlib.sha256(path.read_bytes()).hexdigest()!=digest:
        raise RuntimeError("Checksum mismatch: "+str(path))
    return path
fetch("https://github.com/electron/electron/releases/download/v45.8.3/electron-v45.8.3-linux-x64.zip","274b637d90afc70e027efac2423161769b4ccc953c3af248d0287af6e6fe5d4c")
fetch("https://github.com/electron/electron/releases/download/v45.8.3/electron-v45.8.3-win32-x64.zip","ecd177071a451c969516cc945187ea1c9dcd5c95804c852081e8d36a994c7600")
(base/"SHA").write_text("""274b637d90afc70e027efac2423161769b4ccc953c3af248d0287af6e6fe5d4c *electron-v45.8.3-linux-x64.zip
ecd177071a451c969516cc945187ea1c9dcd5c95804c852081e8d36a994c7600 *electron-v45.8.3-win32-x64.zip
""")
if not (base/'sdk-linux/ziglang/lib/std/std.zig').exists():
    path=fetch("https://files.pythonhosted.org/packages/9d/ef/494f128ea7ec3345850bbd75d2cb7b987006fb5601c37543e8fa83e5e3d4/ziglang-0.14.1-py3-none-manylinux_2_12_x86_64.manylinux2010_x86_64.musllinux_1_1_x86_64.whl","6eb9d4d759b292c83810dbee2e9e8e3fbfbf01d864e6e9811bae711fd74e1c2f")
    subprocess.run(["unzip","-oq",str(path),"-d",str(base/"sdk-linux")],check=True)
if not (base/'sdk-windows/ziglang/lib/std/std.zig').exists():
    path=fetch("https://files.pythonhosted.org/packages/9d/53/b15661c6f4442c0e1ec1223c17f7a47e5cc108cb171bbdadbc675479582d/ziglang-0.14.1-py3-none-win_amd64.whl","e4f7e089a44d5ce34181853a90cdb8456e63c6640f5d44b844a117055326c375")
    subprocess.run(["unzip","-oq",str(path),"-d",str(base/"sdk-windows")],check=True)
