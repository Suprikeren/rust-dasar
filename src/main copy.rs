fn main() {
    println!("Hello, world!");
    // variable di rust immutable secara default => artinya gak bisa diubah lagi nilainya
    let x = 5;
        // x = 6; // nilai x gak bisa di ubah karena secara defult bersifat immutable
      println!("{}", x);
    //   tambahkan mut di depat variable agar bersifat mutable misal let mut x = 5
    // variable konstanta
    const MAX_POINT: u32 = 100_000;
    println!("{}", MAX_POINT);
    // tipe data
    // Scalar/Primitif Types: integers, floating-point, boolean, characters:
    let a: i32 = 42; //integer 32 bit signed // bisa minus
    let b:f64 = 3.14; // floating-point 64-bit
    let c:bool = true;// boolean
    let d:char = 's'; //hanya boleh satu karakter tunggal saja ketika menggunakna tipe char dan jangan pakai ("") tapi pakai ('')
    let e: u32 = 42; // unsigned integer 32-bit signed // gak bisa minus
    // Compound Types: tuples, arrays.
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup ;// destructing
    println!("{}", tup.0); //500

    let arr = [1,2,3];
    let first = arr[0];
    // tuple merupakan tipe data yang isinya koleksi dari banyak data atau value,
    //  yang bisa jadi tiap value tersebut tipe dtanya berbeda satu sama lain. 
    // Tuple biasa digunakan untuk menampung data hetegogeneous atau campuran

    // control flow // perkondidian dan perulangan
    // if expression
    let numbers = 6;
      if numbers % 2 == 0 {
        println!("genap");
    } else {
        println!("ganjil");
    }
    // Loop
    loop {
        println!("ini infinity loop");
        break;
    }
    // while condition 
    let mut i = 1;
    while i <= 5 {
        println!("Angka: {}", i);
        i += 1;
    }
    
    // for element
    let arr = [10, 20, 30, 40];

    // .iter() digunakan untuk mengambil tiap elemen dari array secara berurutan.
    for element in arr.iter() {
        println!("Angka: {}", element);
    }

    // ownership
    // setiap nilai di Rust memiliki owner.
    // Hanya satu waktu owner pada satu waktu.
    // Ketika owner keluar dari scope, nilai akan di-drop

    // 
    // let s1 = String::from("hello");
    // let s2 = s1; // s1 tidak valid lagi (move semantic)
    // println!("{}", s1); //error

    // Clone untuk deep copy:
    let s1 = String::from("hello");
    let s2 = s1.clone(); // s1 masih valid
    println!("{}", s1);

    // Borrowing
    // meminjam nilai tanpa mengambil ownership.
    // references immutable secara default.
        // tulis kode disini
    // mutable references:
        // tulis kode disini
    // Aturan:
    // a. Hanya satu mutable reference dalam satu scope
    // b. Banyak immutable references, tetapi tidak bisa bersamaan dgn mutable

}
