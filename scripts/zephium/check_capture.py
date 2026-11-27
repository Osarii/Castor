#!/usr/bin/env python3
"""Run the actual patched PNG/thumbnail codec tests without a native WebView.

This validates image handling, not WebKit/WebView2 behavior or Quimera integration.
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path

from prepare import ROOT, prepare


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=ROOT / "work" / "zephium")
    source = parser.parse_args().source.resolve()
    prepare(source)
    module = source / "crates/zephium-engine/src/platform/preview_image.rs"
    with tempfile.TemporaryDirectory(prefix="quimera-capture-test-") as temporary:
        directory = Path(temporary)
        (directory / "Cargo.toml").write_text(
            '[package]\nname = "quimera-zephium-capture-check"\n'
            'version = "0.1.0"\nedition = "2021"\n[workspace]\n'
            '[dependencies]\nimage = { version = "=0.25.10", '
            'default-features = false, features = ["png", "jpeg"] }\n'
            '[lib]\npath = "lib.rs"\n', encoding="utf-8",
        )
        (directory / "lib.rs").write_text(
            '#![cfg(test)]\n#[path = ' + json.dumps(str(module)) + ']\nmod codec;\n',
            encoding="utf-8",
        )
        subprocess.run(["cargo", "test", "--manifest-path", str(directory / "Cargo.toml")], check=True)
