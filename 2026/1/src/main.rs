use std::fs::File;
use anyhow::Result;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn part1(line: &str, count: &mut HashMap<u16,u32>) -> Result<()> {
    let id = line.parse::<u16>()?;
    match count.get_mut(&id) {
        Some(record) => {*record += 1},
        None => {count.insert(id, 1);}
    };
    Ok(())
}

fn part2(line: &str) -> u64 {
    todo!()
}

fn main() -> Result<()> {
    let mut reader = BufReader::new(File::open("./input.txt")?);
    let mut line = String::new();
    let mut count: HashMap<u16, u32> = HashMap::new();
    while reader.read_line(&mut line)? != 0 {
        part1(&line.trim_end(), &mut count)?;
        line.clear();
    }
    println!("{}", get_three_biggest_multiply(count)?);
    Ok(())
}

fn get_three_biggest_multiply(count: HashMap<u16, u32>) -> Result<u32> {
    let mut sorted: Vec<_> = count.into_iter().collect();
    sorted.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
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
