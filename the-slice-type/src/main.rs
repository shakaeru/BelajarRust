fn main() {
    let mut s = String::from("Munirah Rahmani");

    // string slices [starting index...ending index]
    let muni = &s[0..6];

    let word = first_word(&s);

    s.clear(); // empties the string, equal to ""

    // s is no longer valid in here and word invalid

    let a = [1, 2, 3, 4, 5, 6];

    let slice = &a[1..4];
}

fn first_word(s: &String) -> &str {
    // converting String into bytes of array use as_bytes()
    let bytes = s.as_bytes();

    // return elemen from s using iter() as collection and wrapped by enumerate() as tuple
    for (i, &item) in bytes.iter().enumerate() {
        if == b' ' {
            return &s[0..i];
        }
    }

    &s[..];
}
