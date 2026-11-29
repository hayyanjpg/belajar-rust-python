// Materi 24: Macro dengan macro_rules!
// Kompilasi: rustc --edition 2021 24_macros.rs -o materi24

use std::collections::HashMap;

/// Mirip `vec!` bawaan: menerima nol atau lebih ekspresi.
macro_rules! vektor {
    () => { Vec::new() };
    ($($nilai:expr),+ $(,)?) => {{
        let mut hasil = Vec::new();
        $(hasil.push($nilai);)+
        hasil
    }};
}

/// Macro logging sederhana dengan level dan format string.
macro_rules! catat {
    ($level:ident, $($arg:tt)*) => {
        println!("[{:5}] {}", stringify!($level).to_uppercase(), format!($($arg)*))
    };
}

/// Membangun HashMap dari pasangan `kunci => nilai`.
macro_rules! peta {
    ($($kunci:expr => $nilai:expr),+ $(,)?) => {{
        let mut hasil = HashMap::new();
        $(hasil.insert($kunci, $nilai);)+
        hasil
    }};
}

fn main() {
    let kosong: Vec<i32> = vektor![];
    let angka = vektor![1, 2, 3, 4,];
    let nama = vektor!["ani", "budi", "citra"];

    println!("kosong: {kosong:?}");
    println!("angka : {angka:?}");
    println!("nama  : {nama:?}");

    catat!(info, "jumlah angka = {}", angka.len());
    catat!(warn, "ini contoh peringatan");
    catat!(error, "kode={} pesan={}", 42, "gagal");

    let skor = peta! {
        "ani" => 90,
        "budi" => 85,
        "citra" => 95,
    };
    println!("skor  : {skor:?}");

    // Macro juga bisa dipakai di dalam ekspresi lain.
    let total: i32 = vektor![10, 20, 30].iter().sum();
    println!("total : {total}");
}
