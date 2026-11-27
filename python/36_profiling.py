# Materi 36: Profiling CPU dan Memori
"""Mengukur performa dengan ``cProfile``, ``pstats``, dan ``tracemalloc``.

Jalankan dengan: python 36_profiling.py
"""

from __future__ import annotations

import cProfile
import pstats
import time
import tracemalloc


def cari_duplikat_naif(data: list[int]) -> list[int]:
    """Versi O(n^2): membandingkan setiap pasangan."""
    duplikat: list[int] = []
    for i, nilai in enumerate(data):
        for lain in data[i + 1 :]:
            if nilai == lain and nilai not in duplikat:
                duplikat.append(nilai)
    return duplikat


def cari_duplikat_set(data: list[int]) -> list[int]:
    """Versi O(n): memakai set untuk mencatat yang sudah dilihat."""
    terlihat: set[int] = set()
    duplikat: set[int] = set()
    for nilai in data:
        if nilai in terlihat:
            duplikat.add(nilai)
        terlihat.add(nilai)
    return sorted(duplikat)


def bandingkan_waktu(data: list[int]) -> None:
    print("=== PERBANDINGAN WAKTU ===")
    for nama, fungsi in [("naif O(n^2)", cari_duplikat_naif), ("set O(n)", cari_duplikat_set)]:
        mulai = time.perf_counter()
        hasil = fungsi(data)
        durasi = time.perf_counter() - mulai
        print(f"  {nama:12} {durasi:8.4f} detik -> {len(hasil)} duplikat")


def profil_cpu(data: list[int]) -> None:
    print("\n=== cProfile (10 fungsi tersibuk) ===")
    profiler = cProfile.Profile()
    profiler.enable()
    cari_duplikat_naif(data)
    profiler.disable()
    pstats.Stats(profiler).sort_stats("cumulative").print_stats(10)


def profil_memori(data: list[int]) -> None:
    print("\n=== tracemalloc ===")
    tracemalloc.start()
    hasil = cari_duplikat_set(data)
    saat_ini, puncak = tracemalloc.get_traced_memory()
    tracemalloc.stop()
    print(f"  hasil        : {len(hasil)} duplikat")
    print(f"  memori kini  : {saat_ini / 1024:.1f} KiB")
    print(f"  memori puncak: {puncak / 1024:.1f} KiB")


def main() -> None:
    # 800 angka dengan banyak duplikat; cukup kecil agar cepat.
    data = [angka % 400 for angka in range(800)]
    bandingkan_waktu(data)
    profil_cpu(data)
    profil_memori(data)
    print(
        "\nTips: optimalkan dulu fungsi yang paling sering muncul di cProfile, "
        "lalu ukur ulang. Jangan menebak tanpa data."
    )


if __name__ == "__main__":
    main()
