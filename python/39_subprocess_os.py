# Materi 39: subprocess dan Manajemen Berkas
"""Menjalankan perintah eksternal dan mengelola berkas dari Python.

Demo offline (tanpa jaringan):
    python 39_subprocess_os.py
"""

from __future__ import annotations

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def jalankan(perintah: list[str], timeout: float = 10.0) -> str:
    """Jalankan perintah, kembalikan stdout, lempar RuntimeError bila gagal."""
    hasil = subprocess.run(
        perintah,
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )
    if hasil.returncode != 0:
        pesan = hasil.stderr.strip() or "tanpa pesan galat"
        raise RuntimeError(f"perintah gagal ({hasil.returncode}): {pesan}")
    return hasil.stdout.strip()


def demo_perintah() -> None:
    print("=== subprocess ===")
    print("Python :", jalankan([sys.executable, "--version"]))
    print("Halo   :", jalankan([sys.executable, "-c", "print('dari proses anak')"]))

    kode_gagal = "import sys; print('keluar', file=sys.stderr); sys.exit(3)"
    try:
        jalankan([sys.executable, "-c", kode_gagal])
    except RuntimeError as galat:
        print("Tertangkap:", galat)

    try:
        jalankan([sys.executable, "-c", "import time; time.sleep(5)"], timeout=0.5)
    except subprocess.TimeoutExpired:
        print("Tertangkap: proses melebihi batas waktu")


def demo_berkas() -> None:
    print("\n=== shutil & pathlib ===")
    with tempfile.TemporaryDirectory() as folder:
        akar = Path(folder)

        sumber = akar / "sumber"
        (sumber / "data").mkdir(parents=True)
        (sumber / "catatan.txt").write_text(
            "belajar rust dan python\n", encoding="utf-8"
        )
        (sumber / "data" / "nilai.csv").write_text("a,b\n1,2\n", encoding="utf-8")

        salinan = akar / "salinan"
        shutil.copytree(sumber, salinan)
        isi = sorted(p.relative_to(salinan).as_posix() for p in salinan.rglob("*"))
        print("copytree     :", isi)

        arsip = Path(
            shutil.make_archive(str(akar / "cadangan"), "zip", root_dir=sumber)
        )
        print("make_archive :", arsip.name, f"({arsip.stat().st_size} byte)")

        tujuan = akar / "arsip"
        tujuan.mkdir()
        shutil.move(str(arsip), tujuan / "cadangan.zip")
        print("move         :", (tujuan / "cadangan.zip").relative_to(akar).as_posix())

        shutil.rmtree(salinan)
        print("rmtree       : salinan ada?", salinan.exists())


def main() -> None:
    demo_perintah()
    demo_berkas()
    print(
        "\nTips: pakai daftar argumen (bukan string) dan hindari shell=True "
        "agar tidak rawan injeksi perintah."
    )


if __name__ == "__main__":
    main()
