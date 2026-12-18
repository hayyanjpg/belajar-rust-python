# belajar-rust-python

Repository untuk pembelajaran bahasa pemrograman **Rust** dan **Python**.

## Struktur Folder

```
belajar-rust-python/
├── rust/       # Latihan dan catatan belajar Rust
├── python/     # Latihan dan catatan belajar Python
└── README.md   # Roadmap belajar dan aktivasi
```

## Roadmap

- [Roadmap Rust](rust/README.md)
- [Roadmap Python](python/README.md)

## Ringkasan Target

### Rust
1. Fondasi: sintaks, Cargo, ownership, borrowing, lifetimes
2. Konsep inti: struct, enum, pattern matching, error handling
3. Koleksi & generik: `Vec`, `HashMap`, iterator, trait
4. Konkurensi: thread, channel, async/await
5. Proyek nyata: CLI, web API, testing, publish crate

### Python
1. Fondasi: sintaks, struktur kontrol, fungsi
2. Struktur data: list, tuple, dict, set, comprehension
3. OOP & modularisasi: class, inheritance, module, exception
4. Standard library & tooling: venv, pip, pytest
5. Spesialisasi: data analysis, web dev, automation, database

## Progress Checklist (Updated: 2026-12-18)

### Python - Tahap 1 & 2 (Fondasi & Struktur Data)
- [x] 01_variabel.py - Variabel, tipe data, casting, konstanta (+ 5 latihan)
- [x] 02_percabangan.py - if/elif/else, ternary, match-case (+ 6 latihan)
- [x] 03_perulangan.py - for/while, enumerate, break/continue, nested
- [x] 04_fungsi.py - Fungsi, *args, **kwargs, default, rekursif
- [x] 05_list_dict.py - List, dict, comprehension, nested dict

### Python - Tahap 3 (OOP & Modularisasi)
- [x] 06_oop_class.py - Class, inheritance, polymorphism, ABC, composition, magic methods
- [x] 07_file_handling.py - JSON, CSV, text, binary, pathlib, context manager
- [x] 08_dekorator_generator.py - Decorator, generator, coroutine, itertools, contextlib
- [x] 09_exception_handling.py - Exception handling, try/except, raise, custom error (+ 5 latihan)
- [x] 10_module_package.py - Module, package, import, `__init__.py`, `__name__` (+ 5 latihan)
- [x] 11_testing.py - unittest, pytest, fixture, mocking, parameterize (+ 5 latihan)

### Python - Tahap 4 (Standard Library & Type Hints)
- [x] 12_stdlib_datetime.py - `datetime`, `date`, `time`, `timedelta`, `timezone`, `calendar`
- [x] 13_stdlib_regex.py - `re`: match, search, findall, sub, group, flag
- [x] 14_stdlib_collections.py - `Counter`, `defaultdict`, `deque`, `namedtuple`, `OrderedDict`
- [x] 15_type_hints.py - `typing`: `List`, `Dict`, `Optional`, `Union`, `Protocol`, `Generic`

### Python - Mini Project
- [x] 16_mini_project_kasir.py - Kasir CLI: OOP, exception, JSON, type hints, format rupiah

### Python - Tahap 5 (Spesialisasi & Tooling)
- [x] 17_data_analysis.py - `numpy`, `pandas`
- [x] 18_visualisasi.py - `matplotlib`, `seaborn`
- [x] 19_web_dev.py - `flask`, `fastapi`
- [x] 20_automasi.py - `requests`, `beautifulsoup4`
- [x] 21_database.py - `sqlite3`, SQLAlchemy
- [x] 22_async_tooling.py - `asyncio`, `aiohttp`, `mypy`, `black`, `ruff`
- [x] 23_tuple_set_unpacking.py - tuple, set, unpacking bintang, `enumerate`, `zip(strict=True)`
- [x] 24_algoritma_struktur_data.py - stack, queue, linked list, bubble/merge sort, binary search
- [x] 25_fungsional_lanjutan.py - `reduce`, `partial`, `lru_cache`, `singledispatch`, `itertools`, closure
- [x] 26_dataclass_enum_serialisasi.py - `dataclass`, `Enum`/`IntEnum`, `asdict`, JSON
- [x] 27_logging_argparse.py - `logging` dan CLI subcommand `argparse`
- [x] 28_mini_project_todo.py - Todo CLI: JSON, exception, dataclass, argparse
- [x] 29_property_based_testing.py - Hypothesis: strategy, invansi, properti sorting
- [x] 30_benchmark_timeit.py - `timeit`, `repeat`, perbandingan `+` vs `join` dan list vs set
- [x] `python/pyproject.toml` - packaging modern + simulasi publish ke TestPyPI

