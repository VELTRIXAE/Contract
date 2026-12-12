"""Record the exact raw WASM artifacts produced by the locked contract build."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "wasm32v1-none"
RELEASE = ROOT / "target" / TARGET / "release"
WASM_HEADER = b"\x00asm\x01\x00\x00\x00"
ARTIFACTS = ("veltrixae_amm.wasm", "veltrixae_testnet_aggregator.wasm")


def artifact_record(path: Path) -> dict:
    data = path.read_bytes()
    if len(data) <= len(WASM_HEADER) or not data.startswith(WASM_HEADER):
        raise ValueError(f"{path.name} is not a WASM v1 artifact")
    return {
        "file": path.name,
        "sizeBytes": len(data),
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def main() -> None:
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    compiler = subprocess.check_output(["rustc", "--version", "--verbose"], cwd=ROOT, text=True)
    version, *details = compiler.splitlines()
    compiler_details = dict(line.split(": ", 1) for line in details if ": " in line)
    manifest = {
        "schemaVersion": 1,
        "sourceCommit": commit,
        "toolchain": version,
        "buildHost": compiler_details["host"],
        "target": TARGET,
        "lockfileSha256": hashlib.sha256((ROOT / "Cargo.lock").read_bytes()).hexdigest(),
        "artifacts": [artifact_record(RELEASE / name) for name in ARTIFACTS],
    }
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
