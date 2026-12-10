fn minimize(barcode: &str) -> usize {
    let barcode: Vec<_> = barcode.chars().collect();

    'outer: for i in 0..barcode.len() {
        let mut chars = vec!['?'; i + 1];
        for chunk in barcode.chunks(i + 1) {
            for (i, is) in chunk.iter().copied().enumerate() {
                match (chars.get_mut(i).unwrap(), is) {
                    (_, '?') => continue,
                    (was, is) if *was == is => continue,
                    (was @ '?', is) => {
                        *was = is;
                        continue;
                    }
                    _ => continue 'outer,
                }
            }
        }

        return i + 1;
    }

    barcode.len()
}

pub fn part1<'a, T>(barcodes: T) -> usize
where
    T: Iterator<Item = &'a str>,
{
    barcodes.map(|b| minimize(b)).sum()
}

pub fn part2<'a, T>(barcodes: T) -> usize
where
    T: Iterator<Item = &'a str>,
{
    minimize(&barcodes.collect::<Vec<_>>().join(""))
}

#[cfg(test)]
mod test {
    use super::{minimize, part1, part2};

    #[test]
    fn test_minimize() {
        assert_eq!(minimize("rgbrgbrgbr"), 3);
        assert_eq!(minimize("?rv"), 2);
        assert_eq!(minimize("o??v???y"), 5);
        assert_eq!(minimize("??bg?v??"), 4);
        assert_eq!(minimize("??b?????"), 1);
        assert_eq!(minimize("???"), 1);
    }

    #[test]
    fn test_part1() {
        let codes = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ];
        assert_eq!(part1(codes.iter().copied()), 16);
    }

    #[test]
    fn test_part2() {
        let codes = [
            "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??",
            "?y??v?or", "????r?o", "??", "?????", "?r??v?r",
        ];

        assert_eq!(part2(codes.iter().copied()), 16);
    }
}
