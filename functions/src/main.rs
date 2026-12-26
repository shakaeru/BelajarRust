// a function returning a value on rust, is using -> and function datatype that returning
fn five() -> i32 {
    5
}

fn main() {
    println!("Hello, world!");

    // rust doesnt care where we define function but only that defined can be seen by the caller
    another_function();

    sum(3, 4);

    // statment
    let y = {
        // expression for redefine new value to y, assigning a value from x
        let x = 3;
        x + 1
    };

    println!("The value of y is: {y}");

    let five = five();
    println!("The value of five is: {five}");
}

fn another_function() {
    println!("Another Function.")
}

// declaring parameter from function with data type
fn sum(x: i32, y: i32) {
    let result = x + y;
    println!("The result from {x} + {y} = {result}");
}
