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