import subprocess
from pathlib import Path

base_address = 0x80400000
step = 0x20000

linker = Path("src/linker.ld")
original = linker.read_text(encoding="utf-8")

apps = sorted(p.stem for p in Path("src/bin").glob("*.rs"))

if len(apps) != 3:
    raise RuntimeError(
        f"Expected exactly 3 applications, found {len(apps)}: {apps}"
    )

if "0x80400000" not in original:
    raise RuntimeError("Cannot find BASE_ADDRESS in linker.ld")

for app_id, app in enumerate(apps):
    address = base_address + step * app_id

    modified = original.replace(
        "0x80400000",
        hex(address)
    )

    try:
        linker.write_text(modified, encoding="utf-8")

        print(
            f"[build.py] application {app} "
            f"start with address {hex(address)}"
        )

        subprocess.run(
            ["cargo", "build", "--bin", app, "--release"],
            check=True
        )

    finally:
        linker.write_text(original, encoding="utf-8")

print("[build.py] All applications built successfully.")
