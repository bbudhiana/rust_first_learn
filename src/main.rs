use std::range;

fn main() {
    println!("Hello, world!");
    println!("Bana Budhiana");
    println!("This is first coding")
}

#[test]
fn hello_test(){
    println!("Hello Test")
}

#[test]
fn variable_test(){
    let name = "bana budhiana";
    println!("Hello {}", name)
}

#[test]
fn variable_mutable_test(){
    let mut name = "bana budhiana";
    println!("Hello {}", name);

    //bisa diubah karena mutable
    name = "bana budhiana 2";
    println!("Hello {}", name);
}

#[test]
fn variable_mutable_static_typing(){
    let mut name: &str = "bana budhiana";
    println!("Hello {}", name);

    //tidak bisa diubah karena static typing
    //name = 10.to_string().as_str();
    name= "10";
    println!("Hello {}", name);
}

#[test]
fn variable_shadowing(){
    let name: &str = "bana budhiana";
    println!("Hello {}", name);

    //boleh diubah karena shadowing
    let name= "yoga budhiana";
    println!("Hello {}", name);
}

#[test]
fn explicit_type_variable(){
    //rust akan otomatis mendeteksi tipe data dari variable, 
    //tapi kita bisa menambahkan tipe data secara eksplisit
    let age: i32 = 20; 
    println!("Hello {}", age);

    let phi: f32 =3.14;
    println!("Hello {}", phi);

    let is_ok: bool = true;
    println!("Hello {}", is_ok);
}

#[test]
fn konversi_type_data() {

    let a: i8 = 10;
    println!("{}", a);

    let b: i16 = a as i16;
    println!("{}", b);

    let c: i32 = b as i32;
    println!("{}", c);

    //integer overflow hasilnya 0 bukan error
    let d: i64 = 1000000000;
    let e: i8 = d as i8;
    println!("{}", e);
}

#[test]
fn numeric_operator() {
    let a = 10;
    let b = 20;
    let c = a*b;

    println!("{}", c);

    //AUgmented assignment operator
    //HARUS menggunakan mutable variable
    let mut a =  10;
    //a = a + 10;
    a += 10;
    println!("{}", a);
}

#[test]
fn comparison_operator() {
    let a = 10;
    let b = 20;

    println!("{}", a==b);
    println!("{}", a!=b);
    println!("{}", a>b);
    println!("{}", a<b);
    println!("{}", a>=b);
    println!("{}", a<=b);
} 

#[test]
fn boolean_operator() {
    let a = 76;
    let b = 90;

    let lulus_absen = a >= 75;
    let lulus_nilai = b >= 80;
    let lulus_semua = lulus_absen && lulus_nilai;

    println!("Lulus : {}", lulus_semua);
}

#[test]
fn tuple_test() {
    let person: (&str, i32, bool) = ("Bana Budhiana", 20, true);
    println!("Nama : {}", person.0);
    println!("Umur : {}", person.1);
    println!("Lulus : {}", person.2);
    println!("{:?}", person); //debug print

    //destructuring tuple
    let (name, age, is_lulus) = person;
    println!("Nama : {}", name);
    println!("Umur : {}", age);
    println!("Lulus : {}", is_lulus);

    //mutable tuple
    let mut person: (&str, i32, bool) = ("Bana Budhiana", 20, true);
    person.0 = "Yoga Budhiana";
    person.1 = 21;
    person.2 = false;
    println!("{:?}", person);   
}

