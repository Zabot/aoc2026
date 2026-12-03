use std::{collections::HashSet, iter};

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
    (to + 6 - from - 1) % 6 + 1
}

pub fn part2(program: &str) -> usize {
    let order = "oygbvr";
    let program: Vec<_> = iter::once('r')
        .chain(program.chars())
        .filter_map(|w| order.find(w))
        .collect();

    // Repeated values will always add 6 to the length
    let uniq: HashSet<_> = program.iter().collect();
    let dupes = (program.len() - uniq.len()) * 6;

    // The optimal path is to visit every waypoint in reverse order, starting with r
    let waypoints: Vec<_> = (0..6).rev().filter(|w| uniq.contains(w)).collect();

    waypoints
        .windows(2)
        .map(|w| distance(w[0], w[1]))
        .sum::<usize>()
        + dupes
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

        assert_eq!(distance(5, 0), 1);
        assert_eq!(distance(5, 1), 2);
        assert_eq!(distance(5, 2), 3);
        assert_eq!(distance(5, 3), 4);
        assert_eq!(distance(5, 4), 5);
        assert_eq!(distance(5, 5), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