### Python - Tahap 6 (Konkurensi, HTTP & Profiling, 2026-11-27)
- [x] 31_threading_lock.py - `threading`, `Lock`, `queue.Queue`, `ThreadPoolExecutor`
- [x] 32_multiprocessing_pool.py - `ProcessPoolExecutor`, beban CPU-bound, guard `__main__`
- [x] 33_asyncio_gather.py - `gather`, `as_completed`, `wait_for`, `TaskGroup`
- [x] 34_http_json.py - `urllib.request`, parsing JSON, penanganan HTTP error
- [x] 35_design_pattern.py - Strategy, Factory, Observer, Singleton
- [x] 36_profiling.py - `cProfile`, `pstats`, `tracemalloc`, `perf_counter`
- [x] 37_web_scraping.py - `html.parser`, ekstraksi judul/tautan, etika scraping

### Python - Tahap 7 (Data Pipeline & Keamanan, 2026-12-06)
- [x] 38_csv_json_pipeline.py - pipeline CSV ke JSON: validasi baris, agregasi kategori, `dataclass`
- [x] 39_subprocess_os.py - `subprocess.run` (capture, timeout, error), `shutil` (copytree, make_archive, move, rmtree)
- [x] 40_secrets_hashlib.py - `hashlib` (SHA-256 teks/berkas), `hmac` + `compare_digest`, PBKDF2 bersalt, `secrets`

### Rust - Tahap 1 (Fondasi)
- [x] 01_hello_world.rs - Print, format, debug (+ 6 latihan format)
- [x] 02_variabel_mutability.rs - Mutability, shadowing, const, borrowing (+ 6 latihan)
- [x] 03_tipe_data.rs - Scalar, compound, string, casting, operator
- [x] 04_fungsi_return.rs - Function, return, expression, recursion
- [x] 05_ownership.rs - Ownership, move, clone, borrow, slice

### Rust - Tahap 2 (Konsep Inti)
- [x] 06_struct_method.rs - Struct, impl, method, builder pattern, trait impl
- [x] 07_enum_match.rs - Enum, match, guard, @binding, if let, recursive enum
- [x] 08_error_handling.rs - Result, Option, ?, custom error, combinators

### Rust - Tahap 3 (Koleksi, Iterasi, Generic)
- [x] 09_collections.rs - `Vec`, `String`, `HashMap`, `HashSet`, `BTreeMap`
- [x] 10_iterator_closure.rs - Closure, adaptor, consumer, custom `Iterator`
- [x] 11_generic_trait.rs - Generic function/struct, trait, bound, `dyn Trait`, operator overloading

### Rust - Module, Lifetime & Cargo
- [x] 12_module_cargo/ - Module system (`mod`, `use`, `pub`), nested module, Cargo project, unit test
- [x] 13_lifetime.rs - Lifetime eksplisit, elision, struct ber-lifetime, `'static`, lifetime bound

### Rust - Tahap 4 (Smart Pointer & Concurrency)
- [x] 14_smart_pointer.rs - `Box`, `Rc`, `RefCell`, `Arc`, `Weak`
- [x] 15_concurrency.rs - `thread`, `move` closure, `mpsc`, `Mutex`, `RwLock`, `Atomic`, `thread::scope`

### Rust - Testing
- [x] `12_module_cargo/src/tests_lanjutan.rs` - 13 unit test tambahan (aritmetika, geometri, teks unicode, metadata crate)
- [x] `12_module_cargo/tests/integration.rs` - 9 integration test (API publik dari luar crate)
- [x] Total test Cargo materi 12: 29 test (20 unit + 9 integration), dijalankan lewat `cargo test`

### Rust - Tahap 5 Lanjutan (2026-11-26)
- [x] `16_cli_clap.rs`, `17_web_axum.rs` - contoh CLI & web API (butuh crate eksternal)
- [x] `rust/workspace/` - Cargo workspace dengan feature flag
- [x] 18_percabangan_perulangan.rs - `if`/`else`, `loop`, `while`, `for`, labeled loop, FizzBuzz
- [x] 19_unsafe_dasar.rs - raw pointer, `MaybeUninit`, `unsafe impl`, FFI, `static mut`
- [x] 20_benchmark_optimasi.rs - `Instant`, `black_box`, `size_of`, `Vec::with_capacity`
- [x] 21_async_tokio/ - `async`/`await`, `spawn`, `join!`, channel, timeout (4 test)
- [x] 22_publish_crate/ - contoh crate + panduan `cargo publish` (3 test + 1 doctest)
- [x] 23_trait_object_dan_generic.rs - `dyn Trait`, generic bound, 3 unit test

