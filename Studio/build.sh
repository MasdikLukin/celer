#!/bin/bash
set -eu
cd "$(dirname "$0")"
out="Celer Studio.app/Contents"
mkdir -p "$out/MacOS" "$out/Resources"
mkdir -p "$out/Resources/licenses"
cp ../canvas/vendor/raylib/LICENSE "$out/Resources/licenses/LICENSE.raylib"
cp ../compiler/io/vendor/LICENSE.* "$out/Resources/licenses/"
cp -R ui "$out/Resources/"
mkdir -p "$out/Resources/docs/site"
cp -R ../docs/site/. "$out/Resources/docs/site/"
cp Reference.js "$out/Resources/docs/site/"
sed 's|</head>|<script defer src="site/Reference.js"></script></head>|' ../docs/index.html > "$out/Resources/docs/index.html"
mkdir -p "$out/Resources/templates"
cp examples/motion.cel "$out/Resources/templates/canvas.cel"
cp examples/stage3d.cel "$out/Resources/templates/scene.cel"
python3 - "$out/Resources/ui" <<'PYLANG'
import json,sys,pathlib
ui=pathlib.Path(sys.argv[1])
(ui/'catalog.js').write_text('window.translationText='+json.dumps((ui/'translations.txt').read_text())+';')
PYLANG
cat > "$out/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.celer.studio</string>
<key>CFBundleExecutable</key><string>CelerStudio</string>
<key>CFBundleName</key><string>Celer Studio</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>4</string>
<key>CFBundleShortVersionString</key><string>0.4</string>
<key>NSHighResolutionCapable</key><true/>
<key>CFBundleIconFile</key><string>Studio</string>
</dict></plist>
PLIST
sdk="$PWD/../target/export-sdk/ziglang"
if [[ -x "$sdk/zig" ]]; then
    export CELER_ZIG="$(cd "$sdk" && pwd)/zig"
    mkdir -p "$out/Resources/zig"
    ditto "$sdk/lib" "$out/Resources/zig/lib"
    cp "$sdk/LICENSE" "$out/Resources/licenses/LICENSE.zig"
    cp "$sdk/zig" "$out/MacOS/zig"
    codesign --force -s - "$out/MacOS/zig"
fi
cargo build --release --offline --manifest-path ../Cargo.toml
cp ../target/release/celer "$out/MacOS/celer"
codesign --force -s - "$out/MacOS/celer"
swiftc -O -target arm64-apple-macosx14.0 -module-cache-path /tmp/celer-swift-cache main.swift Localization.swift LaunchView.swift StudioWindow.swift Documentation.swift Runner.swift Export.swift Projects.swift -o "$out/MacOS/CelerStudio"
icons=$(mktemp -d)/Studio.iconset
mkdir "$icons"
swift -module-cache-path /tmp/celer-swift-cache icon.swift "$icons"
python3 - "$icons" "$out/Resources/Studio.icns" <<'PYICON'
import pathlib,struct,sys
def chunk(tag,data):
    return tag.encode()+struct.pack('>I',8+len(data))+data
parts=[]
for n,tag in [(16,'icp4'),(32,'icp5'),(128,'ic07'),(256,'ic08'),(512,'ic09'),(1024,'ic10')]:
    name=f'icon_{n}x{n}.png' if n<1024 else 'icon_512x512@2x.png'
    parts.append(chunk(tag,(pathlib.Path(sys.argv[1])/name).read_bytes()))
pathlib.Path(sys.argv[2]).write_bytes(chunk('icns',b''.join(parts)))
PYICON
codesign -s - --force "Celer Studio.app"
