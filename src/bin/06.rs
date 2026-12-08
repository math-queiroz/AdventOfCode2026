use itertools::Itertools;
use std::collections::VecDeque;

fn bfs(node: usize, neighbors: &Vec<Vec<usize>>, mut cb: impl FnMut(usize, usize) -> bool) {
  let mut queue = VecDeque::new();
  queue.push_back((node, 0));
  let mut seen = vec![false; neighbors.len()];
  while let Some((node_index, node_dist)) = queue.pop_front() {
    seen[node_index] = true;
    if cb(node_index, node_dist) {
      return;
    };
    for neighbor in &neighbors[node_index] {
      if !seen[*neighbor] {
        seen[*neighbor] = true;
        queue.push_back((*neighbor, node_dist + 1));
      }
    }
  }
}

fn get_dists(node: usize, neighbors: &Vec<Vec<usize>>) -> Vec<i64> {
  let mut dists = vec![0; neighbors.len()];
  bfs(node, &neighbors, |i, d| {
    dists[i] = d as i64;
    false
  });
  dists
}

#[aoc::day(06, "Obscured Airfield")]
#[aoc::asserts("1480", "37,38")]
fn main(input: String, le: &str) -> (usize, usize, usize) {
  let mut nodes = Vec::<Vec<usize>>::new();
  for line in input.split(le) {
    let (i, neighbors) = line.split_once('-').expect("bad input");
    let i: usize = i.parse().expect("bad input");
    for n in neighbors.split(',') {
      let n: usize = n.parse().expect("bad input");
      let max_i = i.max(n) + 1;
      if nodes.len() < max_i {
        nodes.resize(max_i, Vec::new());
      }
      nodes[i].push(n);
      nodes[n].push(i);
    }
  }

  let corners = nodes
    .iter()
    .enumerate()
    .filter(|(_, n)| n.len() == 2)
    .map(|(i, _)| (i, get_dists(i, &nodes)))
    .collect::<Vec<_>>();

  let a = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];
  let (zero_id, zero_dists) = corners
    .iter()
    .find(|(_, d)| a.iter().map(|&(id, ax, ay)| ax + ay - d[id]).all_equal())
    .unwrap();
  let (_, adj_dists) = corners
    .iter()
    .find(|(_, d)| a.iter().map(|&(id, ax, ay)| d[id] + ax - ay).all_equal())
    .unwrap();

  let side = adj_dists[*zero_id];
  let center = (0..nodes.len())
    .find(|&i| zero_dists[i] == side && adj_dists[i] == side)
    .unwrap();

  let x =
    a[0].1 + ((zero_dists[2026] - adj_dists[2026]) - (zero_dists[a[0].0] - adj_dists[a[0].0])) / 2;
  let y = a[0].2 + (zero_dists[2026] - zero_dists[1]) - (x - a[0].1);

  (center, x as usize, y as usize)
}