### Rust - Tahap 8 (Macro, Testing & I/O, 2026-12-05)
- [x] 24_macros.rs - `macro_rules!`, variadic, `stringify!`
- [x] 25_unit_testing.rs - `#[cfg(test)]`, `should_panic`, test mengembalikan `Result`
- [x] 26_trait_lanjutan.rs - supertrait, associated type, blanket impl
- [x] 27_error_custom.rs - enum error, `Display`, `Error::source`, `From`, `?`
- [x] 28_file_io.rs - `File`, `BufReader`, `writeln!`, metadata
- [x] 29_thread_channel.rs - `thread::spawn`, `mpsc`, `Arc<Mutex<T>>`
- [x] 30_rc_refcell.rs - `Rc<RefCell<T>>`, `Weak`, mencegah siklus

### Rust - Tahap 9 (Konversi Tipe & Formatting, 2026-12-06)
- [x] 31_trait_konversi.rs - `From`/`Into`, `TryFrom`, `FromStr`, `AsRef`, `Deref` (5 unit test)
- [x] 32_const_generics.rs - const generics pada fungsi/struct, `Add` untuk `Vektor<N>`, matriks `<B, K> x <K, M>`, `PhantomData`
- [x] 33_trait_format.rs - `Display`/`Debug` manual, `FromStr` dengan error bersumber, `LowerHex`, format lebar/fill (7 unit test)

### Rust - Tahap 10 (Pattern Matching Lanjutan, 2026-12-18)
- [x] 34_pattern_matching_lanjutan.rs - destructuring struct, or-pattern, rentang `@`, slice pattern, `let ... else`, `matches!` (6 unit test)

### Selanjutnya (Planned)

- [~] Rust: ubah contoh `16_cli_clap.rs` dan `17_web_axum.rs` jadi project Cargo yang bisa dijalankan (rencana dicatat 2026-12-03)
- [~] Python: integrasi properti Hypothesis & benchmark timeit ke suite pytest (siap integrasi 2026-12-03)

## Cara Mulai

```bash
# Clone repository
git clone https://github.com/hayyanjpg/belajar-rust-python.git
cd belajar-rust-python

# Python: siapkan virtual environment
cd python
python -m venv .venv
.\.venv\Scripts\activate        # Windows
# source .venv/bin/activate     # Linux/macOS
pip install -r requirements.txt

# Menjalankan materi Python
python 01_variabel.py

# Menjalankan test
pytest 11_testing.py -v
```

### Rust (file latihan standalone)

Folder `rust/` berisi file `.rs` tunggal (belum berupa project Cargo), jadi bisa
langsung dikompilasi dengan `rustc`:

```bash
cd rust

# Kompilasi + jalankan satu file
rustc --edition 2021 09_collections.rs -o collections
./collections            # Windows: .\collections.exe

# Cek semua file standalone (PowerShell)
Get-ChildItem *.rs | ForEach-Object {
    rustc --edition 2021 $_.FullName -o "$env:TEMP\$($_.BaseName).exe"
}

# Materi 12 adalah project Cargo (bukan file tunggal)
cd 12_module_cargo
cargo run
cargo test
```

## Catatan

- Semua materi ditulis dengan komentar berbahasa Indonesia dan dilengkapi latihan.
- File yang dibuat saat latihan (`data_latihan/`, file sementara) sudah diabaikan
  lewat `.gitignore`.
- Materi Python 12–40 dan Rust 09–34 adalah lanjutan setelah tahap dasar.
- `rust/12_module_cargo/`, `rust/21_async_tokio/`, dan `rust/22_publish_crate/`
  adalah project Cargo; materi Rust lainnya adalah file `.rs` tunggal yang bisa
  dikompilasi dengan `rustc` (kecuali 16–17 yang berupa contoh dengan crate eksternal).
- CI GitHub Actions mengompilasi file Rust standalone, menjalankan unit test
  materi 18–20 dan 23, test Python 11 & 23, serta `cargo test` untuk semua project Cargo.

- Sesi pengembangan (2026-12-03): catatan rencana konversi contoh Rust (`16_cli_clap.rs`,
  `17_web_axum.rs`, `18_percabangan_perulangan.rs`) ke project Cargo terpisah, serta
  integrasi uji properti Hypothesis dan benchmark timeit ke suite pytest. Detail ada di
  masing-masing file materi dan sub-folder README.
