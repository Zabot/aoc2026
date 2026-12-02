use std::cmp::Reverse;
use std::collections::HashMap;

pub fn day1<'a, T>(lines: T) -> (u32, u32)
where
    T: Iterator<Item = &'a str>,
{
    let mut counts = HashMap::new();
    for line in lines {
        let id = line.parse::<u32>().expect("parse");
        counts.entry(id).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|(_, c)| Reverse(*c));

    let p = |old, &(id, _)| old * id;
    (
        counts.iter().take(3).fold(1, p),
        counts.iter().rev().take(3).fold(1, p),
    )
}

#[cfg(test)]
mod test {
    use super::day1;

    #[test]
    fn test_example() {
        let data = vec![
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ];

        assert_eq!(day1(data.iter().copied()), (186276, 193050));
    }
}
