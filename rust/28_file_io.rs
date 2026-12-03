// Materi 28: File I/O
// Kompilasi: rustc --edition 2021 28_file_io.rs -o materi28

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

fn path_sementara(nama: &str) -> PathBuf {
    std::env::temp_dir().join(nama)
}

/// Tulis beberapa baris ke berkas (membuat/menimpa berkas).
fn tulis_baris(path: &Path, baris: &[&str]) -> io::Result<()> {
    let mut berkas = File::create(path)?;
    for teks in baris {
        writeln!(berkas, "{teks}")?;
    }
    Ok(())
}

/// Baca berkas baris per baris tanpa memuat seluruh isi ke memori.
fn baca_baris(path: &Path) -> io::Result<Vec<String>> {
    let berkas = File::open(path)?;
    BufReader::new(berkas).lines().collect()
}

fn main() -> io::Result<()> {
    let path = path_sementara("belajar_rust_28.txt");

    tulis_baris(
        &path,
        &["baris pertama", "baris kedua", "baris ketiga"],
    )?;

    let isi = fs::read_to_string(&path)?;
    println!("isi mentah:\n{isi}");

    let baris = baca_baris(&path)?;
    for (nomor, teks) in baris.iter().enumerate() {
        println!("{}. {teks}", nomor + 1);
    }

    let info = fs::metadata(&path)?;
    println!("ukuran: {} byte", info.len());
    println!("lokasi: {}", path.display());

    fs::remove_file(&path)?;
    println!("berkas dihapus: {}", !path.exists());

    Ok(())
}
