"""Compatibility entry point; the release's Rust server implements the probe."""

import os
from pathlib import Path

binary = Path(__file__).resolve().with_name("portfolio-ssh-server")
os.execv(binary, [str(binary), "--check"])
