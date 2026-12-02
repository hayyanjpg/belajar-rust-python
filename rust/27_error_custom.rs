// Materi 27: Custom Error
// Kompilasi: rustc --edition 2021 27_error_custom.rs -o materi27

use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;

/// Satu enum untuk semua kemungkinan galat aplikasi.
#[derive(Debug)]
enum GalatApp {
    TidakDitemukan(String),
    TidakValid(String),
    Io(io::Error),
    Angka(ParseIntError),
}

impl fmt::Display for GalatApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GalatApp::TidakDitemukan(nama) => write!(f, "data '{nama}' tidak ditemukan"),
            GalatApp::TidakValid(pesan) => write!(f, "nilai tidak valid: {pesan}"),
            GalatApp::Io(galat) => write!(f, "kesalahan I/O: {galat}"),
            GalatApp::Angka(galat) => write!(f, "gagal mem-parse angka: {galat}"),
        }
    }
}

impl Error for GalatApp {
    /// `source` membuat rantai penyebab bisa ditelusuri.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            GalatApp::Io(galat) => Some(galat),
            GalatApp::Angka(galat) => Some(galat),
            _ => None,
        }
    }
}

/// `From` membuat operator `?` otomatis mengonversi galat.
impl From<io::Error> for GalatApp {
    fn from(galat: io::Error) -> Self {
        GalatApp::Io(galat)
    }
}

impl From<ParseIntError> for GalatApp {
    fn from(galat: ParseIntError) -> Self {
        GalatApp::Angka(galat)
    }
}

fn cari_umur(data: &[(&str, &str)], nama: &str) -> Result<u8, GalatApp> {
    let (_, umur) = data
        .iter()
        .find(|(nama_data, _)| *nama_data == nama)
        .ok_or_else(|| GalatApp::TidakDitemukan(nama.to_string()))?;

    let umur: u8 = umur.parse()?;

    if umur == 0 {
        return Err(GalatApp::TidakValid(format!("umur {nama} tidak boleh 0")));
    }

    Ok(umur)
}

fn main() {
    let data = [("Hayyan", "21"), ("Budi", "abc"), ("Siti", "0")];

    for nama in ["Hayyan", "Budi", "Siti", "Tono"] {
        match cari_umur(&data, nama) {
            Ok(umur) => println!("{nama}: {umur} tahun"),
            Err(galat) => {
                println!("{nama}: {galat}");
                if let Some(penyebab) = galat.source() {
                    println!("  penyebab: {penyebab}");
                }
            }
        }
    }
}
