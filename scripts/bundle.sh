#!/bin/sh
set -eu
cd -P "$(dirname "$0")/.."

exec /usr/bin/python3 - "$@" <<'PY'
import argparse
import ctypes
import json
import os
import plistlib
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

parser = argparse.ArgumentParser(prog="bundle.sh", description="Build and sign the macOS app.")
parser.add_argument("--dmg", action="store_true", help="also create a compressed installer disk image")
args = parser.parse_args()

manifest = Path("Cargo.toml").resolve()
metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]))
package = next(p for p in metadata["packages"] if Path(p["manifest_path"]) == manifest)
macos = (package.get("metadata") or {}).get("macos", {})
name, bundle_id = macos.get("display-name"), macos.get("bundle-id")
if not isinstance(name, str) or not name.strip() or name.startswith(".") or re.search(r"[/\x00-\x1f:]", name):
    raise SystemExit("Invalid package.metadata.macos.display-name (expected a visible filename).")
if not isinstance(bundle_id, str) or not re.fullmatch(r"[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+", bundle_id):
    raise SystemExit("Invalid package.metadata.macos.bundle-id (expected e.g. com.example.MyApp).")

binary_name = package["name"]
build = subprocess.check_output(["cargo", "build", "--locked", "--release", "--bin", binary_name,
                                 "--message-format=json-render-diagnostics"], text=True)
binary = next(m["executable"] for m in map(json.loads, build.splitlines())
              if m.get("package_id") == package["id"] and m.get("executable")
              and m["target"]["name"] == binary_name)

output = Path(metadata["target_directory"]) / "bundle"
if output.is_symlink():
    raise SystemExit(f"Refusing to write through a bundle output symlink: {output}")
output.mkdir(parents=True, exist_ok=True)
destination = output / (name + ".app")
icon_source = Path("desktop/assets/TankWar.svg")
icon_file = icon_source.with_suffix(".icns").name
version = re.match(r"\d+\.\d+\.\d+", package["version"]).group()
info = dict(CFBundlePackageType="APPL", CFBundleInfoDictionaryVersion="6.0",
            CFBundleName=name, CFBundleDisplayName=name, CFBundleIdentifier=bundle_id,
            CFBundleExecutable=binary_name, CFBundleShortVersionString=version,
            CFBundleVersion=version, CFBundleIconFile=icon_file, MacOSAppFrameGenerated=True)

with tempfile.TemporaryDirectory(dir=output) as staging:
    payload = Path(staging) / "payload"
    payload.mkdir()
    app = payload / destination.name
    if args.dmg:
        architectures = subprocess.check_output(["lipo", "-archs", binary], text=True).split()
        image = output / f"{name}-{package['version']}-macOS-{'-'.join(architectures)}.dmg"
        if os.path.lexists(image):
            raise SystemExit(f"Disk image already exists: {image}")
    contents = app / "Contents"
    (contents / "MacOS").mkdir(parents=True)
    resources = contents / "Resources"
    resources.mkdir()
    iconset = Path(staging) / "TankWar.iconset"
    iconset.mkdir()
    for size in (16, 32, 128, 256, 512):
        source = icon_source.with_name("TankWar-small.svg") if size == 16 else icon_source
        for scale, suffix in ((1, ""), (2, "@2x")):
            pixels = str(size * scale)
            png = iconset / f"icon_{size}x{size}{suffix}.png"
            subprocess.run(["sips", "-s", "format", "png", "-z", pixels, pixels, source,
                            "--out", png], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["iconutil", "-c", "icns", iconset, "-o", resources / icon_file], check=True)
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    shutil.copy2(binary, contents / "MacOS" / binary_name)
    subprocess.run(["codesign", "--force", "--sign", "-", str(app)], check=True)
    subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)

    if args.dmg:
        (payload / "Applications").symlink_to("/Applications")
        staged_image = Path(staging) / "installer.dmg"
        subprocess.run(["hdiutil", "create", "-quiet", "-fs", "HFS+", "-format", "UDZO",
                        "-volname", name, "-srcfolder", str(payload), str(staged_image)], check=True)
        subprocess.run(["hdiutil", "verify", "-quiet", str(staged_image)], check=True)

    # Publish a complete signed bundle, atomically swapping only our previous product.
    flag = 4  # RENAME_EXCL
    if os.path.lexists(destination):
        previous = destination / "Contents" / "Info.plist"
        if destination.is_symlink() or not previous.is_file():
            raise SystemExit(f"Existing output is not a generated app: {destination}")
        old = plistlib.loads(previous.read_bytes())
        expected = {"Contents", "Contents/Info.plist", "Contents/MacOS",
                    "Contents/MacOS/" + str(old.get("CFBundleExecutable")),
                    "Contents/_CodeSignature", "Contents/_CodeSignature/CodeResources"}
        if old.get("CFBundleIconFile") == icon_file:
            expected.update({"Contents/Resources", "Contents/Resources/" + icon_file})
        files = list(destination.rglob("*"))
        if (old.get("MacOSAppFrameGenerated") is not True or any(p.is_symlink() for p in files)
                or {str(p.relative_to(destination)) for p in files} != expected):
            raise SystemExit(f"Existing output contains unrecognized files: {destination}")
        subprocess.run(["codesign", "--verify", "--strict", str(destination)], check=True)
        flag = 2  # RENAME_SWAP
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.renamex_np(os.fsencode(app), os.fsencode(destination), flag):
        raise OSError(ctypes.get_errno(), "Could not publish bundle", str(destination))
    if args.dmg:
        # A hard link publishes the finished image atomically and rejects filename collisions.
        os.link(staged_image, image)
print(destination)
if args.dmg:
    print(image)
PY