#[test]
fn array_test() {
    let  numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("{:?}", numbers); 

    let my_words: [&str; 3] = ["Bana", "Budhiana", "Yoga"];
    let a = my_words[0];
    let b = my_words[1];
    let c = my_words[2];
    println!("{} {} {}", a, b, c);
    println!("{:?}", my_words);

    // mutable array
    let mut mutable_numbers: [i32; 5] = [1, 2, 3, 4, 5];
    mutable_numbers[0] = 10;
    println!("{:?}", mutable_numbers);

    // array length
    let length = mutable_numbers.len();
    println!("Length : {}", length);

    // two dimensional array
    let two_dimensional_array: [[&str; 3]; 2] = [["Bana", "Budhiana", "Yoga"], ["John", "Doe", "Smith"]];
    println!("{:?}", two_dimensional_array);

    let matrix: [[i32; 3]; 2] = [
        [1, 2, 3], 
        [4, 5, 6]
    ];
    println!("{:?}", matrix);
    println!("Matrix[0][0] : {}", matrix[0][0]);
    println!("Matrix[0][1] : {}", matrix[0][1]);
    println!("Matrix[0][2] : {}", matrix[0][2]);
    println!("Matrix[1][0] : {}", matrix[1][0]);
    println!("Matrix[1][1] : {}", matrix[1][1]);
    println!("Matrix[1][2] : {}", matrix[1][2]);
    //nilai satu baris bisa diambil dengan cara slicing
    let row1 = &matrix[0];
    println!("Row 1 : {:?}", row1);  // [1, 2, 3]
    let row2 = &matrix[1];
    println!("Row 2 : {:?}", row2); // [4, 5, 6]

}

const MIN: i32 = 2;
#[test]
fn const_test() {
    const PI: f32 = 3.14;
    println!("PI : {}", PI);

    const MAX: i32 = 100;
    println!("MAX : {}", MAX);

    let result = MIN + MAX;
    println!("Result : {}", result);
}

#[test]
fn variable_scope_test() {
    let name = "Bana Budhiana";
    println!("Hello {}", name); // tertulis "Hello Bana Budhiana"

    {
        println!("Hello {}", name); // tertulis "Hello Bana Budhiana"
        let name = "Yoga Budhiana";
        println!("Hello {}", name); // tertulis "Hello Yoga Budhiana"
    }

    println!("Hello {}", name); // tertulis "Hello Bana Budhiana"
}

//variable lifetime
#[test]
fn variable_lifetime_test() {
    let name = "Bana Budhiana";
    println!("Hello {}", name); // tertulis "Hello Bana Budhiana"   
    {
        let name = "Yoga Budhiana";
        println!("Hello {}", name); // tertulis "Hello Yoga Budhiana"
    }
    println!("Hello {}", name); // tertulis "Hello Bana Budhiana"
} 

//Stack and Heap
#[test]
fn stack_and_heap() {
    function_a();
    function_b();
}

fn function_b() {
    let a =10;
    let b = String::from("Bana Budhiana");
    println!("a : {}, b : {}", a, b);
}

fn function_a() {
    let a = 10; //stack karena fixed size
    let b = String::from("Fathi Budhiana"); //heap karena dynamic size
    println!("a : {}, b : {}", a, b);
}

//String and &str
#[test]
fn string_and_str() {
    let name: &str = " Bana Budhiana "; //&str adalah string literal yang disimpan di stack
    let name_trim = name.trim(); //trim() adalah method untuk menghapus whitespace di awal dan akhir string
    println!("Name : {}", name_trim);

    // ditambahkan mut artinya variable penunjuknya boleh diarahkan ke tempat lain, 
    // tapi value yang ditunjuk tetap tidak bisa diubah karena &str adalah string literal yang disimpan di stack
    // Data "Johan Budhiana" akan berada dalam memori sampai program selesai 
    let mut username = "Johan Budhiana";
    println!("Username : {}", username); // tertulis "Username : Johan Budhiana"
    username = "John Rambo"; //&str bisa diubah karena variable mutable, sementara Johan Budhiana akan dihapus dari memory karena tidak ada variable yang mereferensikan
    println!("Username : {}", username); // tertulis "Username : John Rambo"

    /*
    jika menggunakan String, maka value yang ditunjuk bisa diubah karena String adalah string yang disimpan di heap
    jika menggunakan &str, maka value yang ditunjuk tidak bisa diubah karena &str adalah string literal yang disimpan di stack

    jadi variabel dengan tipe data &str, jika datanya diubah maka data lama tetap ada di memory sampai program selesai, 
    sedangkan variabel dengan tipe data String, jika datanya diubah maka data lama akan dihapus dari memory karena tidak ada variable yang mereferensikan
     */

    let mut username2 = String::from("Johan Budhiana");
    println!("Username2 : {}", username2); // tertulis "Username2 : Johan Budhiana"
    username2 = String::from("John Rambo"); // "Johan Budhiana" akan dihapus dari memory karena tidak ada variable yang mereferensikan
    println!("Username2 : {}", username2); // tertulis "Username2 : John Rambo"   

    // String
    // modifikasi string bisa dilakukan dengan menambahkan string baru ke string yang sudah ada,
    let mut data_name = String::from("Bana Budhiana");
    data_name.push_str(" Yoga Budhiana"); //menambahkan string ke string yang sudah ada
    println!("Data Name : {}", data_name); // tertulis "Data Name : Bana Budhiana Yoga Budhiana"

    // buat baru data string dengan ganti value lama dengan value baru
    let baban = name.replace("Bana", "Jaja");
    println!("Replace : {}", baban); // tertulis "Replace : Jaja Budhiana"

}

