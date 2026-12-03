use std::collections::HashSet;

pub fn part1(program: &str) -> usize {
    // Skip the very first waypoint so its as we just finished a step there
    let mut waypoints = "roygbv".chars().cycle().skip(1);

    program.chars().fold(0, |pos, c| {
        let delta = waypoints.by_ref().take_while(|w| *w != c).count();

        // Extra +1 because we ate the last element from the previous operation
        pos + delta + 1
    })
}

fn distance(from: usize, to: usize) -> usize {
    let d = (to + 6 - from) % 6;
    if d == 0 {
        6
    } else {
        d
    }
}

pub fn part2(program: &str) -> usize {
    let order = "roygbv";
    let mut uniq: HashSet<usize> = program.chars().filter_map(|w| order.find(w)).collect();

    // Dupes can be skipped, they will always be 6
    let mut count = (program.len() - uniq.len()) * 6;

    let mut current = 0;
    while !uniq.is_empty() {
        let w = uniq
            .iter()
            .copied()
            .max_by_key(|w| distance(current, *w))
            .expect("uniq not empty");

        uniq.remove(&w);
        count += distance(current, w);
        current = w;
    }

    count
}

#[cfg(test)]
mod test {
    use crate::day2::distance;

    use super::{part1, part2};

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_distance() {
        assert_eq!(distance(0, 0), 6);
        assert_eq!(distance(0, 1), 1);
        assert_eq!(distance(0, 2), 2);
        assert_eq!(distance(0, 3), 3);
        assert_eq!(distance(0, 4), 4);
        assert_eq!(distance(0, 5), 5);

        assert_eq!(distance(3, 0), 3);
        assert_eq!(distance(3, 1), 4);
        assert_eq!(distance(3, 2), 5);
        assert_eq!(distance(3, 3), 6);
        assert_eq!(distance(3, 4), 1);
        assert_eq!(distance(3, 5), 2);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
