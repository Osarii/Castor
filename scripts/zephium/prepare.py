#!/usr/bin/env python3
"""Fetch the reviewed Zephium revision and apply Quimera's native capture patch.

Never modifies an existing checkout with unrelated changes. No credentials,
profiles, dependencies or platform admission policies are copied or changed.
"""
import argparse
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

REVISION = "a99a6411a258d574bde874deec45cf1555661541"
REPOSITORY = "https://github.com/zephium-browser/Zephium.git"
ROOT = Path(__file__).resolve().parents[2]
PATCH = Path(__file__).with_name("0001-native-viewport-capture.patch")


def git(destination, *args, capture=False):
    return subprocess.run(
        ["git", "-C", str(destination), *args],
        check=True, stdout=subprocess.PIPE if capture else None,
    ).stdout


def contenido_parche(patch):
    # Los hashes de blobs cambian al renombrar; contenido, rutas y modos deben coincidir.
    return re.sub(rb"(?m)^(index )[0-9a-f]+\.\.[0-9a-f]+", rb"\1", patch)


def prepare(destination):
    destination = destination.resolve()
    if not destination.exists():
        destination.parent.mkdir(parents=True, exist_ok=True)
        temporary = Path(tempfile.mkdtemp(prefix="zephium-fetch-", dir=destination.parent))
        try:
            git(temporary, "init")
            git(temporary, "remote", "add", "origin", REPOSITORY)
            git(temporary, "fetch", "--depth=1", "origin", REVISION)
            git(temporary, "checkout", "--detach", "FETCH_HEAD")
            temporary.rename(destination)
        finally:
            if temporary.exists():
                shutil.rmtree(temporary)
    head = git(destination, "rev-parse", "HEAD", capture=True).decode().strip()
    if head != REVISION:
        raise RuntimeError("El checkout tiene otra revisión; se conserva sin cambios.")
    if git(destination, "ls-files", "--others", "--exclude-standard", capture=True):
        raise RuntimeError("Hay archivos sin seguimiento; se conserva el checkout.")
    if git(destination, "diff", "--cached", "--name-only", capture=True):
        raise RuntimeError("Hay cambios preparados; se conserva el checkout.")
    current = contenido_parche(git(destination, "diff", "--binary", capture=True))
    expected = contenido_parche(PATCH.read_bytes())
    if current == expected:
        print("Zephium: revisión y parche ya preparados.")
        return
    if current:
        raise RuntimeError("Hay cambios distintos del parche de Quimera; no se sobrescriben.")
    git(destination, "apply", "--check", str(PATCH))
    git(destination, "apply", str(PATCH))
    if contenido_parche(git(destination, "diff", "--binary", capture=True)) != expected:
        raise RuntimeError("El parche aplicado no coincide con el revisado.")
    print("Zephium preparado:", destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dest", type=Path, default=ROOT / "work" / "zephium")
    prepare(parser.parse_args().dest)