#[test]
fn ownership_rules() {
    let name = String::from("Bana Budhiana");
    println!("Name : {}", name); // tertulis "Name : Bana Budhiana"

    //memindahkan ownership dari variable name ke variable name2
    let name2 = name;
    println!("Name2 : {}", name2); // tertulis "Name2 : Bana Budhiana"
    //println!("Name : {}", name); // error karena ownership sudah dipindahkan ke variable name2

    //meminjam ownership dari variable name2 ke variable name3
    let name3 = &name2;
    println!("Name3 : {}", name3); // tertulis "Name3 : Bana Budhiana"
    println!("Name2 : {}", name2); // tertulis "Name2 : Bana Budhiana"

    // a tidak bisa diakses disini karena belum dideklarasikan
    let a = 10; //a bisa diakses mulai disini

    {
        // b tidak bisa diakses disini karena belum dideklarasikan
        let b = 20; //b bisa diakses mulai disini
        print!("b : {}", b); // tertulis "b : 20"
    } // scope b berakhir disini, b dihapus,  b tidak bisa diakses lagi

    print!("a : {}", a); // tertulis "a : 10" 

    // Data Copy - Stack
    // b akan buat data data baru di memory, jadi a tetap ada di memory
    let a = 10; //a bisa diakses mulai disini
    let b = a; //b bisa diakses mulai disini, a tetap bisa diakses karena tipe data i32 adalah tipe data Copy, jadi a tetap ada di memory
    println
!("a : {}, b : {}", a, b); // tertulis "a : 10, b : 10"

    //Ownership Movement - Heap
    let name = String::from("Bana Budhiana");
    
    //name2 mengambil ownership dari name, name tidak bisa diakses lagi
    let name2 = name; 

    //println!("Name : {}", name); // error karena ownership sudah dipindahkan ke variable name2
    println!("Name2 : {}", name2); // tertulis "Name2 : Bana Budhiana"
        
    //clone() membuat data baru di memory, jadi name tetap ada di memory
    let name3 = name2.clone(); //name3 mengambil ownership dari name2, name2 tetap bisa diakses karena name3 adalah data baru yang dibuat dari name2
    println!("Name2 : {}", name2); // tertulis "Name2 : Bana Budhiana"
    println!("Name3 : {}", name3); // tertulis "Name3 : Bana Budhiana"

} // scope a berakhir disini, a tidak bisa diakses lagi, a dihapus dari memory, begitu juga dengan name2 dan name3 karena sudah tidak ada variable yang mereferensikan

#[test]
fn if_expression_test() {
    let a = 10;
    let b = 20;

    if a > b {
        println!("a lebih besar dari b");
    } else if a < b {
        println!("a lebih kecil dari b");
    } else {
        println!("a sama dengan b");
    }

    //if expression bisa digunakan untuk mengembalikan nilai
    let result = if a > b {
        "a lebih besar dari b"
    } else if a < b {
        "a lebih kecil dari b"
    } else {
        "a sama dengan b"
    };

    println!("Result : {}", result);
}  

