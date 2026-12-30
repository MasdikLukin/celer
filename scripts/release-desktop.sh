#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
base=$PWD/target/v012
out=$PWD/build/releases/0.1.2
mkdir -p "$out"
export COPYFILE_DISABLE=1
for platform in "$@";do
 arch=x86_64;ext=;kind=zip
 case "$platform" in
 macos) arch=arm64;;
 windows) ext=.exe;;
 linux) kind=tar.gz;;
 *) exit 1;;
 esac
 name="Celer-0.1.2-$platform-$arch"
 root=$(mktemp -d "$base/package-XXXXXXXX")
 d="$root/$name"
 mkdir -p "$d/licenses" "$d/games"
 cp LICENSE "$d/"
 cp compiler/io/vendor/LICENSE.* "$d/licenses/"
 cp canvas/vendor/raylib/LICENSE "$d/licenses/raylib.txt"
 for game in EmberTrail2D SkyRelay3D;do
  ditto "$base/games/$game-$platform" "$d/games/$game"
 done
 if [ "$platform" = macos ];then
  ditto "$PWD/Studio/Celer Studio.app" "$d/Studio/Celer Studio.app"
  ditto "$PWD/Studio/examples" "$d/Studio/examples"
  codesign --verify --strict --deep "$d/Studio/Celer Studio.app"
  cat >"$d/celer" <<'SCRIPT'
#!/bin/bash
base="$(cd "$(dirname "$0")" && pwd)/Studio/Celer Studio.app/Contents"
export CELER_ZIG="$base/MacOS/zig" ZIG_LIB_DIR="$base/Resources/zig/lib"
exec "$base/MacOS/celer" "$@"
SCRIPT
  chmod +x "$d/celer"
  "$d/celer" version
  echo 'Open Studio/Celer Studio.app on Apple Silicon macOS 14+ with Xcode Command Line Tools. The application is signed locally, without Apple notarization. Run ./celer version in Terminal.' > "$d/START.txt"
 else
  host=linux
  if [ "$platform" = windows ];then host=win32;fi
  (cd "$base";grep " \\*electron-v45.8.3-$host-x64.zip$" SHA | shasum -a 256 -c -)
  mkdir -p "$d/Studio"
  unzip -oq "$base/electron-v45.8.3-$host-x64.zip" -d "$d/Studio"
  res="$d/Studio/resources"
  python3 scripts/studio-files.py "$res"
  mkdir -p "$res/compiler"
  cp "$base/celer$ext" "$res/compiler/"
  ditto "$base/sdk-$platform/ziglang" "$res/compiler/ziglang"
  if [ "$platform" = windows ];then
   mv "$d/Studio/electron.exe" "$d/Studio/Celer Studio.exe"
   printf '%s\r\n' '@echo off' '"%~dp0Studio\resources\compiler\celer.exe" %*' >"$d/celer.cmd"
   echo 'Extract into a short writable path. Open Studio\Celer Studio.exe. Run .\celer.cmd version or Studio\resources\compiler\celer.exe version. Windows x64 preview. Unsigned.' >"$d/START.txt"
  else
   mv "$d/Studio/electron" "$d/Studio/celer-studio"
   chmod +x "$res/compiler/ziglang/zig" "$res/compiler/celer" "$d/Studio/celer-studio"
   printf '%s\n' '#!/bin/sh' 'exec "$(dirname "$0")/Studio/resources/compiler/celer" "$@"' >"$d/celer"
   chmod +x "$d/celer"
   echo 'Extract into a writable folder. Launch ./Studio/celer-studio as a regular desktop user. Run ./celer version. Requires a recent x86-64 glibc desktop with GTK, NSS, X11 or XWayland and working Chromium sandbox support.' >"$d/START.txt"
  fi
  echo 'Cross-built on macOS. Native startup on this OS has not been verified. Canvas uses OpenGL 3.3.' >>"$d/START.txt"
 fi
 echo 'F1 opens the manual. Find complete platformer projects in the manual. The games folder contains exported builds. Keep each game with its assets and src folders.' >>"$d/START.txt"
 (cd "$root"
 if [ "$kind" = zip ];then
   zip -q -1 -yr "$name.zip" "$name"
   unzip -tq "$name.zip"
 else
   tar -cf - "$name" | gzip -1 >"$name.tar.gz"
   tar -tzf "$name.tar.gz" >/dev/null
 fi
 mv "$name.$kind" "$out/"
 )
 echo "$out/$name.$kind"
done
(cd "$out";shasum -a 256 Celer-* >SHA256SUMS)
