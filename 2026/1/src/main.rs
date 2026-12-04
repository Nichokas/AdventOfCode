use anyhow::Result;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn count(line: &str, count: &mut HashMap<u16, u32>) -> Result<()> {
    let id = line.parse::<u16>()?;
    match count.get_mut(&id) {
        Some(record) => *record += 1,
        None => {
            count.insert(id, 1);
        }
    };
    Ok(())
}

fn main() -> Result<()> {
    let mut reader = BufReader::new(File::open("./input.txt")?);
    let mut line = String::new();
    let mut storage: HashMap<u16, u32> = HashMap::new();
    while reader.read_line(&mut line)? != 0 {
        count(&line.trim_end(), &mut storage)?;
        line.clear();
    }
    println!("Part one: {}", get_three_biggest_multiply(&storage)?);
    print!("Part two: {}", get_three_smallest_multiply(storage)?);
    Ok(())
}

fn get_three_biggest_multiply(count: &HashMap<u16, u32>) -> Result<u32> {
    let mut sorted: Vec<_> = count.into_iter().collect();
    sorted.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    Ok(sorted.iter().take(3).map(|&(id, _)| *id as u32).product())
}

fn get_three_smallest_multiply(count: HashMap<u16, u32>) -> Result<u32> {
    let mut sorted: Vec<_> = count.into_iter().collect();
    sorted.sort_by_key(|&(_, n)| n);
    Ok(sorted.iter().take(3).map(|&(id, _)| id as u32).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
