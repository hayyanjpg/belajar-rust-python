# Materi 35: Design Pattern Dasar
"""Strategy, Factory, Observer, dan Singleton dalam Python.

Jalankan dengan: python 35_design_pattern.py
"""

from __future__ import annotations

from abc import ABC, abstractmethod
from collections.abc import Callable


# ---------------------------------------------------------------- Strategy
class StrategiDiskon(ABC):
    """Keluarga algoritma diskon yang bisa ditukar saat runtime."""

    @abstractmethod
    def hitung(self, harga: float) -> float:
        ...


class TanpaDiskon(StrategiDiskon):
    def hitung(self, harga: float) -> float:
        return harga


class DiskonPersen(StrategiDiskon):
    def __init__(self, persen: float) -> None:
        self.persen = persen

    def hitung(self, harga: float) -> float:
        return harga * (1 - self.persen / 100)


class Kasir:
    def __init__(self, strategi: StrategiDiskon) -> None:
        self.strategi = strategi

    def total(self, harga: float) -> float:
        return self.strategi.hitung(harga)


# ----------------------------------------------------------------- Factory
class Notifikasi(ABC):
    @abstractmethod
    def kirim(self, penerima: str, pesan: str) -> str:
        ...


class NotifikasiEmail(Notifikasi):
    def kirim(self, penerima: str, pesan: str) -> str:
        return f"email ke {penerima}: {pesan}"


class NotifikasiWhatsApp(Notifikasi):
    def kirim(self, penerima: str, pesan: str) -> str:
        return f"WhatsApp ke {penerima}: {pesan}"


def buat_notifikasi(jenis: str) -> Notifikasi:
    """Factory: satu tempat untuk memilih implementasi konkret."""
    pabrik: dict[str, type[Notifikasi]] = {
        "email": NotifikasiEmail,
        "whatsapp": NotifikasiWhatsApp,
    }
    try:
        return pabrik[jenis.lower()]()
    except KeyError as galat:
        raise ValueError(f"jenis notifikasi tidak dikenal: {jenis}") from galat


# ---------------------------------------------------------------- Observer
class Penerbit:
    """Mengirim event ke semua pelanggan yang terdaftar."""

    def __init__(self) -> None:
        self._pelanggan: list[Callable[[str], None]] = []

    def langganan(self, fungsi: Callable[[str], None]) -> None:
        self._pelanggan.append(fungsi)

    def terbitkan(self, pesan: str) -> None:
        for fungsi in self._pelanggan:
            fungsi(pesan)


# --------------------------------------------------------------- Singleton
class Konfigurasi:
    """Hanya boleh ada satu instance selama program berjalan."""

    _instans: Konfigurasi | None = None

    def __new__(cls) -> Konfigurasi:
        if cls._instans is None:
            cls._instans = super().__new__(cls)
            cls._instans.nilai = {"tema": "gelap", "bahasa": "id"}
        return cls._instans

    def __init__(self) -> None:
        # __init__ dipanggil setiap kali, jadi jangan reset data di sini.
        pass


def main() -> None:
    print("=== STRATEGY ===")
    harga = 250_000
    for nama, strategi in [("normal", TanpaDiskon()), ("promo 20%", DiskonPersen(20))]:
        print(f"  {nama:10}: Rp{Kasir(strategi).total(harga):,.0f}")

    print("\n=== FACTORY ===")
    for jenis in ["email", "whatsapp"]:
        print(" ", buat_notifikasi(jenis).kirim("hayyan", "build sukses"))

    print("\n=== OBSERVER ===")
    penerbit = Penerbit()
    penerbit.langganan(lambda pesan: print(f"  [log] {pesan}"))
    penerbit.langganan(lambda pesan: print(f"  [ui ] tampilkan: {pesan}"))
    penerbit.terbitkan("deploy selesai")

    print("\n=== SINGLETON ===")
    a, b = Konfigurasi(), Konfigurasi()
    a.nilai["tema"] = "terang"
    print(f"  objek sama: {a is b} | tema: {b.nilai['tema']}")


if __name__ == "__main__":
    main()
