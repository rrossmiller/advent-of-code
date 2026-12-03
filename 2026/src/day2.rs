use std::{collections::HashMap, fs};

use anyhow::{Ok, Result};

pub fn run(test: bool) -> Result<()> {
    let data = get_data(test)?;
    // p1(&data);
    run1(test)?;
    p2(&data);

    Ok(())
}

fn p1(data: &Vec<char>) {
    let roygbv = "roygbv".chars().collect::<Vec<char>>();
    let mut dist = 0;
    let mut cur = 0;
    for c in data.iter() {
        if &roygbv[cur] == c {
            dist += 6;
        } else {
            while &roygbv[cur] != c {
                dist += 1;
                cur = if cur == roygbv.len() - 1 { 0 } else { cur + 1 };
            }
        }
    }
    println!("pt1: {}", dist);
}

fn p2(data: &Vec<char>) {
    let mut counter: HashMap<char, i32> = HashMap::new();
    data.iter().for_each(|e| {
        counter.insert(*e, *counter.get(&e).unwrap_or(&0) + 1);
    });

    let roygbv: Vec<char> = "roygbv".chars().collect();
    let mut dist = 0;
    let mut cur = 0;

    while !counter.is_empty() {
        let cur_char = roygbv[cur];
        let x = pop_next_best(&mut counter, cur_char);
        dist += x;
        cur = (cur + x) % roygbv.len();
    }
    println!("pt2: {}", dist);
}

fn pop_next_best(counter: &mut HashMap<char, i32>, c: char) -> usize {
    let roygbv: Vec<char> = "roygbv".chars().collect();
    // if the letter exists, use it
    if let Some(v) = counter.get(&c) {
        if *v == 1 {
            counter.remove(&c);
        } else {
            counter.insert(c, v - 1);
        }
        // println!("using {c}");
        return 6;
    }
    // else find the next best (farthest away in the roygbv order) and use it
    let next_best_idx = roygbv
        .iter()
        .enumerate()
        .filter(|(_, e)| counter.contains_key(e))
        .map(|(i, _)| i)
        .max();
    if let Some(idx) = next_best_idx {
        let next_best = roygbv[idx];
        let v = counter.get(&next_best).unwrap();
        if *v == 1 {
            counter.remove(&next_best);
        } else {
            counter.insert(next_best, v - 1);
        }
        let dist =
            (idx + roygbv.len() - roygbv.iter().position(|e| *e == c).unwrap()) % roygbv.len();
        // println!("using {next_best} ({dist})");
        return dist;
    }

    println!("no more letters to use");
    return 0;
}

fn distances() -> HashMap<char, HashMap<char, usize>> {
    let roygbv: Vec<char> = "roygbv".chars().collect();
    let mut m = HashMap::new();
    for (i, c) in roygbv.iter().enumerate() {
        let mut v = HashMap::new();
        for (j, k) in roygbv.iter().enumerate() {
            let val = if c == k {
                roygbv.len()
            } else {
                let val = (j + roygbv.len() - i) % roygbv.len();
                val
            };

            v.insert(*k, val);
        }
        m.insert(*c, v);
    }
    m
}

pub fn run1(test: bool) -> Result<()> {
    let roygbv = "roygbv".chars().collect::<Vec<char>>();
    let m = distances();
    // println!("{:?}", m);

    let data = get_data(test)?;
    // println!("{:?}", data);

    let mut dist = 0;
    let mut cur = 0;
    for c in data.iter() {
        // println!("\"{c}\" {cur}");
        let x = m.get(&roygbv[cur]).unwrap().get(c).unwrap();
        // println!("({}) {dist} + {x} = {}", roygbv[cur], dist + x);

        dist += x;
        cur = roygbv.iter().position(|e| e == c).unwrap();
    }

    println!("pt1: {}", dist);

    Ok(())
}

fn get_data(test: bool) -> Result<Vec<char>> {
    let data: Vec<char> = if test {
        // "obbvb".chars().collect()
        // "roygbv".chars().collect()
        // "vbgyor".chars().collect()
        // "vvvvvv".chars().collect()

        // "rybryb".chars().collect()
        // "vrvbvg".chars().collect()
        "roygbvroygbvroygbv".chars().collect()
    } else {
        fs::read_to_string("./data/2.txt")
            .unwrap()
            .replace("\n", "")
            .chars()
            .filter(|e| e.len_utf8() > 0)
            .collect()
    };

    Ok(data)
}
