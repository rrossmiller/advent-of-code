use std::{collections::HashMap, fs};

use anyhow::{Ok, Result};

pub fn run(test: bool) -> Result<()> {
    let data = get_data(test)?;
    let mut counter: HashMap<i32, i32> = HashMap::new();
    data.iter().for_each(|e| {
        let n: i32 = e.parse().unwrap();
        counter.insert(n, *counter.get(&n).unwrap_or(&0) + 1);
    });
    let mut counter: Vec<(i32, i32)> = counter.iter().map(|(k, v)| (*k, *v)).collect();
    counter.sort_by_key(|(_, v)| -*v);
    let prd: i32 = counter[..3].iter().map(|(a, _)| a).product();
    println!("part 1: {}", prd);

    let prd: i32 = counter[counter.len() - 3..]
        .iter()
        .map(|(a, _)| a)
        .product();
    println!("part 2: {}", prd);

    Ok(())
}

fn get_data(test: bool) -> Result<Vec<String>> {
    let data: Vec<String> = if test {
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        .split("\n")
        .map(|e| e.to_string())
        .collect()
    } else {
        fs::read_to_string("./data/1.txt")
            .unwrap()
            .split("\n")
            .filter_map(|e| {
                if e.len() > 0 {
                    Some(e.to_string())
                } else {
                    None
                }
            })
            .collect()
    };

    Ok(data)
}
