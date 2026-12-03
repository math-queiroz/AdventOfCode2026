use itertools::Itertools;

#[aoc::day(01, "Dusty Shed")]
#[aoc::asserts("164978112", "115458408")]
fn main(input: String, line_ending: &str) -> (u32, u32) {
  let f = input
    .split(line_ending)
    .map(|n| n.parse::<u32>().expect("bad input"))
    .counts()
    .iter()
    .sorted_by_key(|e| e.1)
    .map(|(k, _)| *k)
    .collect_vec();
  (f[f.len() - 3..].iter().product(), f[..3].iter().product())
}
