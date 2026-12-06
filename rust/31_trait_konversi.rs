// Materi 31: Konversi Tipe lewat Trait (From, Into, TryFrom, AsRef, Deref)
// Kompilasi: rustc --edition 2021 31_trait_konversi.rs -o materi31
// Jalankan tes: rustc --edition 2021 --test 31_trait_konversi.rs -o materi31_test

use std::fmt;
use std::ops::Deref;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Suhu {
    celsius: f64,
}

impl From<f64> for Suhu {
    fn from(celsius: f64) -> Self {
        Suhu { celsius }
    }
}

/// Lawan arah: `Into<f64>` otomatis ada karena `From<Suhu> for f64`.
impl From<Suhu> for f64 {
    fn from(suhu: Suhu) -> Self {
        suhu.celsius
    }
}

#[derive(Debug, PartialEq)]
enum GalatSuhu {
    Kosong,
    BukanAngka(String),
    DiLuarRentang(i32),
}

impl fmt::Display for GalatSuhu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GalatSuhu::Kosong => write!(f, "teks kosong"),
            GalatSuhu::BukanAngka(teks) => write!(f, "`{teks}` bukan angka"),
            GalatSuhu::DiLuarRentang(nilai) => {
                write!(f, "{nilai} di luar rentang -100..=100")
            }
        }
    }
}

impl std::error::Error for GalatSuhu {}

/// `TryFrom<i32>` dipakai saat konversi bisa gagal (validasi rentang).
impl TryFrom<i32> for Suhu {
    type Error = GalatSuhu;

    fn try_from(nilai: i32) -> Result<Self, Self::Error> {
        if !(-100..=100).contains(&nilai) {
            return Err(GalatSuhu::DiLuarRentang(nilai));
        }
        Ok(Suhu {
            celsius: f64::from(nilai),
        })
    }
}

impl FromStr for Suhu {
    type Err = GalatSuhu;

    fn from_str(teks: &str) -> Result<Self, Self::Err> {
        let bersih = teks.trim().trim_end_matches("°C").trim();
        if bersih.is_empty() {
            return Err(GalatSuhu::Kosong);
        }
        bersih
            .parse::<f64>()
            .map(Suhu::from)
            .map_err(|_| GalatSuhu::BukanAngka(teks.to_string()))
    }
}

impl Suhu {
    fn fahrenheit(self) -> f64 {
        self.celsius * 9.0 / 5.0 + 32.0
    }
}

/// Wrapper nama. `Deref<Target = str>` membuat method `str` bisa dipanggil
/// langsung, sedangkan `AsRef<str>` dipakai fungsi generic.
struct Nama(String);

impl Nama {
    fn baru(teks: impl Into<String>) -> Self {
        Nama(teks.into())
    }
}

impl AsRef<str> for Nama {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Deref for Nama {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn sapa(nama: impl AsRef<str>) -> String {
    format!("Halo, {}!", nama.as_ref())
}

fn main() {
    // From / Into
    let suhu = Suhu::from(30.0);
    let lain: Suhu = 25.0.into();
    let angka: f64 = suhu.into();
    println!(
        "{suhu:?} = {angka:.1} C = {:.1} F",
        suhu.fahrenheit()
    );
    println!("{lain:?}");

    // TryFrom<I32> dengan validasi
    match Suhu::try_from(500) {
        Ok(nilai) => println!("valid: {nilai:?}"),
        Err(galat) => println!("ditolak: {galat}"),
    }
    println!("{:?}", Suhu::try_from(37));

    // FromStr lewat .parse()
    let dari_teks: Suhu = " 30 °C ".parse().expect("format suhu valid");
    println!("hasil parse: {dari_teks:?}");
    if let Err(galat) = "panas".parse::<Suhu>() {
        println!("parse gagal: {galat}");
    }

    // AsRef + Deref
    let nama = Nama::baru("Hayyan");
    println!("{}", sapa(&nama));
    println!("{}", sapa("Rust"));
    println!("len={}, upper={}", nama.len(), nama.to_uppercase());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_into_bolak_balik() {
        let suhu: Suhu = 12.5.into();
        assert_eq!(suhu.celsius, 12.5);

        let angka: f64 = suhu.into();
        assert_eq!(angka, 12.5);

        assert_eq!(Suhu::from(0.0).fahrenheit(), 32.0);
        assert_eq!(Suhu::from(100.0).fahrenheit(), 212.0);
    }

    #[test]
    fn try_from_memvalidasi_rentang() {
        assert_eq!(Suhu::try_from(25).unwrap().celsius, 25.0);
        assert_eq!(Suhu::try_from(-100).unwrap().celsius, -100.0);
        assert_eq!(Suhu::try_from(101), Err(GalatSuhu::DiLuarRentang(101)));
    }

    #[test]
    fn from_str_menerima_derajat_celsius() {
        assert_eq!("21.5".parse::<Suhu>().unwrap().celsius, 21.5);
        assert_eq!(" 30 °C ".parse::<Suhu>().unwrap().celsius, 30.0);
        assert_eq!("".parse::<Suhu>(), Err(GalatSuhu::Kosong));
        assert!("panas".parse::<Suhu>().is_err());
    }

    #[test]
    fn asref_dan_deref() {
        let nama = Nama::baru("Hayyan");
        assert_eq!(sapa(&nama), "Halo, Hayyan!");
        assert_eq!(nama.to_uppercase(), "HAYYAN");
        assert_eq!(nama.as_ref().len(), 6);
    }

    #[test]
    fn tampilan_galat() {
        assert_eq!(GalatSuhu::Kosong.to_string(), "teks kosong");
        assert_eq!(
            GalatSuhu::BukanAngka("x".into()).to_string(),
            "`x` bukan angka"
        );
    }
}
