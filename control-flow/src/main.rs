fn main() {
    // if expression

    let number = 2;

    // the given expression must be true or false (boolean)
    if number < 3 {
        println!("Condition was true");
    } else if number == 0 {
        println!("That zero number");
    } else {
        println!("Condition was false");
    }

    // using if expression on let (variable)
    let condition = true;
    let number1 = if condition { 5 } else { 6 };

    let mut counter = 0;
    let result = loop {
        counter += 1;

        if counter == 10 {
            // breaking the loop and multiple the counter with 2
            break counter * 2;
        }
    };

    println!("The result is {result}");

    let mut count1 = 0;
    // loop label begin with '
    'counting_up: loop {
        println!("count1 = {count1}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count1 == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count1 += 1;
    }

    println!("End count1 = {count1}");

    // while loop

    let mut number = 6;

    while number != 0 {
        println!("{number}");

        number -= 1;
    }

    println!("LIFTOFF!!!");

    // using for loop in collection

    let array = [10, 20, 30, 40, 50];

    for numbers in array {
        println!("the value is: {numbers}");
    }

    // .rev() is method for reversing number/char, (1..4) is range 1(inclusive) - 4

    for numbers in (1..4).rev() {
        println!("{numbers}");
    }
}
