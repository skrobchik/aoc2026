use std::collections::BTreeSet;
use std::fs::read_to_string;
use std::str::FromStr;

enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal(),
    Backspace(),
}

impl Button {
    fn push(&self, v: i64) -> i64 {
        let new_v = match self {
            Button::Append(a) =>
                if v == 0 {
                    *a
                } else {
                    10 * v + a
                },
            Button::Multiply(a) => a * v,
            Button::Divide(a) => v / a,
            Button::Replace(a, b) =>
                v.to_string().replace(&a.to_string(), &b.to_string()).parse().unwrap(),
            Button::Octal() => format!("{:o}", v).parse().unwrap(),
            Button::Backspace() => v / 10,
        };
        if new_v > 9999 {
            v
        } else {
            new_v
        }
    }
}

impl FromStr for Button {
    type Err = Box<dyn std::error::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix("[").ok_or("no [ prefix")?;
        let s= s.strip_suffix("]").ok_or("no ] suffix")?;
        if let Some(a) = s.strip_prefix("*") {
            Ok(Button::Multiply(a.parse()?))
        } else if let Some(a) = s.strip_prefix("/") {
            Ok(Button::Divide(a.parse()?))
        } else if let Some((a, b)) = s.split_once("->") {
            Ok(Button::Replace(a.parse()?, b.parse()?))
        } else if s == "oct" {
            Ok(Button::Octal())
        } else if s == "bksp" {
            Ok(Button::Backspace())
        } else {
            Ok(Button::Append(s.parse()?))
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let buttons: Vec<Button> = read_to_string("day5.txt")?.trim().split_whitespace().map(|s| Button::from_str(s.trim())).collect::<Result<Vec<_>, _>>()?;
    let mut reachable_in_at_most: Vec<BTreeSet<i64>> = vec![BTreeSet::from([0])];

    while reachable_in_at_most.len() < 3 || reachable_in_at_most[reachable_in_at_most.len()-1] != reachable_in_at_most[reachable_in_at_most.len()-2] {
        let mut reachable = reachable_in_at_most[reachable_in_at_most.len()-1].clone();
        for v in reachable_in_at_most[reachable_in_at_most.len()-1].iter() {
            for button in &buttons {
                reachable.insert(button.push(*v));
            }
        }
        reachable_in_at_most.push(reachable);
    }

    let part1: i64 = reachable_in_at_most[3].iter().sum();
    println!("part 1: {}", part1);

    let part2: i64 = reachable_in_at_most[reachable_in_at_most.len()-1].iter().sum();
    println!("part 2: {}", part2);

    Ok(())
}