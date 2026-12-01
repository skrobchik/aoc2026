use std::collections::BTreeMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let encountered_ids: Vec<i64> = std::fs::read_to_string("day1.txt")?
        .lines()
        .map(|line| line.trim().parse::<i64>())
        .collect::<Result<Vec<i64>, _>>()?;

    let mut id_frequency: BTreeMap<i64, usize> = BTreeMap::new();
    for id in encountered_ids {
        *id_frequency.entry(id).or_default() += 1;
    }
    let mut id_frequency_sorted: Vec<(i64, usize)> = id_frequency.into_iter().collect();
    id_frequency_sorted.sort_by_key(|(_id, freq)| *freq);
    id_frequency_sorted.reverse();

    println!("product of three most common ids (part 1): {}", id_frequency_sorted[0].0 * id_frequency_sorted[1].0 * id_frequency_sorted[2].0);
    id_frequency_sorted.reverse();

    println!("product of three least common ids (part 2): {}", id_frequency_sorted[0].0 * id_frequency_sorted[1].0 * id_frequency_sorted[2].0);

    Ok(())
}
