use std::collections::HashSet;

#[derive(Clone, Copy)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    ToOctal,
    Backspace,
    Noop,
}

fn apply_button(n: u32, button: &Button) -> u32 {
    match button {
        Button::Append(b) if n == 0 => *b,
        Button::Append(b) => n * 10 + b,
        Button::Multiply(b) => n * b,
        Button::Divide(b) => n / b,
        Button::Replace(from, to) => n
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Button::ToOctal => format!("{n:o}").parse().unwrap(),
        Button::Backspace => n / 10,
        Button::Noop => n,
    }
}

fn part1(buttons: &[Button]) -> u32 {
    let mut seen = HashSet::new();
    for b1 in buttons {
        for b2 in buttons {
            for b3 in buttons {
                let r = [b1, b2, b3].iter().copied().fold(0, apply_button);
                seen.insert(r);
            }
        }
    }

    seen.iter().sum()
}

fn part2(buttons: &[Button]) -> u32 {
    let mut seen = HashSet::new();

    let mut edge = vec![0];
    while let Some(n) = edge.pop() {
        for b in buttons.iter() {
            let next = apply_button(n, b);

            if next > 9999 {
                continue;
            }

            if seen.insert(next) {
                edge.push(next);
            }
        }
    }

    seen.iter().sum()
}

#[cfg(test)]
mod test {
    use super::apply_button;

    use super::{part1, part2, Button};

    #[test]
    fn test_part1() {
        let buttons = [
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::ToOctal,
            Button::Backspace,
            Button::Noop,
        ];

        assert_eq!(part1(&buttons), 4268);
        assert_eq!(part2(&buttons), 35332647);
    }

    #[test]
    fn test_buttons() {
        assert_eq!(apply_button(0, &Button::Append(9)), 9);
        assert_eq!(apply_button(9, &Button::Append(9)), 99);
        assert_eq!(apply_button(9, &Button::Multiply(2)), 18);
        assert_eq!(apply_button(9, &Button::Divide(2)), 4);
        assert_eq!(apply_button(919, &Button::Replace(9, 2)), 212);
        assert_eq!(apply_button(8, &Button::ToOctal), 10);
        assert_eq!(apply_button(99, &Button::Backspace), 9);
    }
}
