use itertools::Itertools;

#[aoc::day(03, "Foggy Forest")]
#[aoc::asserts("309", "1321")]
fn main(input: String, line_ending: &str) -> (usize, usize) {
  let data = input
    .split(line_ending)
    .map(|l| l.chars().map(|c| c == '#').collect_vec())
    .collect_vec();
  let trees = data
    .iter()
    .enumerate()
    .flat_map(|(y, row)| {
      row.iter().enumerate().filter_map(move |(x, &t)| t.then_some((x, y)))
    })
    .collect_vec();
  let (sy, sx) = (data.len(), data[0].len());

  let (mut aligned_count, mut rotated_count) = (0, 0);
  let at = |x: usize, y: usize| x < sx && y < sy && data[y][x];
  // each square has exactly one side vector with dx > 0, dy >= 0
  for &(x, y) in &trees {
    for &(x2, y2) in &trees {
      if x2 <= x || y2 < y {
        continue;
      }
      let (dx, dy) = (x2 - x, y2 - y);
      if at(x2.wrapping_sub(dy), y2 + dx) && at(x.wrapping_sub(dy), y + dx) {
        if dy == 0 {
          aligned_count += 1
        } else {
          rotated_count += 1
        }
      }
    }
  }
  (aligned_count, aligned_count + rotated_count)
}
