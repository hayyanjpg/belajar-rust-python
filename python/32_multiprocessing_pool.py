# Materi 32: Multiprocessing dengan ProcessPoolExecutor
"""Menjalankan pekerjaan CPU-bound di beberapa proses paralel.

Jalankan dengan: python 32_multiprocessing_pool.py
"""

from __future__ import annotations

import os
import time
from concurrent.futures import ProcessPoolExecutor


def hitung_prima(batas: int) -> int:
    """Hitung jumlah bilangan prima <= batas memakai sieve of Eratosthenes."""
    if batas < 2:
        return 0

    saringan = bytearray([1]) * (batas + 1)
    saringan[0:2] = b"\x00\x00"

    for angka in range(2, int(batas**0.5) + 1):
        if saringan[angka]:
            mulai = angka * angka
            jumlah = ((batas - mulai) // angka) + 1
            saringan[mulai : batas + 1 : angka] = b"\x00" * jumlah

    return sum(saringan)


def jalankan_sekuensial(batas: list[int]) -> tuple[list[int], float]:
    mulai = time.perf_counter()
    hasil = [hitung_prima(nilai) for nilai in batas]
    return hasil, time.perf_counter() - mulai


def jalankan_paralel(batas: list[int]) -> tuple[list[int], float]:
    mulai = time.perf_counter()
    with ProcessPoolExecutor(max_workers=min(len(batas), os.cpu_count() or 1)) as executor:
        hasil = list(executor.map(hitung_prima, batas, chunksize=1))
    return hasil, time.perf_counter() - mulai


def main() -> None:
    batas = [120_000, 130_000, 140_000, 150_000]
    print(f"CPU logis terdeteksi: {os.cpu_count()}")
    print(f"Beban kerja: hitung prima sampai {batas}")

    hasil_sekuensial, durasi_sekuensial = jalankan_sekuensial(batas)
    hasil_paralel, durasi_paralel = jalankan_paralel(batas)

    print(f"\nsekuensial: {durasi_sekuensial:.2f} detik -> {hasil_sekuensial}")
    print(f"paralel   : {durasi_paralel:.2f} detik -> {hasil_paralel}")
    print(f"hasil sama: {hasil_sekuensial == hasil_paralel}")

    if durasi_paralel > 0:
        print(f"percepatan: {durasi_sekuensial / durasi_paralel:.2f}x")

    print(
        "\nCatatan: proses punya memori terpisah, jadi fungsi dan argumen harus "
        "picklable. Selalu bungkus entry point dengan if __name__ == '__main__' "
        "agar aman di Windows (spawn)."
    )


if __name__ == "__main__":
    main()
