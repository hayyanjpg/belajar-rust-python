// Materi 29: Thread dan Channel
// Kompilasi: rustc --edition 2021 29_thread_channel.rs -o materi29

use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // ---------------------------------------------------- mpsc channel
    let (pengirim, penerima) = mpsc::channel();

    for id in 0..3u64 {
        let pengirim = pengirim.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(80 * id));
            pengirim
                .send(format!("pekerja-{id} selesai"))
                .expect("penerima masih hidup");
        });
    }

    // Clone terakhir harus di-drop agar loop `for` bisa berhenti.
    drop(pengirim);

    for pesan in penerima {
        println!("{pesan}");
    }

    // ---------------------------------------- Arc<Mutex<Vec>> bersama
    let data = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();

    for id in 0..4u64 {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let kuadrat = id * id;
            let mut isi = data.lock().expect("lock tidak poisoned");
            isi.push(kuadrat);
        }));
    }

    for handle in handles {
        handle.join().expect("thread tidak panic");
    }

    let mut hasil = data.lock().expect("lock tidak poisoned").clone();
    hasil.sort();
    println!("hasil kuadrat: {hasil:?}");
    println!("jumlah data  : {}", hasil.len());
}
