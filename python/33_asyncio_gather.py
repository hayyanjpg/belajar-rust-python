# Materi 33: Asyncio Lanjutan
"""``gather``, ``as_completed``, ``wait_for``, dan ``TaskGroup``.

Jalankan dengan: python 33_asyncio_gather.py
"""

from __future__ import annotations

import asyncio
import time


async def ambil_data(nama: str, detik: float) -> str:
    """Simulasi operasi I/O yang memakan waktu."""
    await asyncio.sleep(detik)
    return f"{nama} ({detik:.1f}s)"


async def demo_gather() -> None:
    print("=== asyncio.gather: tunggu semua selesai ===")
    mulai = time.perf_counter()
    hasil = await asyncio.gather(
        ambil_data("profil", 0.6),
        ambil_data("transaksi", 0.4),
        ambil_data("notifikasi", 0.2),
    )
    durasi = time.perf_counter() - mulai
    for item in hasil:
        print(f"  - {item}")
    print(f"total: {durasi:.2f} detik (berjalan bersamaan)")


async def demo_as_completed() -> None:
    print("\n=== asyncio.as_completed: proses sesuai urutan selesai ===")
    tugas = [ambil_data(f"tugas-{i}", detik) for i, detik in enumerate([0.5, 0.2, 0.8], start=1)]
    for selesai in asyncio.as_completed(tugas):
        print(f"  selesai: {await selesai}")


async def demo_timeout() -> None:
    print("\n=== asyncio.wait_for: batas waktu ===")
    try:
        await asyncio.wait_for(ambil_data("permintaan-lambat", 2.0), timeout=0.5)
    except TimeoutError:
        print("  timeout: tugas dibatalkan otomatis")


async def demo_task_group() -> None:
    print("\n=== asyncio.TaskGroup (Python 3.11+) ===")
    async with asyncio.TaskGroup() as grup:
        tugas = [grup.create_task(ambil_data(f"grup-{i}", 0.1 * i)) for i in range(1, 4)]

    for tugas_selesai in tugas:
        print(f"  - {tugas_selesai.result()}")


async def main() -> None:
    await demo_gather()
    await demo_as_completed()
    await demo_timeout()
    await demo_task_group()
    print("\nCatatan: satu event loop cukup untuk ribuan koneksi I/O.")


if __name__ == "__main__":
    asyncio.run(main())
