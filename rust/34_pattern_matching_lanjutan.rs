// Materi 34: Pattern Matching Lanjutan
// Kompilasi: rustc --edition 2021 34_pattern_matching_lanjutan.rs -o materi34
// Jalankan tes: rustc --edition 2021 --test 34_pattern_matching_lanjutan.rs -o materi34_test

#[derive(Debug, PartialEq)]
struct Titik {
    x: i32,
    y: i32,
}

#[derive(Debug, PartialEq)]
enum Pesan {
    Teks(String),
    Angka { nilai: i32, penting: bool },
    Kosong,
}

/// Destructuring struct langsung di parameter fungsi.
fn kuadran(&Titik { x, y }: &Titik) -> &'static str {
    match (x, y) {
        (0, 0) => "titik asal",
        (0, _) => "sumbu Y",
        (_, 0) => "sumbu X",
        (x, y) if x > 0 && y > 0 => "kuadran I",
        (x, y) if x < 0 && y > 0 => "kuadran II",
        (x, y) if x < 0 && y < 0 => "kuadran III",
        _ => "kuadran IV",
    }
}

/// Or-pattern: beberapa pola dalam satu cabang.
fn aksi_tombol(tombol: &str) -> &'static str {
    match tombol {
        "w" | "a" | "s" | "d" => "gerak",
        "enter" | "spasi" => "aksi",
        "esc" => "batal",
        _ => "tidak dikenal",
    }
}

/// `@` mengikat nilai sambil tetap mencocokkan rentang.
fn nilai_huruf(nilai: u32) -> &'static str {
    match nilai {
        n @ 90..=100 => {
            if n == 100 {
                "A+"
            } else {
                "A"
            }
        }
        80..=89 => "B",
        70..=79 => "C",
        60..=69 => "D",
        _ => "E",
    }
}

/// Slice pattern: memisahkan elemen pertama, tengah, dan terakhir.
fn ringkas_slice(data: &[i32]) -> String {
    match data {
        [] => "kosong".to_string(),
        [satu] => format!("satu: {satu}"),
        [awal, tengah @ .., akhir] => {
            format!(
                "awal {awal}, tengah {} elemen, akhir {akhir}",
                tengah.len()
            )
        }
    }
}

/// Pola bertingkat dengan field bernama dan guard.
fn ringkas_pesan(pesan: &Pesan) -> String {
    match pesan {
        Pesan::Teks(teks) if teks.is_empty() => "teks kosong".to_string(),
        Pesan::Teks(teks) => format!("teks: {teks}"),
        Pesan::Angka {
            nilai,
            penting: true,
        } => format!("PENTING {nilai}"),
        Pesan::Angka {
            nilai,
            penting: false,
        } => format!("info {nilai}"),
        Pesan::Kosong => "kosong".to_string(),
    }
}

/// `let ... else` untuk keluar lebih awal tanpa `match` bertingkat.
fn hanya_sumbu_x(titik: Titik) -> Option<i32> {
    let Titik { x, y: 0 } = titik else {
        return None;
    };
    Some(x)
}

/// `matches!` untuk pertanyaan ya/tidak yang singkat.
fn nilai_valid(nilai: i32) -> bool {
    matches!(nilai, 0..=100)
}

/// Match ergonomics: mencocokkan `&Option<i32>` tanpa dereference manual.
fn ambil_positif(nilai: &Option<i32>) -> Option<i32> {
    match nilai {
        Some(n) if *n > 0 => Some(*n),
        _ => None,
    }
}

fn main() {
    let titik = Titik { x: -2, y: 4 };
    println!("kuadran {:?}: {}", titik, kuadran(&titik));
    println!("tombol 'w': {}", aksi_tombol("w"));
    println!("nilai 100: {}", nilai_huruf(100));
    println!("slice: {}", ringkas_slice(&[1, 2, 3, 4]));
    println!(
        "pesan: {}",
        ringkas_pesan(&Pesan::Angka {
            nilai: 7,
            penting: true
        })
    );
    println!("pesan: {}", ringkas_pesan(&Pesan::Teks(String::from("halo"))));
    println!("pesan: {}", ringkas_pesan(&Pesan::Kosong));
    println!("sumbu x: {:?}", hanya_sumbu_x(Titik { x: 9, y: 0 }));
    println!("nilai 101 valid? {}", nilai_valid(101));
    println!("positif: {:?}", ambil_positif(&Some(5)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kuadran_berbagai_titik() {
        assert_eq!(kuadran(&Titik { x: 0, y: 0 }), "titik asal");
        assert_eq!(kuadran(&Titik { x: 0, y: 5 }), "sumbu Y");
        assert_eq!(kuadran(&Titik { x: -3, y: 0 }), "sumbu X");
        assert_eq!(kuadran(&Titik { x: 2, y: 4 }), "kuadran I");
        assert_eq!(kuadran(&Titik { x: -2, y: 4 }), "kuadran II");
        assert_eq!(kuadran(&Titik { x: -2, y: -4 }), "kuadran III");
        assert_eq!(kuadran(&Titik { x: 2, y: -4 }), "kuadran IV");
    }

    #[test]
    fn or_pattern_dan_rentang() {
        assert_eq!(aksi_tombol("a"), "gerak");
        assert_eq!(aksi_tombol("enter"), "aksi");
        assert_eq!(aksi_tombol("esc"), "batal");
        assert_eq!(aksi_tombol("q"), "tidak dikenal");
        assert_eq!(nilai_huruf(100), "A+");
        assert_eq!(nilai_huruf(95), "A");
        assert_eq!(nilai_huruf(70), "C");
        assert_eq!(nilai_huruf(50), "E");
    }

    #[test]
    fn slice_pattern() {
        assert_eq!(ringkas_slice(&[]), "kosong");
        assert_eq!(ringkas_slice(&[7]), "satu: 7");
        assert_eq!(
            ringkas_slice(&[1, 2, 3]),
            "awal 1, tengah 1 elemen, akhir 3"
        );
    }

    #[test]
    fn pesan_bertingkat() {
        assert_eq!(ringkas_pesan(&Pesan::Teks(String::from("halo"))), "teks: halo");
        assert_eq!(ringkas_pesan(&Pesan::Teks(String::new())), "teks kosong");
        assert_eq!(
            ringkas_pesan(&Pesan::Angka {
                nilai: 7,
                penting: true
            }),
            "PENTING 7"
        );
        assert_eq!(
            ringkas_pesan(&Pesan::Angka {
                nilai: 7,
                penting: false
            }),
            "info 7"
        );
        assert_eq!(ringkas_pesan(&Pesan::Kosong), "kosong");
    }

    #[test]
    fn let_else_dan_matches() {
        assert_eq!(hanya_sumbu_x(Titik { x: 9, y: 0 }), Some(9));
        assert_eq!(hanya_sumbu_x(Titik { x: 9, y: 1 }), None);
        assert!(nilai_valid(0));
        assert!(nilai_valid(100));
        assert!(!nilai_valid(101));
        assert!(!nilai_valid(-1));
    }

    #[test]
    fn ergonomi_referensi() {
        assert_eq!(ambil_positif(&Some(5)), Some(5));
        assert_eq!(ambil_positif(&Some(-2)), None);
        assert_eq!(ambil_positif(&None), None);
    }
}
