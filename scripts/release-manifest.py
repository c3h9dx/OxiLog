#!/usr/bin/env python3
"""Opis wydania latest.json, z którego program dowiaduje się o nowej wersji (add-self-update D4).

Użycie: scripts/release-manifest.py <wersja> <katalog paczek z plikami .sig> [CHANGELOG.md]

Zapisuje w katalogu paczek latest.json i notes.md (opis wydania na GitHubie). Brak paczki,
podpisu albo sekcji tej wersji w CHANGELOG.md kończy się błędem.
"""

import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

DOWNLOAD = "https://github.com/c3h9dx/OxiLog/releases/download"
# Nazwy paczek muszą być takie jak w crates/app/src/updates.rs (package_name).
PLATFORMS = {
    "macos-aarch64": ("macos-arm64.app.tar.gz", "app"),
    "linux-x86_64": ("linux-x64.AppImage", "appimage"),
    "windows-x86_64": ("windows-x64-setup.exe", "nsis"),
}


def notes(changelog, version):
    """Treść sekcji „## [wersja]” bez jej nagłówka."""
    section = re.search(rf"^## \[{re.escape(version)}\][^\n]*\n(.*?)(?=^## |\Z)", changelog, re.M | re.S)
    text = section.group(1).strip() if section else ""
    if not text:
        sys.exit(f"release-manifest: CHANGELOG.md nie ma opisu wersji {version}")
    return text


def main():
    version, directory = sys.argv[1], Path(sys.argv[2])
    default = Path(__file__).resolve().parent.parent / "CHANGELOG.md"
    changelog = Path(sys.argv[3]) if len(sys.argv) > 3 else default
    text = notes(changelog.read_text(encoding="utf-8"), version)
    platforms = {}
    for platform, (suffix, kind) in PLATFORMS.items():
        name = f"OxiLog-{version}-{suffix}"
        signature = directory / f"{name}.sig"
        for file in (directory / name, signature):
            if not file.is_file() or file.stat().st_size == 0:
                sys.exit(f"release-manifest: brak pliku {file.name}")
        platforms[platform] = {
            "url": f"{DOWNLOAD}/v{version}/{name}",
            "signature": signature.read_text(encoding="utf-8").strip(),
            "format": kind,
        }
    manifest = {
        "version": version,
        "pub_date": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "notes": text,
        "platforms": platforms,
    }
    (directory / "latest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (directory / "notes.md").write_text(text + "\n", encoding="utf-8")


main()
