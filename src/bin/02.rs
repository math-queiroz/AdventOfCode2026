use itertools::Itertools;

const ORDER: &str = "roygbv";

fn get_pos(c: char) -> usize {
  ORDER.chars().position(|o| o == c).expect("bad input")
}

fn get_dist(arr: &[char]) -> usize {
  if arr[0] == arr[1] {
    ORDER.len()
  } else {
    (get_pos(arr[1]) - get_pos(arr[0]) + ORDER.len()) % ORDER.len()
  }
}

#[aoc::day(02, "Fulminating Farmland")]
#[aoc::asserts("3582", "5695")]
fn main(input: String, _line_ending: &str) -> (usize, usize) {
  let parsed_data = "r".chars().chain(input.chars()).collect_vec();
  let sorted_data = parsed_data
    .clone()
    .into_iter()
    .sorted_by(|a, b| get_pos(*b).cmp(&get_pos(*a)))
    .collect_vec();
  (
    parsed_data.windows(2).map(get_dist).sum(),
    sorted_data.windows(2).map(get_dist).sum(),
  )
}
