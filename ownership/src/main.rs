// s doesn't valid in here cause still undeclared
fn main() {
    // s valid on main function until the end of }
    let s = "hello";

    // takes_ownership(s); // s moved from this function and no longer valid here

    // let s1 = gives_ownership(); // s1 = yours given ownership by function and returned that value to s1

    // let s2 = String::from("hello"); // s2 declared

    // let s3 = takes_and_gives_back(s2); // s2 moved to that function and s2 value goes to s3

    let mut name = String::from("Munirah");
    // rust dropping previous name from memory
    // name = String::from("Muni");
    let name1 = name.clone();
    // name.push_str(" Rahmani");

    let x = 5;
    let y = x;

    makes_copy(x); // x is still can be used on this function because that data type have Copy trait

    println!("name = {name} | name1 = {name1}");

    let s1 = String::from("hello");

    // rust allowing returning value using tuple
    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
}
// rust call drop functions
// s no longer valid
// s3 dropped, s2 nothing happen because moved to s3, s1 dropped

fn takes_ownership(some_string: String) { // some_string going on this scope
    println!("{some_string}");
}
// some_string dropped by rust

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}

fn gives_ownership() -> String {
    let some_string = String::from("yours");

    some_string
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();

    (s, length)
}
