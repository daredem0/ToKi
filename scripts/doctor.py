"""Read-only checks for the ToKi development environment. Run from the repo root."""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path


def output(*command):
    result = subprocess.run(
        command, capture_output=True, text=True, timeout=15, check=True
    )
    return result.stdout.strip() or result.stderr.strip()


def check(label, probe, *, optional=False):
    try:
        detail = probe()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        detail = (
            error.stderr if isinstance(error, subprocess.CalledProcessError) else None
        )
        message = (detail or "").strip() or str(error)
        status = "WARN" if optional else "FAIL"
        print(f"{status}  {label} — {message.splitlines()[-1]}")
        return optional
    print(f"OK    {label} — {detail}")
    return True


def assets():
    files = json.loads(output("git", "lfs", "ls-files", "--json"))["files"]
    if not files:
        raise ValueError("No LFS assets found. Check the checkout and .gitattributes.")
    missing = [
        f["name"] for f in files if not f["checkout"] or not Path(f["name"]).is_file()
    ]
    if missing:
        raise ValueError(
            f"{len(missing)} missing or pointer files, starting with {missing[0]}. Try git lfs pull."
        )
    return f"{len(files)} files checked out"


def storage():
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
    volume = next(p for p in (target, *target.parents) if p.exists())
    free = shutil.disk_usage(volume).free / 2**30
    status = f"{free:.1f} GiB free on the filesystem for {target}"
    if free < 5:
        raise ValueError(status + ". Check available space before a large build.")
    return status


def graphics():
    try:
        summary = output("vulkaninfo", "--summary")
    except subprocess.CalledProcessError as error:
        raise ValueError(
            "No usable Vulkan device. Run vulkaninfo --summary for details."
        ) from error
    devices = [
        line.split("=", 1)[1].strip()
        for line in summary.splitlines()
        if line.strip().startswith("deviceName") and "=" in line
    ]
    if not devices:
        raise ValueError("No Vulkan device reported")
    return ", ".join(devices)


def main():
    ok = sys.version_info >= (3, 10)
    print(
        f"{'OK  ' if ok else 'FAIL'}  Python {sys.version.split()[0]} (3.10+ for requirements)"
    )
    for tool in ("git", "rustc", "cargo", "rustfmt", "cargo-clippy", "just"):
        ok &= check(tool, lambda tool=tool: output(tool, "--version"))
    if sys.platform.startswith("linux"):
        ok &= check(
            "ALSA development files",
            lambda: output("pkg-config", "--modversion", "alsa"),
        )
    ok &= check("Git LFS", assets)
    check("Build space", storage, optional=True)
    check("Vulkan devices", graphics, optional=True)
    print("      Run just visual to verify rendering. Software adapters can pass.")
    for tool in ("node", "magick", "cargo-nextest"):
        check(
            tool,
            lambda tool=tool: output(tool, "--version").partition("\n")[0],
            optional=True,
        )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
