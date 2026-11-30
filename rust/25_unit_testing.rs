// Materi 25: Unit Testing
// Jalankan tes: rustc --edition 2021 --test 25_unit_testing.rs -o materi25_test && ./materi25_test
// Jalankan demo: rustc --edition 2021 25_unit_testing.rs -o materi25 && ./materi25

fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("pembagi tidak boleh nol"));
    }
    Ok(a / b)
}

fn rata_rata(nilai: &[f64]) -> Option<f64> {
    if nilai.is_empty() {
        return None;
    }
    Some(nilai.iter().sum::<f64>() / nilai.len() as f64)
}

fn main() {
    println!("bagi(10, 2) = {:?}", bagi(10, 2));
    println!("bagi(1, 0)  = {:?}", bagi(1, 0));
    println!("rata_rata(&[1.0, 2.0, 3.0]) = {:?}", rata_rata(&[1.0, 2.0, 3.0]));
    println!("rata_rata(&[]) = {:?}", rata_rata(&[]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bagi_normal() {
        assert_eq!(bagi(10, 2), Ok(5));
    }

    #[test]
    fn bagi_nol_mengembalikan_error() {
        let hasil = bagi(1, 0);
        assert!(hasil.is_err());
        assert_eq!(hasil.unwrap_err(), "pembagi tidak boleh nol");
    }

    #[test]
    fn rata_rata_kosong_none() {
        assert_eq!(rata_rata(&[]), None);
    }

    #[test]
    fn rata_rata_tiga_nilai() {
        let hasil = rata_rata(&[1.0, 2.0, 3.0]).unwrap();
        assert!((hasil - 2.0).abs() < f64::EPSILON);
    }

    #[test]
    #[should_panic(expected = "di luar batas")]
    fn akses_di_luar_batas_panic() {
        let data = [1, 2, 3];
        let indeks = 5;
        if indeks >= data.len() {
            panic!("indeks {indeks} di luar batas");
        }
        println!("{}", data[indeks]);
    }

    #[test]
    fn test_bisa_mengembalikan_result() -> Result<(), String> {
        let nilai = bagi(9, 3)?;
        if nilai == 3 {
            Ok(())
        } else {
            Err(format!("hasil tak terduga: {nilai}"))
        }
    }
}
