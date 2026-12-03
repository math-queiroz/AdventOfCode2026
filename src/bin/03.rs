use itertools::Itertools;

#[aoc::day(03, "Foggy Forest")]
#[aoc::asserts("309", "1321")]
fn main(input: String, line_ending: &str) -> (usize, usize) {
  let mut trees: Vec<(usize, usize)> = vec![];
  let data = input
    .split(line_ending)
    .enumerate()
    .map(|(y, l)| {
      l.chars()
        .enumerate()
        .map(|(x, c)| {
          trees.push((x, y));
          c == '#'
        })
        .collect_vec()
    })
    .collect_vec();
  let (sy, sx) = (data.len(), data[0].len());

  let (mut aligned_count, mut rotated_count) = (0, 0);
  for (x, y) in trees {
    for i in 1..=(sx - x).max(sy - y) {
      let coords1 = [(x, y), (x, y + i), (x + i, y), (x + i, y + i)];
      if coords1
        .iter()
        .all(|(x, y)| *x < sx && *y < sy && data[*y][*x])
      {
        aligned_count += 1;
      }
      for (dy, dx) in (1..i).rev().zip(1..i) {
        let coords2 = [
          (x, y),
          (x + dx, y + dy),
          (x + dx - dy, y + dy + dx),
          (x - dy, y + dx),
        ];
        if coords2
          .iter()
          .all(|(x, y)| *x < sx && *y < sy && data[*y as usize][*x as usize])
        {
          rotated_count += 1;
        }
      }
    }
  }
  (aligned_count, aligned_count + rotated_count)
}
