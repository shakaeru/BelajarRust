use std::io;

fn main() {
    // scalar data type
    let variable1: i32 = 32;
    let variable2: f32 = 3.2;

    // arithmetic operations
    let sum = 5 + 10;

    let difference = 12 - 2;

    let multiplication = 12 * 2;

    let quotient = 12 / 21;
    let truncated = -3 / 2;

    let remainder = 10 % 5;

    let t = true;
    let f: bool = false;

    let name: char = 'S';

    // compound data type

    //tuple - fix length
    let tup: (i32, f32, u8) = (500, 5.2, 1);

    let (x, y, z) = tup;
    println!("The value of y is: {y}");

    let var1 = tup.0;
    println!("The value of tup[0] is: {var1}");

    // array - only store same datatype, and in rust is fixed length
    // [datatype; length array] or [default_value; length array]
    let arr: [i32; 6] = [1, 2, 3, 4, 5, 6];
    let arr1 = [6; 5];

    // accessing element
    let first_arr = arr[0];

    // The array being accessed must match the length of the index in the array; otherwise, an error will be returned.

    let array = [1, 2, 3, 4, 5, 6];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = array[index];

    println!("The value of the element at index {index} is: {element}");
}
