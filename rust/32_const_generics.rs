// Materi 32: Const Generics dan PhantomData
// Kompilasi: rustc --edition 2021 32_const_generics.rs -o materi32
// Jalankan tes: rustc --edition 2021 --test 32_const_generics.rs -o materi32_test

use std::marker::PhantomData;
use std::ops::Add;

/// Panjang array ikut jadi parameter tipe, bukan parameter runtime.
fn jumlah_array<const N: usize>(data: [i64; N]) -> i64 {
    data.iter().sum()
}

fn isi_sama<const N: usize>(nilai: i64) -> [i64; N] {
    [nilai; N]
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vektor<const N: usize> {
    data: [i64; N],
}

impl<const N: usize> Vektor<N> {
    fn baru(data: [i64; N]) -> Self {
        Vektor { data }
    }

    fn jumlah(&self) -> i64 {
        self.data.iter().sum()
    }

    fn skalar(&self, faktor: i64) -> Self {
        let mut hasil = self.data;
        for nilai in hasil.iter_mut() {
            *nilai *= faktor;
        }
        Vektor { data: hasil }
    }

    fn titik(&self, lain: &Self) -> i64 {
        self.data
            .iter()
            .zip(lain.data.iter())
            .map(|(a, b)| a * b)
            .sum()
    }
}

/// Operator `+` untuk dua vektor dengan panjang sama.
impl<const N: usize> Add for Vektor<N> {
    type Output = Vektor<N>;

    fn add(self, lain: Self) -> Self::Output {
        let mut hasil = self.data;
        for (slot, nilai) in hasil.iter_mut().zip(lain.data.iter()) {
            *slot += nilai;
        }
        Vektor { data: hasil }
    }
}

#[derive(Debug, PartialEq)]
struct Matriks<const BARIS: usize, const KOLOM: usize> {
    isi: [[i64; KOLOM]; BARIS],
}

impl<const BARIS: usize, const KOLOM: usize> Matriks<BARIS, KOLOM> {
    fn nol() -> Self {
        Matriks {
            isi: [[0; KOLOM]; BARIS],
        }
    }

    fn isi_baris(&mut self, baris: usize, nilai: [i64; KOLOM]) {
        self.isi[baris] = nilai;
    }

    /// Perkalian matriks: dimensi dicek compiler dari tipe, bukan dari angka.
    fn kali<const K: usize>(&self, lain: &Matriks<KOLOM, K>) -> Matriks<BARIS, K> {
        let mut hasil = Matriks::<BARIS, K>::nol();
        for b in 0..BARIS {
            for k in 0..K {
                let mut total = 0;
                for j in 0..KOLOM {
                    total += self.isi[b][j] * lain.isi[j][k];
                }
                hasil.isi[b][k] = total;
            }
        }
        hasil
    }
}

// ------------------------------------------------------------ PhantomData
// `T` tidak dipakai di field, jadi ditandai dengan PhantomData. Efeknya:
// `Id<Pengguna>` dan `Id<Produk>` menjadi tipe berbeda meski isi sama.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pengguna;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Produk;

#[derive(Debug, PartialEq)]
struct Id<T> {
    nilai: u64,
    _jenis: PhantomData<T>,
}

impl<T> Id<T> {
    fn baru(nilai: u64) -> Self {
        Id {
            nilai,
            _jenis: PhantomData,
        }
    }
}

fn nama_pengguna(id: Id<Pengguna>) -> String {
    format!("pengguna-{}", id.nilai)
}

fn main() {
    // const generics pada fungsi
    println!("jumlah [1,2,3]      : {}", jumlah_array([1, 2, 3]));
    println!("jumlah [4; 5]       : {}", jumlah_array(isi_sama::<5>(4)));

    // const generics pada struct + operator
    let a = Vektor::baru([1, 2, 3]);
    let b = Vektor::baru([10, 20, 30]);
    println!("a + b               : {:?}", a + b);
    println!("a * 3               : {:?}", a.skalar(3));
    println!("a . b               : {}", a.titik(&b));
    println!("jumlah a            : {}", a.jumlah());

    // perkalian matriks 2x3 * 3x2
    let mut kiri = Matriks::<2, 3>::nol();
    kiri.isi_baris(0, [1, 2, 3]);
    kiri.isi_baris(1, [4, 5, 6]);

    let mut kanan = Matriks::<3, 2>::nol();
    kanan.isi_baris(0, [7, 8]);
    kanan.isi_baris(1, [9, 10]);
    kanan.isi_baris(2, [11, 12]);

    let hasil = kiri.kali(&kanan);
    println!("kiri * kanan        : {:?}", hasil.isi);

    // PhantomData: id bertipe tidak bisa tertukar
    let id = Id::<Pengguna>::baru(7);
    println!("{}", nama_pengguna(id));

    // Id produk tipenya berbeda walau isinya sama.
    let id_produk = Id::<Produk>::baru(7);
    println!("Id<Produk>          : {:?}", id_produk);

    // Baris di bawah sengaja gagal dikompilasi:
    //   nama_pengguna(Id::<Produk>::baru(7));
    // error[E0308]: mismatched types, expected `Pengguna`, found `Produk`
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn const_generic_fungsi() {
        assert_eq!(jumlah_array([1, 2, 3, 4]), 10);
        assert_eq!(jumlah_array::<0>([]), 0);
        assert_eq!(isi_sama::<3>(7), [7, 7, 7]);
    }

    #[test]
    fn vektor_dan_operator() {
        let a = Vektor::baru([1, 2, 3]);
        let b = Vektor::baru([10, 20, 30]);

        assert_eq!((a + b).data, [11, 22, 33]);
        assert_eq!(a.skalar(3).data, [3, 6, 9]);
        assert_eq!(a.titik(&b), 140);
        assert_eq!(a.jumlah(), 6);
    }

    #[test]
    fn perkalian_matriks() {
        let mut kiri = Matriks::<2, 3>::nol();
        kiri.isi_baris(0, [1, 2, 3]);
        kiri.isi_baris(1, [4, 5, 6]);

        let mut kanan = Matriks::<3, 2>::nol();
        kanan.isi_baris(0, [7, 8]);
        kanan.isi_baris(1, [9, 10]);
        kanan.isi_baris(2, [11, 12]);

        let hasil = kiri.kali(&kanan);
        assert_eq!(hasil.isi, [[58, 64], [139, 154]]);
    }

    #[test]
    fn identitas_matriks() {
        let mut identitas = Matriks::<2, 2>::nol();
        identitas.isi_baris(0, [1, 0]);
        identitas.isi_baris(1, [0, 1]);

        let mut nilai = Matriks::<2, 2>::nol();
        nilai.isi_baris(0, [3, 4]);
        nilai.isi_baris(1, [5, 6]);

        assert_eq!(identitas.kali(&nilai), nilai);
    }

    #[test]
    fn id_phantomdata_menyimpan_nilai() {
        let id = Id::<Pengguna>::baru(42);
        assert_eq!(id.nilai, 42);
        assert_eq!(id, Id::<Pengguna>::baru(42));
        assert_ne!(id, Id::<Pengguna>::baru(43));
        assert_eq!(nama_pengguna(id), "pengguna-42");
    }
}
