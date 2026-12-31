fn main() {
    let s1 = String::from("Munirah");

    let mut s = String::from("Munirah");

    // using reference (address) to access value of s1, valid address since the life of that reference and we cannot modify reference by default unless using mut
    let len = calculate_length(&s1);

    // mutable reference cannot be used twice, only one when assigned to a values
    change(&mut s);

    println!("The length of '{s1}' is {len}.");

    let r1 = &s;
    let r2 = &s;

    // let r3 = &mut s; will be error in here, because the references are still being used in r1 and r2 at this time
    println!("{r1} & {r2}"); // println!("{r1} & {r2} & {r3}");

    let r3 = &mut s;
}

fn calculate_length(s: &String) -> usize { // s is a reference to a string
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(" Rahmani");
}