#[test]
fn loop_expression_test() {
    let mut a = 10;

    loop {
        println!("a : {}", a);
        a -= 1;
        if a == 0 {
            break;
        }
    }

    //loop expression bisa digunakan untuk mengembalikan nilai
    let mut b = 10;
    let result = loop {
        println!("b : {}", b);
        b -= 1;
        if b == 0 {
            break "b sudah habis"; //mengembalikan nilai dari loop expression
        }
    };

    println!("Result : {}", result);

    //loop label bisa digunakan untuk keluar dari loop yang lebih dalam
    let  c = 10;
    // beri nama loop dengan 'outer, sehingga bisa keluar dari loop outer
    'outer: loop {
        let mut d = 10;
        loop {
            println!("c : {}, d : {}", c, d);
            d -= 1;
            if d == 0 {
                break 'outer; //keluar dari loop outer
            }
        }
    }
}   

#[test]
fn while_expression_test() {
    let mut a = 10;

    while a > 0 {
        println!("a : {}", a);
        a -= 1;
    }

    //while expression bisa digunakan untuk mengembalikan nilai
    let mut b = 10;
    let result = while b > 0 {
        println!("b : {}", b);
        b -= 1;
    };

    println!("Result : {:?}", result); //result adalah unit type karena while expression tidak mengembalikan nilai

    // break dan continue bisa digunakan untuk keluar dari while loop atau melanjutkan ke iterasi berikutnya
    let mut c = 10;
    while c > 0 {
        println!("c : {}", c);
        c -= 1;
        if c == 5 {
            println!("c adalah 5, lanjut ke iterasi berikutnya");
            continue; //melanjutkan ke iterasi berikutnya   
        }
        if c == 2 {
            println!("c adalah 2, keluar dari while loop");
            break; //keluar dari while loop
        }   
    }
}

#[test]
fn array_iteration_test() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];

    //iterasi array menggunakan for loop
    for i in 0..numbers.len() {
        println!("numbers[{}] : {}", i, numbers[i]);
    }

    //iterasi array menggunakan for loop dengan iter()
    for (i, value) in numbers.iter().enumerate() {
        println!("numbers[{}] : {}", i, value);
    }

    //iterasi array menggunakan while loop
    let mut i = 0;
    while i < numbers.len() {
        println!("numbers[{}] : {}", i, numbers[i]);
        i += 1;
    }

    //iterasi array menggunakan while index
    let array_of_data: [&str; 5] = ["Bana", "Budhiana", "Yoga", "Fathi", "Johan"];
    let mut index = 0;
    while index < array_of_data.len() {
        println!("array_of_data[{}] : {}", index, array_of_data[index]);
        index += 1; 
    }

    //iterasi array menggunakan for loop dengan iter()
    for value in array_of_data.iter() {
        println!("array_of_data : {}", value);
    }
}

#[test]
fn for_loop_range_test() {
    //for loop dengan range
    for i in 0..10 {
        println!("i : {}", i);
    }

    //for loop dengan range menggunakan array
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    let range = 0..numbers.len();
    println!("Start : {}, End : {}", range.start, range.end); //Start : 0, End : 5
    for i in range {
        println!("numbers[{}] : {}", i, numbers[i]);
    }

    //string
    let array_of_data: [&str; 5] = ["Bana", "Budhiana", "Yoga", "Fathi", "Johan"];
    let range = 0..array_of_data.len();
    println!("Start : {}, End : {}", range.start, range.end); //Start : 0, End : 5
    for i in range {
        println!("array_of_data[{}] : {}", i, array_of_data[i]);
    }

    //range inclusive
    for i in 0..=10 {
        println!("i : {}", i);
    }

    //range inclusive dengan array string
    let array_of_data: [&str; 5] = ["Bana", "Budhiana", "Yoga", "Fathi", "Johan"];
    let range = 0..=array_of_data.len();

    //liat ada perbedaan antara range.start() dan range.end() - inclusive 
    //dengan range.start dan range.end - exclusive
    println!("Start : {}, End : {}", range.start(), range.end()); 
    for i in range {
        println!("array_of_data[{}] : {}", i, array_of_data[i]);    
    }
}

//FUNCTIONS
fn say_goodbye(first_name: &str, last_name: &str) {
    println!("Goodbye {}, {}", first_name, last_name);
}

#[test]
fn function_test() {
    say_goodbye("Bana", "Budhiana");
    say_goodbye("John", "Rambo");
}