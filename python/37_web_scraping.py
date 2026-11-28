# Materi 37: Web Scraping dengan html.parser
"""Ekstrak judul dan tautan dari HTML memakai stdlib (tanpa dependensi).

Jalankan demo offline:
    python 37_web_scraping.py

Ambil halaman sungguhan:
    python 37_web_scraping.py --url https://example.com
"""

from __future__ import annotations

import argparse
import urllib.error
import urllib.request
from html.parser import HTMLParser


class EkstrakHalaman(HTMLParser):
    """Parser sederhana: kumpulkan <title> dan href pada <a>."""

    def __init__(self) -> None:
        super().__init__()
        self._di_judul = False
        self.judul: list[str] = []
        self.tautan: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag == "title":
            self._di_judul = True
        elif tag == "a":
            for nama, nilai in attrs:
                if nama == "href" and nilai:
                    self.tautan.append(nilai)

    def handle_endtag(self, tag: str) -> None:
        if tag == "title":
            self._di_judul = False

    def handle_data(self, data: str) -> None:
        if self._di_judul:
            teks = data.strip()
            if teks:
                self.judul.append(teks)


CONTOH_HTML = """
<!doctype html>
<html lang="id">
  <head><title>Belajar Scraping</title></head>
  <body>
    <h1>Halaman Contoh</h1>
    <a href="/materi/python">Materi Python</a>
    <a href="/materi/rust">Materi Rust</a>
    <a href="https://docs.python.org/3/">Dokumentasi Python</a>
    <a>Tanpa href</a>
  </body>
</html>
"""


def ambil_html(url: str, timeout: float = 8.0) -> str:
    permintaan = urllib.request.Request(
        url,
        headers={"User-Agent": "belajar-rust-python/1.0 (+latihan scraping)"},
    )
    with urllib.request.urlopen(permintaan, timeout=timeout) as respons:
        return respons.read().decode("utf-8", errors="replace")


def ringkas(html: str) -> tuple[str, list[str]]:
    parser = EkstrakHalaman()
    parser.feed(html)
    judul = " ".join(parser.judul) or "(tanpa judul)"
    return judul, parser.tautan


def main() -> None:
    parser = argparse.ArgumentParser(description="Demo scraping dengan html.parser")
    parser.add_argument("--url", help="URL halaman yang ingin diambil")
    args = parser.parse_args()

    html = CONTOH_HTML
    if args.url:
        try:
            html = ambil_html(args.url)
        except (urllib.error.URLError, TimeoutError) as galat:
            print(f"Gagal mengambil {args.url}: {galat}")
            return

    judul, tautan = ringkas(html)
    print(f"Judul  : {judul}")
    print(f"Tautan : {len(tautan)}")
    for alamat in tautan:
        print(f"  - {alamat}")

    print(
        "\nEtika scraping: cek robots.txt, hormati rate limit, "
        "dan jangan ambil data pribadi tanpa izin."
    )


if __name__ == "__main__":
    main()
