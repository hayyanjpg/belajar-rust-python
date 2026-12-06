# Materi 40: Hashing, HMAC, dan Token Aman
"""Contoh pemakaian ``hashlib``, ``hmac``, ``secrets``, dan ``base64``.

Jalankan: python 40_secrets_hashlib.py
"""

from __future__ import annotations

import base64
import hashlib
import hmac
import secrets
import tempfile
from pathlib import Path

ITERASI_PBKDF2 = 120_000


def hash_teks(teks: str) -> str:
    """Sidik jari SHA-256 dari teks UTF-8."""
    return hashlib.sha256(teks.encode("utf-8")).hexdigest()


def hash_berkas(berkas: Path, ukuran_blok: int = 64 * 1024) -> str:
    """Hash berkas besar secara bertahap agar hemat memori."""
    digest = hashlib.sha256()
    with berkas.open("rb") as berkas_biner:
        for blok in iter(lambda: berkas_biner.read(ukuran_blok), b""):
            digest.update(blok)
    return digest.hexdigest()


def tanda_tangan(pesan: str, kunci: str) -> str:
    """HMAC-SHA256: membuktikan pesan utuh dan berasal dari pemegang kunci."""
    return hmac.new(
        kunci.encode("utf-8"), pesan.encode("utf-8"), hashlib.sha256
    ).hexdigest()


def verifikasi_tanda(pesan: str, kunci: str, tanda: str) -> bool:
    harapan = tanda_tangan(pesan, kunci)
    return hmac.compare_digest(harapan, tanda)


def hash_sandi(sandi: str, iterasi: int = ITERASI_PBKDF2) -> str:
    """Simpan sandi sebagai ``pbkdf2_sha256$iterasi$garam$turunan``."""
    garam = secrets.token_bytes(16)
    turunan = hashlib.pbkdf2_hmac("sha256", sandi.encode("utf-8"), garam, iterasi)
    return "pbkdf2_sha256${}${}${}".format(
        iterasi,
        base64.b64encode(garam).decode("ascii"),
        base64.b64encode(turunan).decode("ascii"),
    )


def cek_sandi(sandi: str, tersimpan: str) -> bool:
    try:
        algoritma, iterasi, garam_b64, turunan_b64 = tersimpan.split("$")
    except ValueError:
        return False
    if algoritma != "pbkdf2_sha256":
        return False
    garam = base64.b64decode(garam_b64)
    turunan = base64.b64decode(turunan_b64)
    uji = hashlib.pbkdf2_hmac("sha256", sandi.encode("utf-8"), garam, int(iterasi))
    return hmac.compare_digest(uji, turunan)


def main() -> None:
    print("=== hashlib ===")
    print("sha256('halo')   :", hash_teks("halo"))
    print("sha256('halo')+x :", hash_teks("halo "))

    with tempfile.TemporaryDirectory() as folder:
        berkas = Path(folder) / "contoh.txt"
        berkas.write_text("belajar rust dan python\n", encoding="utf-8")
        print("sha256(berkas)   :", hash_berkas(berkas))

    print("\n=== hmac ===")
    kunci = "kunci-rahasia-demo"
    pesan = "transfer:100000"
    tanda = tanda_tangan(pesan, kunci)
    print("tanda            :", tanda)
    print("pesan asli valid :", verifikasi_tanda(pesan, kunci, tanda))
    print("pesan diubah     :", verifikasi_tanda(pesan + "0", kunci, tanda))

    print("\n=== sandi + garam ===")
    tersimpan = hash_sandi("SandiKuat123")
    print("tersimpan        :", tersimpan[:52] + "...")
    print("sandi benar      :", cek_sandi("SandiKuat123", tersimpan))
    print("sandi salah      :", cek_sandi("salah", tersimpan))

    print("\n=== token acak ===")
    print("token_urlsafe(32):", secrets.token_urlsafe(32))
    print("token_hex(8)     :", secrets.token_hex(8))
    print(
        "\nCatatan: jangan pakai random/md5 untuk keamanan, dan selalu "
        "bandingkan hash dengan hmac.compare_digest."
    )


if __name__ == "__main__":
    main()
