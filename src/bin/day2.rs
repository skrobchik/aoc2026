use std::collections::BTreeMap;

fn part1(program: Vec<char>) {
    let mut curr_waypoint = 'r';
    let mut total_distance = 0;

    let mut move_until_next_waypoint = |waypoint: char| {
        loop {
            curr_waypoint = match curr_waypoint {
                'r' => 'o',
                'o' => 'y',
                'y' => 'g',
                'g' => 'b',
                'b' => 'v',
                'v' => 'r',
                _ => panic!(),
            };
            total_distance += 1;
            if curr_waypoint == waypoint {
                break;
            }
        }
    };

    for waypoint in program {
        move_until_next_waypoint(waypoint);
    }

    println!("part 1: {}", total_distance);
}

fn part2(program: Vec<char>) {
    let mut color_freq: BTreeMap<char, usize> = BTreeMap::new();
    for c in program {
        *color_freq.entry(c).or_default() += 1;
    }
    let mut new_program = Vec::new();
    for c in "rvbgyo".chars() {
        for _ in 0..color_freq.get(&c).copied().unwrap_or_default() {
            new_program.push(c);
        }
    }
    part1(new_program);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string("day2.txt")?;
    let program: Vec<char> = input.trim().chars().collect();

    part1(program.clone());
    part2(program);

    Ok(())
}
