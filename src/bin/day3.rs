use std::collections::BTreeSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string("day3.txt")?;
    let rows = input.trim().lines();
    let mut forest: Vec<Vec<bool>> = Vec::new();
    let mut trees: Vec<(usize, usize)> = Vec::new();
    for (i, row) in rows.enumerate() {
        forest.push(vec![false; row.len()]);
        for (j, c) in row.trim().chars().enumerate() {
            if c == '#' {
                trees.push((i, j));
                forest[i][j] = true;
            }
        }
    }
    let trees = trees;

    let is_tree = |i: isize, j: isize| {
        if i < 0 || j < 0 { return false }
        forest.get(i as usize).and_then(|row| row.get(j as usize)).and_then(|c| Some(*c)).unwrap_or(false)
    };

    let mut square_counter = 0;
    for (_top_left, &(i0, j0)) in trees.iter().enumerate() {
        for square_size in 1..forest.len() as isize {
            let i0 = i0 as isize;
            let j0 = j0 as isize;
            let i1 = i0 + square_size;
            let j1 = j0 + square_size;
            if is_tree(i0, j0) && is_tree(i0, j1) && is_tree(i1, j0) && is_tree(i1, j1) {
                square_counter += 1;
            }
        }
    }

    println!("part 1: {}", square_counter);

    let mut squares = BTreeSet::new();
    for (_top_left, &(i0, j0)) in trees.iter().enumerate() {
        for a in 0..forest.len() as isize {
            for b in 0..forest.len() as isize {
                if a + b == 0 {
                    continue
                }
                let i0 = i0 as isize;
                let j0 = j0 as isize;
                if is_tree(i0, j0) && is_tree(i0+a, j0+b) && is_tree(i0+a+b, j0+b-a) && is_tree(i0+b, j0-a) {
                    let mut square = [(i0, j0), (i0+a, j0+b), (i0+a+b, j0+b-a), (i0+b, j0-a)];
                    square.sort();
                    squares.insert(square);
                }
            }
        }
    }

    println!("part 2: {}", squares.len());

    Ok(())
}
