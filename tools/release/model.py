"""The texture pack tool's learned upscalers for the release bundles (ADR 0054 §8, ADR 0089 §3): Real-ESRGAN's
published `RealESRGAN_x4plus.pth` (the quality model) and `realesr-general-x4v3.pth` (the compact one, `--fast`), both
BSD-3-Clause, each downloaded once from its GitHub release, checked by SHA-256, and put with their licence into the
bundle's `models/`; and RIFE 4.25's `flownet.pkl` (in-between frames, `--smooth`, ADR 0089 §4), MIT, from the zip its
author links (Practical-RIFE's model list, Google Drive), both the zip and the file checked by SHA-256. Called by
build_windows.py and build_unix.py.
"""
import hashlib
import io
import shutil
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RELEASES = "https://github.com/xinntao/Real-ESRGAN/releases/download"
# (file, release tag, SHA-256)
MODELS = [
    ("RealESRGAN_x4plus.pth", "v0.1.0", "4fa0d38905f75ac06eb49a7951b426670021be3018265fd191d2125df9d682f1"),
    ("realesr-general-x4v3.pth", "v0.2.5.0", "8dc7edb9ac80ccdc30c3a5dca6616509367f05fbc184ad95b731f05bece96292"),
]
CACHE = ROOT / "_local" / "models"
# RIFE 4.25 (hzwer/Practical-RIFE): (file in models/, zip URL, zip SHA-256, member, member SHA-256)
RIFE = ("rife-4.25-flownet.pkl",
        "https://drive.usercontent.google.com/download?id=1ZKjcbmt1hypiFprJPIKW0Tt0lr_2i7bg&export=download&confirm=t",
        "e63d481b7ae5d4a4e6ad7ac5b410ff78f3bf7be3b51b2e38ca8152747abde5b4",
        "train_log/flownet.pkl",
        "6615790efd627772917205db291f51cd392528a157ecbb2ecaeec3bff8eb6de2")


def fetch(name: str, tag: str, sha256: str) -> Path:
    path = CACHE / name
    if not (path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == sha256):
        CACHE.mkdir(parents=True, exist_ok=True)
        url = f"{RELEASES}/{tag}/{name}"
        print(f"+ download {url}", flush=True)
        with urllib.request.urlopen(url, timeout=300) as r:
            data = r.read()
        got = hashlib.sha256(data).hexdigest()
        if got != sha256:
            raise SystemExit(f"{name}: SHA-256 {got}, expected {sha256}")
        path.write_bytes(data)
    return path


def fetch_rife() -> Path:
    name, url, zip_sha, member, sha256 = RIFE
    path = CACHE / name
    if not (path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == sha256):
        CACHE.mkdir(parents=True, exist_ok=True)
        print(f"+ download {url}", flush=True)
        with urllib.request.urlopen(url, timeout=300) as r:
            data = r.read()
        got = hashlib.sha256(data).hexdigest()
        if got != zip_sha:
            raise SystemExit(f"RIFE zip: SHA-256 {got}, expected {zip_sha}")
        data = zipfile.ZipFile(io.BytesIO(data)).read(member)
        got = hashlib.sha256(data).hexdigest()
        if got != sha256:
            raise SystemExit(f"{member}: SHA-256 {got}, expected {sha256}")
        path.write_bytes(data)
    return path


def add_to(stage: Path) -> None:
    models = stage / "models"
    models.mkdir(exist_ok=True)
    for name, tag, sha256 in MODELS:
        shutil.copy2(fetch(name, tag, sha256), models / name)
    shutil.copy2(fetch_rife(), models / RIFE[0])
    for lic in ("LICENSE-Real-ESRGAN.txt", "LICENSE-RIFE.txt"):
        shutil.copy2(ROOT / "tools" / "release" / lic, models / lic)
