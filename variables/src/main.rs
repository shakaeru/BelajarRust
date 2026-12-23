fn main() {
    // declaring constants with u32 (unsigned integer data type)
    const THREE_HOURS_IN_SECOND: u32 = 60 * 60 * 3;
    // let mut x = 5;
    // println!("The value of x is: {x}");
    // x = 6;
    // println!("The value of x is: {x}");
    let x = 5;
    let x = x + 1;
    // shadowing, the different with mut is that first variable still the same value
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}
