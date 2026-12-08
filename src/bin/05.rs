use itertools::Itertools;
use std::collections::VecDeque;

#[rustfmt::skip]
#[derive(Debug)]
enum FMWButton { NUM(usize), MUL(usize), DIV(usize), SET(String, String), OCT, DEL }

fn press_buttons(seen: &mut [bool], buttons: &Vec<FMWButton>) -> usize {
  let mut max_three = 0;
  let mut queue = VecDeque::from([(0, 0)]);
  seen[0] = true;
  while let Some((num, depth)) = queue.pop_front() {
    for b in buttons {
      let out = match (num == 0, b) {
        (true, FMWButton::NUM(n)) => *n,
        (_, FMWButton::SET(a, b)) => num.to_string().replace(a, b).parse().unwrap(),
        (true, _) => num,
        (_, FMWButton::NUM(n)) => num * 10 + n,
        (_, FMWButton::MUL(n)) => num * n,
        (_, FMWButton::DIV(n)) => num.div_euclid(*n),
        (_, FMWButton::OCT) => format!("{:o}", num).parse().unwrap(),
        (_, FMWButton::DEL) => num.div_euclid(10),
      };
      if out < 10000 && !seen[out] {
        seen[out] = true;
        if depth < 3 {
          max_three += out;
        }
        queue.push_back((out, depth + 1));
      }
    }
  }
  max_three
}

#[aoc::day(05, "Rhythmic Factory")]
#[aoc::asserts("24710", "41211994")]
fn main(input: String, _le: &str) -> (usize, usize) {
  let data = &input
    .split(" ")
    .map(|s| s.as_bytes())
    .map(|b| match (b[1], b[2]) {
      (b'*', _) => FMWButton::MUL((b[2] - b'0') as usize),
      (b'/', _) => FMWButton::DIV((b[2] - b'0') as usize),
      (_, b'-') => FMWButton::SET((b[1] - b'0').to_string(), (b[4] - b'0').to_string()),
      (b'o', _) => FMWButton::OCT,
      (b'b', _) => FMWButton::DEL,
      _ => FMWButton::NUM((b[1] - b'0') as usize),
    })
    .collect_vec();

  let mut seen = [false; 10000];

  (
    press_buttons(&mut seen, &data),
    seen
      .iter()
      .enumerate()
      .filter_map(|(i, v)| if *v { Some(i) } else { None })
      .sum(),
  )
}
