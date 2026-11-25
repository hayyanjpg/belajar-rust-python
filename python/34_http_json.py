# Materi 34: HTTP Client dan JSON dengan Stdlib
"""Mengambil data HTTP memakai ``urllib.request`` lalu mem-parse JSON.

Jalankan demo offline:
    python 34_http_json.py

Ambil data dari URL sungguhan:
    python 34_http_json.py --url https://api.github.com/zen
"""

from __future__ import annotations

import argparse
import json
import urllib.error
import urllib.request

CONTOH_JSON = """
{
  "nama": "Hayyan",
  "skills": ["Python", "Rust", "SQL"],
  "aktif": true,
  "jumlah_proyek": 12
}
"""


def parse_json(teks: str) -> object:
    """Parse teks JSON dan beri pesan galat yang jelas bila tidak valid."""
    try:
        return json.loads(teks)
    except json.JSONDecodeError as galat:
        raise ValueError(f"JSON tidak valid pada baris {galat.lineno}: {galat.msg}") from galat


def ambil_json(url: str, timeout: float = 5.0) -> object:
    """GET sebuah URL dan kembalikan hasil parse JSON-nya."""
    permintaan = urllib.request.Request(
        url,
        headers={
            "User-Agent": "belajar-rust-python/1.0",
            "Accept": "application/json",
        },
    )
    with urllib.request.urlopen(permintaan, timeout=timeout) as respons:
        isi = respons.read().decode("utf-8")
        print(f"status: {respons.status} | content-type: {respons.headers.get('Content-Type')}")
    return parse_json(isi)


def main() -> None:
    parser = argparse.ArgumentParser(description="Demo HTTP client + JSON stdlib")
    parser.add_argument("--url", help="URL opsional yang mengembalikan JSON/teks")
    args = parser.parse_args()

    print("=== DEMO OFFLINE ===")
    data = parse_json(CONTOH_JSON)
    assert isinstance(data, dict)
    print("nama        :", data["nama"])
    print("skills      :", ", ".join(data["skills"]))
    print("jumlah proyek:", data["jumlah_proyek"])

    if not args.url:
        print("\nTambahkan --url <alamat> untuk mencoba request sungguhan.")
        return

    print("\n=== REQUEST SUNGGUHAN ===")
    try:
        hasil = ambil_json(args.url)
        print(json.dumps(hasil, indent=2, ensure_ascii=False)[:500])
    except urllib.error.HTTPError as galat:
        print(f"HTTP error {galat.code}: {galat.reason}")
    except urllib.error.URLError as galat:
        print(f"Gagal terhubung: {galat.reason}")
    except TimeoutError:
        print("Request melewati batas waktu.")


if __name__ == "__main__":
    main()
