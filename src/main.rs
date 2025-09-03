use std::fs::File;
use std::io::{self, Read};

// Fungsi dengan Result: membaca isi file sebagai String
fn baca_file(nama: &str) -> Result<String, io::Error> {
    let mut file = File::open(nama)?; // ? akan return Err jika gagal
    let mut isi = String::new();
    file.read_to_string(&mut isi)?;
    Ok(isi)
}

// Fungsi dengan Option: mencari nilai di vector
fn cari_angka(v: &Vec<i32>, target: i32) -> Option<usize> {
    for (i, val) in v.iter().enumerate() {
        if *val == target {
            return Some(i);
        }
    }
    None
}

// Fungsi yang menggunakan panic! jika index tidak valid
fn ambil_angka(v: &Vec<i32>, index: usize) -> i32 {
    if index >= v.len() {
        panic!("Index {} di luar batas!", index);
    }
    v[index]
}

fn main() {
    println!("Contoh Error Handling di Rust");

    // --- Result + ? ---
	// pindahkan contoh file.txt di folder sample contoh.txt atau buat sendiri contoh.txt di folder project Rust(di samping Cargo.toml dan folder src). agar erornya hilang
    match baca_file("contoh.txt") {
        Ok(isi) => println!("Isi file:\n{}", isi),
        Err(e) => println!("Gagal membaca file: {}", e),
    }

    // --- Option ---
    let data = vec![10, 20, 30, 40];
    let target = 30;
    match cari_angka(&data, target) {
        Some(i) => println!("Angka {} ditemukan di index {}", target, i),
        None => println!("Angka {} tidak ditemukan", target),
    }

    // --- panic! ---
	// ubah index `let i = 10;` menjadi angka yang valid (misal `i = 2`) agar tidak `panic!`
    let i = 10;
    println!("Angka di index {} adalah: {}", i, ambil_angka(&data, i));

    // --- unwrap() ---
    let hasil = Some("Rustacean");
    println!("Unwrap hasil: {}", hasil.unwrap());

    // --- expect() ---
    let hasil_lain = Some("Belajar Rust");
    println!("Expect hasil: {}", hasil_lain.expect("Harus ada nilai!"));
}
