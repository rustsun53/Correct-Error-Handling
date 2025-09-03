# Error Handling Example

Contoh proyek Rust yang memperlihatkan cara menangani error dengan benar menggunakan:

- ✅ `Result<T, E>`
- ✅ `Option<T>`
- ✅ `panic!()`
- ✅ `unwrap()` dan `expect()`
- ✅ `?` operator

## Struktur

- `main.rs` — Berisi semua contoh kode


## Apa yang Ditunjukkan?

| Konsep      | Penjelasan                                        |
|-------------|---------------------------------------------------|
| `Result`    | Digunakan untuk operasi seperti membuka file      |
| `Option`    | Digunakan untuk pengecekan data dalam vector      |
| `panic!()`  | Untuk error fatal (contoh: index tidak valid)     |
| `unwrap()`  | Mengambil nilai langsung (panic jika None)        |
| `?` operator| Mempermudah propagasi error dari fungsi           |

## Catatan Tambahan

- File `contoh.txt` harus berada di folder project agar `baca_file()` tidak gagal. (buat file bernama contoh.txt di dalam folder correcr-eror-handling)
- Kamu bisa ubah index `let i = 10;` menjadi angka yang valid (misal `i = 2`) agar tidak `panic!`.


### Referensi
Rust Book - Error Handling
Rust By Example - Error Handling

###Lisensi
MIT