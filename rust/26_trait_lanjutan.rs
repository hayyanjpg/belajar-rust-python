// Materi 26: Trait Lanjutan
// Kompilasi: rustc --edition 2021 26_trait_lanjutan.rs -o materi26

use std::fmt::{self, Debug, Display};

/// Supertrait: `Bernama` hanya bisa diimplementasikan oleh tipe yang `Display`.
trait Bernama: Display {
    fn nama(&self) -> &str;

    /// Method default boleh memakai method lain di trait yang sama.
    fn sapaan(&self) -> String {
        format!("Halo, {} ({})", self.nama(), self)
    }
}

struct Pengguna {
    nama: String,
    peran: String,
}

impl Display for Pengguna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.nama, self.peran)
    }
}

impl Bernama for Pengguna {
    fn nama(&self) -> &str {
        &self.nama
    }
}

/// Associated type: satu implementasi menentukan tipe barangnya sendiri.
trait Gudang {
    type Barang;

    fn simpan(&mut self, barang: Self::Barang);
    fn jumlah(&self) -> usize;

    fn kosong(&self) -> bool {
        self.jumlah() == 0
    }
}

struct GudangVec<T> {
    isi: Vec<T>,
}

impl<T> GudangVec<T> {
    fn baru() -> Self {
        Self { isi: Vec::new() }
    }
}

impl<T> Gudang for GudangVec<T> {
    type Barang = T;

    fn simpan(&mut self, barang: T) {
        self.isi.push(barang);
    }

    fn jumlah(&self) -> usize {
        self.isi.len()
    }
}

/// Blanket implementation: semua tipe yang `Debug` otomatis punya `ringkas`.
trait Ringkas {
    fn ringkas(&self) -> String;
}

impl<T: Debug> Ringkas for T {
    fn ringkas(&self) -> String {
        format!("{self:?}")
    }
}

fn main() {
    let pengguna: Vec<Box<dyn Bernama>> = vec![
        Box::new(Pengguna { nama: String::from("Hayyan"), peran: String::from("backend") }),
        Box::new(Pengguna { nama: String::from("Budi"), peran: String::from("qa") }),
    ];

    for orang in &pengguna {
        println!("{}", orang.sapaan());
    }

    let mut gudang = GudangVec::baru();
    println!("kosong sebelum simpan: {}", gudang.kosong());
    gudang.simpan("keyboard");
    gudang.simpan("mouse");
    println!("jumlah barang: {} | kosong: {}", gudang.jumlah(), gudang.kosong());

    println!("ringkas angka : {}", 42.ringkas());
    println!("ringkas slice : {}", vec![1, 2, 3].ringkas());
}
