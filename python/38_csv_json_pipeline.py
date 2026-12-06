# Materi 38: Pipeline CSV ke JSON
"""ETL mini memakai stdlib: baca CSV, validasi, agregasi, tulis JSON.

Jalankan demo dengan data bawaan:
    python 38_csv_json_pipeline.py

Pakai berkas sendiri:
    python 38_csv_json_pipeline.py --csv penjualan.csv --json ringkasan.json
"""

from __future__ import annotations

import argparse
import csv
import io
import json
import tempfile
from dataclasses import asdict, dataclass
from pathlib import Path

KOLOM_WAJIB = ("tanggal", "produk", "kategori", "jumlah", "harga_satuan")


@dataclass(frozen=True)
class BarisPenjualan:
    tanggal: str
    produk: str
    kategori: str
    jumlah: int
    harga_satuan: int

    @property
    def total(self) -> int:
        """Total rupiah untuk satu baris."""
        return self.jumlah * self.harga_satuan


@dataclass(frozen=True)
class RingkasanKategori:
    kategori: str
    transaksi: int
    unit: int
    pendapatan: int


CONTOH_CSV = """tanggal,produk,kategori,jumlah,harga_satuan
2026-12-01,Kopi Arabika,minuman,2,25000
2026-12-01,Roti Gandum,makanan,3,12000
2026-12-02,Teh Melati,minuman,1,8000
2026-12-02,Nasi Goreng,makanan,2,20000
2026-12-03,Kopi Arabika,minuman,4,25000
2026-12-03,Salah Input,makanan,abc,9000
2026-12-04,Air Mineral,minuman,6,4000
"""


def _ambil(baris: dict[str, str | None], kunci: str) -> str:
    return (baris.get(kunci) or "").strip()


def baca_csv(teks: str) -> tuple[list[BarisPenjualan], list[str]]:
    """Ubah teks CSV menjadi baris valid dan daftar pesan galat."""
    valid: list[BarisPenjualan] = []
    galat: list[str] = []

    pembaca = csv.DictReader(io.StringIO(teks))
    if pembaca.fieldnames is None:
        return valid, ["CSV kosong atau tanpa header"]

    hilang = [kolom for kolom in KOLOM_WAJIB if kolom not in pembaca.fieldnames]
    if hilang:
        return valid, [f"Kolom wajib tidak ada: {', '.join(hilang)}"]

    for nomor, baris in enumerate(pembaca, start=2):
        try:
            jumlah = int(_ambil(baris, "jumlah"))
            harga = int(_ambil(baris, "harga_satuan"))
        except ValueError:
            galat.append(f"baris {nomor}: jumlah/harga bukan angka")
            continue
        if jumlah <= 0 or harga < 0:
            galat.append(f"baris {nomor}: jumlah harus > 0 dan harga >= 0")
            continue
        valid.append(
            BarisPenjualan(
                tanggal=_ambil(baris, "tanggal"),
                produk=_ambil(baris, "produk"),
                kategori=_ambil(baris, "kategori"),
                jumlah=jumlah,
                harga_satuan=harga,
            )
        )
    return valid, galat


def ringkas_per_kategori(baris: list[BarisPenjualan]) -> list[RingkasanKategori]:
    """Kelompokkan transaksi per kategori, urut dari pendapatan terbesar."""
    kumpulan: dict[str, RingkasanKategori] = {}
    for item in baris:
        lama = kumpulan.get(item.kategori)
        if lama is None:
            kumpulan[item.kategori] = RingkasanKategori(
                kategori=item.kategori,
                transaksi=1,
                unit=item.jumlah,
                pendapatan=item.total,
            )
        else:
            kumpulan[item.kategori] = RingkasanKategori(
                kategori=lama.kategori,
                transaksi=lama.transaksi + 1,
                unit=lama.unit + item.jumlah,
                pendapatan=lama.pendapatan + item.total,
            )
    return sorted(kumpulan.values(), key=lambda r: r.pendapatan, reverse=True)


def ke_json(ringkasan: list[RingkasanKategori], galat: list[str]) -> str:
    data = {
        "total_pendapatan": sum(r.pendapatan for r in ringkasan),
        "kategori": [asdict(r) for r in ringkasan],
        "galat": galat,
    }
    return json.dumps(data, indent=2, ensure_ascii=False)


def main() -> None:
    parser = argparse.ArgumentParser(description="Pipeline CSV -> JSON")
    parser.add_argument("--csv", type=Path, help="berkas CSV masukan")
    parser.add_argument("--json", type=Path, help="berkas JSON keluaran")
    args = parser.parse_args()

    teks = args.csv.read_text(encoding="utf-8") if args.csv else CONTOH_CSV
    baris, galat = baca_csv(teks)
    ringkasan = ringkas_per_kategori(baris)
    keluaran = ke_json(ringkasan, galat)

    print(f"Baris valid: {len(baris)} | galat: {len(galat)}")
    for r in ringkasan:
        print(
            f"  {r.kategori:10} {r.transaksi} transaksi | "
            f"{r.unit} unit | Rp{r.pendapatan:,}"
        )

    tujuan = args.json or (Path(tempfile.gettempdir()) / "ringkasan_penjualan.json")
    tujuan.parent.mkdir(parents=True, exist_ok=True)
    tujuan.write_text(keluaran, encoding="utf-8")
    print(f"JSON ditulis ke: {tujuan}")


if __name__ == "__main__":
    main()
