use std::collections::BTreeMap;

fn is_solution(program: &str, barcode: &str) -> bool {
    let mut question_mark_resolutions: BTreeMap<usize, char> = BTreeMap::new();
    for ((i_program, c_program), c_barcode) in  program.chars().into_iter().enumerate().cycle().zip(barcode.chars()) {
        if c_program != '?' && c_barcode != '?' && c_program != c_barcode {
            return false;
        }
        if c_program == '?' && c_barcode != '?' {
            if let Some(existing_resolution) = question_mark_resolutions.get(&i_program) && existing_resolution != &c_barcode {
                return false;
            }
            question_mark_resolutions.entry(i_program).or_insert(c_barcode);
        }
    }
    true
}

fn shortest_solution(barcode: &str) -> usize {
    for l in 1..=barcode.len() {
        
        if is_solution(&barcode[..l], barcode) {
            return l;
        }
    }
    unreachable!("any barcode is always a solution for itself: {}", barcode)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string("day4.txt")?;
    let barcodes = input.trim().lines().map(|line| line.trim());
    let min_instructions: usize = barcodes.clone().map(shortest_solution).sum();
    println!("part 1: {}", min_instructions);

    let one_big_barcode: String = barcodes.collect();
    println!("part 2: {}", shortest_solution(&one_big_barcode));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_solution() {
        assert!(is_solution("b?rg??yy", "b?rg??yy"));
    }
}
