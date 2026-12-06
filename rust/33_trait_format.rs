// Materi 33: Display, Debug, dan FromStr
// Kompilasi: rustc --edition 2021 33_trait_format.rs -o materi33
// Jalankan tes: rustc --edition 2021 --test 33_trait_format.rs -o materi33_test

use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

/// Nominal rupiah dalam satuan sen (1 rupiah = 100 sen supaya tidak ada float).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rupiah(i64);

impl Rupiah {
    fn sen(self) -> i64 {
        self.0
    }
}

/// `Display` dipakai `{}`. `f.pad` menghormati lebar (`{:>14}`) dan fill.
impl fmt::Display for Rupiah {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digit = self.0.unsigned_abs().to_string();
        let mut berkelompok = String::new();
        for (posisi, karakter) in digit.chars().enumerate() {
            if posisi > 0 && (digit.len() - posisi) % 3 == 0 {
                berkelompok.push('.');
            }
            berkelompok.push(karakter);
        }

        let teks = if self.0 < 0 {
            format!("-Rp {berkelompok}")
        } else {
            format!("Rp {berkelompok}")
        };
        f.pad(&teks)
    }
}

/// `Debug` dipakai `{:?}`. Mode `{:#?}` dibuat lebih rinci.
impl fmt::Debug for Rupiah {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            f.debug_struct("Rupiah")
                .field("sen", &self.0)
                .field("rupiah", &(self.0 as f64 / 100.0))
                .finish()
        } else {
            write!(f, "Rupiah({})", self.0)
        }
    }
}

#[derive(Debug, PartialEq)]
enum GalatRupiah {
    Kosong,
    Format(String),
    BukanAngka(ParseIntError),
}

impl fmt::Display for GalatRupiah {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GalatRupiah::Kosong => write!(f, "nominal kosong"),
            GalatRupiah::Format(teks) => write!(f, "format tidak dikenal: `{teks}`"),
            GalatRupiah::BukanAngka(galat) => write!(f, "bukan angka: {galat}"),
        }
    }
}

impl std::error::Error for GalatRupiah {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            GalatRupiah::BukanAngka(galat) => Some(galat),
            _ => None,
        }
    }
}

/// `FromStr` dipakai `.parse::<Rupiah>()`.
impl FromStr for Rupiah {
    type Err = GalatRupiah;

    fn from_str(teks: &str) -> Result<Self, Self::Err> {
        let awal = teks.trim();
        if awal.is_empty() {
            return Err(GalatRupiah::Kosong);
        }

        let (negatif, sisa) = match awal.strip_prefix('-') {
            Some(sisa) => (true, sisa.trim()),
            None => (false, awal),
        };

        let tanpa_prefix = sisa
            .strip_prefix("Rp")
            .or_else(|| sisa.strip_prefix("rp"))
            .unwrap_or(sisa)
            .trim();

        if tanpa_prefix.is_empty() {
            return Err(GalatRupiah::Format(teks.to_string()));
        }

        let digit = tanpa_prefix.replace('.', "").replace(' ', "");
        let nilai = digit
            .parse::<i64>()
            .map_err(GalatRupiah::BukanAngka)?;

        if nilai < 0 {
            return Err(GalatRupiah::Format(teks.to_string()));
        }
        Ok(Rupiah(if negatif { -nilai } else { nilai }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Warna {
    merah: u8,
    hijau: u8,
    biru: u8,
}

impl fmt::Display for Warna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.merah, self.hijau, self.biru)
    }
}

/// `LowerHex` memberi hex huruf kecil, dan `{:#x}` menambah awalan `0x`.
impl fmt::LowerHex for Warna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let teks = format!("{:02x}{:02x}{:02x}", self.merah, self.hijau, self.biru);
        if f.alternate() {
            write!(f, "0x{teks}")
        } else {
            f.pad(&teks)
        }
    }
}

fn main() {
    let harga = Rupiah(1_234_567);
    println!("Display biasa  : {harga}");
    println!("Lebar 16       : {harga:>16}|");
    println!("Debug pendek   : {harga:?}");
    println!("Debug rinci    :\n{harga:#?}");

    let negatif = Rupiah(-50_000);
    println!("Negatif        : {negatif}");

    let mut contoh = [
        "Rp 1.234.567",
        "rp 8000",
        "-Rp 25.000",
        "  750  ",
        "Rp",
        "12,5",
    ]
    .into_iter();

    for teks in contoh.by_ref() {
        match teks.parse::<Rupiah>() {
            Ok(nilai) => println!("{teks:<16} -> {nilai} (sen: {})", nilai.sen()),
            Err(galat) => println!("{teks:<16} -> galat: {galat}"),
        }
    }

    let warna = Warna {
        merah: 255,
        hijau: 136,
        biru: 0,
    };
    println!("Display warna  : {warna}");
    println!("LowerHex       : {warna:x}");
    println!("LowerHex alt   : {warna:#x}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_mengelompokkan_ribuan() {
        assert_eq!(Rupiah(0).to_string(), "Rp 0");
        assert_eq!(Rupiah(999).to_string(), "Rp 999");
        assert_eq!(Rupiah(1_000).to_string(), "Rp 1.000");
        assert_eq!(Rupiah(1_234_567).to_string(), "Rp 1.234.567");
        assert_eq!(Rupiah(-25_000).to_string(), "-Rp 25.000");
    }

    #[test]
    fn display_menghormati_lebar() {
        assert_eq!(format!("{:>14}", Rupiah(1_234_567)), "  Rp 1.234.567");
        assert_eq!(format!("{:.<14}", Rupiah(1_000)), "Rp 1.000......");
    }

    #[test]
    fn debug_manual() {
        assert_eq!(format!("{:?}", Rupiah(500)), "Rupiah(500)");
        let rinci = format!("{:#?}", Rupiah(500));
        assert!(rinci.contains("Rupiah"));
        assert!(rinci.contains("rupiah: 5.0"));
    }

    #[test]
    fn parse_berbagai_format() {
        assert_eq!("Rp 1.234.567".parse::<Rupiah>(), Ok(Rupiah(1_234_567)));
        assert_eq!("rp 8000".parse::<Rupiah>(), Ok(Rupiah(8_000)));
        assert_eq!("  750  ".parse::<Rupiah>(), Ok(Rupiah(750)));
        assert_eq!("-Rp 25.000".parse::<Rupiah>(), Ok(Rupiah(-25_000)));
    }

    #[test]
    fn parse_galat() {
        assert_eq!("".parse::<Rupiah>(), Err(GalatRupiah::Kosong));
        assert!("Rp".parse::<Rupiah>().is_err());
        assert!("12,5".parse::<Rupiah>().is_err());
        assert!("--5".parse::<Rupiah>().is_err());
    }

    #[test]
    fn galat_punya_source() {
        use std::error::Error;

        let galat = "abc".parse::<Rupiah>().unwrap_err();
        assert!(galat.to_string().starts_with("bukan angka"));
        assert!(galat.source().is_some());
        assert!(GalatRupiah::Kosong.source().is_none());
    }

    #[test]
    fn warna_display_dan_hex() {
        let warna = Warna {
            merah: 255,
            hijau: 136,
            biru: 0,
        };
        assert_eq!(warna.to_string(), "#FF8800");
        assert_eq!(format!("{warna:x}"), "ff8800");
        assert_eq!(format!("{warna:#x}"), "0xff8800");
    }
}
