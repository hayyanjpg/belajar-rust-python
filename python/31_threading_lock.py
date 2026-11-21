# Materi 31: Threading dan Lock
"""Konkurensi dasar dengan modul stdlib ``threading``.

Jalankan dengan: python 31_threading_lock.py
"""

from __future__ import annotations

import queue
import threading
import time
from concurrent.futures import ThreadPoolExecutor


class Penghitung:
    """Penghitung bersama yang dilindungi ``threading.Lock``."""

    def __init__(self) -> None:
        self.nilai = 0
        self._lock = threading.Lock()

    def tambah_tanpa_lock(self, jumlah: int) -> None:
        for _ in range(jumlah):
            # Operasi baca-ubah-tulis ini tidak atomik.
            self.nilai += 1

    def tambah_dengan_lock(self, jumlah: int) -> None:
        for _ in range(jumlah):
            with self._lock:
                self.nilai += 1


def demo_race_condition() -> None:
    print("=== RACE CONDITION ===")
    jumlah_thread = 4
    per_thread = 50_000

    tanpa_lock = Penghitung()
    threads = [
        threading.Thread(target=tanpa_lock.tambah_tanpa_lock, args=(per_thread,))
        for _ in range(jumlah_thread)
    ]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    print(f"tanpa lock : {tanpa_lock.nilai:>8,} (target {jumlah_thread * per_thread:,})")

    dengan_lock = Penghitung()
    threads = [
        threading.Thread(target=dengan_lock.tambah_dengan_lock, args=(per_thread,))
        for _ in range(jumlah_thread)
    ]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    print(f"dengan lock: {dengan_lock.nilai:>8,} (target {jumlah_thread * per_thread:,})")


def produsen(antrean: queue.Queue[int | None], jumlah: int) -> None:
    """Kirim angka ke antrean, lalu kirim penanda selesai (None)."""
    for angka in range(jumlah):
        antrean.put(angka)
    antrean.put(None)


def konsumen(antrean: queue.Queue[int | None], hasil: list[int]) -> None:
    """Ambil angka sampai penanda selesai diterima."""
    while True:
        item = antrean.get()
        if item is None:
            break
        hasil.append(item * item)
        antrean.task_done()


def demo_producer_consumer() -> None:
    print("\n=== PRODUCER-CONSUMER DENGAN queue.Queue ===")
    antrean: queue.Queue[int | None] = queue.Queue(maxsize=5)
    hasil: list[int] = []

    pembuat = threading.Thread(target=produsen, args=(antrean, 10))
    pengolah = threading.Thread(target=konsumen, args=(antrean, hasil))
    pembuat.start()
    pengolah.start()
    pembuat.join()
    pengolah.join()
    print("hasil kuadrat:", hasil)


def tugas_io(nama: str, detik: float) -> str:
    """Tugas yang menghabiskan waktu menunggu (I/O)."""
    time.sleep(detik)
    return f"{nama} selesai"


def demo_thread_pool() -> None:
    print("\n=== ThreadPoolExecutor ===")
    mulai = time.perf_counter()
    sekuensial = [tugas_io(f"tugas-{i}", 0.3) for i in range(3)]
    durasi_sekuensial = time.perf_counter() - mulai

    mulai = time.perf_counter()
    with ThreadPoolExecutor(max_workers=3) as executor:
        paralel = list(executor.map(lambda i: tugas_io(f"tugas-{i}", 0.3), range(3)))
    durasi_paralel = time.perf_counter() - mulai

    print(f"sekuensial: {durasi_sekuensial:.2f} detik -> {sekuensial}")
    print(f"paralel   : {durasi_paralel:.2f} detik -> {paralel}")


def main() -> None:
    demo_race_condition()
    demo_producer_consumer()
    demo_thread_pool()
    print("\nCatatan: GIL membuat thread cocok untuk I/O, bukan hitungan CPU berat.")


if __name__ == "__main__":
    main()
