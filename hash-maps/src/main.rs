use std::collections::HashMap;

fn main() {
    basics();
    updating_hash_maps();
}

fn basics() {
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");

    // copied gets an Option<i32>, and unwrap to handle no entry
    let score = scores.get(&team_name).copied().unwrap_or(0);
    println!("{}", score);

    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name and field_value are invalid at this point, try using them and
    // see what compiler error you get!
    // this is due to ownership - types with the Copy trait will copy into the hash map
    // but String will move the actual value, and the hash map will own it
}

fn updating_hash_maps() {
    let mut scores = HashMap::new();

    // direct overwrite
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25);
    println!("{scores:?}");

    // adding a key-value only if key not already present
    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);
    // yellow adds a new entry, blue exists so it does not
    println!("{scores:?}");

    // updating existing value for key
    let text = "hello world wonderful world";

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{map:?}");
}
