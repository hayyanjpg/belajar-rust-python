// Materi 30: Rc, RefCell, dan Weak
// Kompilasi: rustc --edition 2021 30_rc_refcell.rs -o materi30

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Node pohon dengan referensi ke induk memakai `Weak` agar tidak terjadi siklus.
#[derive(Debug)]
struct Node {
    nilai: i32,
    anak: Vec<Rc<RefCell<Node>>>,
    induk: Option<Weak<RefCell<Node>>>,
}

fn main() {
    // ------------------------------------------- shared ownership (Rc)
    let akar = Rc::new(RefCell::new(Node {
        nilai: 1,
        anak: Vec::new(),
        induk: None,
    }));

    let anak = Rc::new(RefCell::new(Node {
        nilai: 2,
        anak: Vec::new(),
        induk: Some(Rc::downgrade(&akar)),
    }));

    akar.borrow_mut().anak.push(Rc::clone(&anak));

    println!("strong count akar: {}", Rc::strong_count(&akar));
    println!("strong count anak: {}", Rc::strong_count(&anak));

    // ------------------------------------- mutasi lewat RefCell::borrow_mut
    anak.borrow_mut().nilai = 20;

    {
        let akar_pinjam = akar.borrow();
        for anak in &akar_pinjam.anak {
            let anak_pinjam = anak.borrow();
            let induk_nilai = anak_pinjam
                .induk
                .as_ref()
                .and_then(|lemah| lemah.upgrade())
                .map(|induk| induk.borrow().nilai);

            println!(
                "anak nilai={} | induk nilai={:?}",
                anak_pinjam.nilai, induk_nilai
            );
        }
    }

    // ---------------------------------------------- Weak mencegah siklus
    drop(akar);
    println!(
        "setelah akar di-drop, strong count anak: {}",
        Rc::strong_count(&anak)
    );
    println!("anak tetap hidup karena masih dipegang variabel lokal `anak`.");

    // ---------------------------------------- contoh counter bersama
    let counter = Rc::new(RefCell::new(0));
    let salinan = Rc::clone(&counter);

    *counter.borrow_mut() += 5;
    *salinan.borrow_mut() += 7;

    println!("nilai counter akhir: {}", counter.borrow());
}
