fn hash(id: &str) -> usize {
  id.bytes().rev().enumerate().fold(0, |a, (i,c)| (c + 1 - b'A') as usize * 26usize.pow(i as u32) + a)
}

fn get_coords(id: usize, nodes: &Vec<(usize, isize, isize, usize)>) -> (isize, isize) {
  match nodes[id] {
    (1,x,y,_) => (x,y),
    (2,dx,dy,rid) => {
      let c = get_coords(rid, &nodes);
      (c.0 + dx, c.1 + dy)
    },
    (3,a,b,_) => {
      let p1 = get_coords(a as usize, &nodes);
      let p2 = get_coords(b as usize, &nodes);
      ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
    },
    _ => unreachable!(),
  }
}

//#[aoc::day(07, "Lava Flows")]
#[aoc::day(00, "Lava Flows")]
#[aoc::asserts("0", "0")]
fn main(input: String, le: &str) -> (String, String) {
  let mut node: Vec<(usize, isize, isize, usize)> = vec![(0,0,0,0); hash("ZZZZZZ")];
  for line in input.split(le) {
    if let Some((id, s)) = line.split_once(' ') {
      let mut splits = s.split(|c| c==',' || c==' ').collect::<Vec<_>>();
      splits.resize(5,"");
      let values = match (splits[1], splits[2], splits[3], splits[4]) {
        ("at",x,y,_) => (1, x.parse::<isize>().expect("bad input"), y.parse::<isize>().expect("bad input"), 0),
        (dx,dy,"from",rid) => (2, dx.parse::<isize>().expect("bad input"), dy.parse::<isize>().expect("bad input"), hash(rid)),
        ("between",a,_,b) => (3, hash(a) as isize, hash(b) as isize, 0),
        _ => unreachable!("bad input"),
      };
      node[hash(id)] = values;
      if values.0 == 2 && node[values.3].0 == 0 {
        node[values.3] = (2, -values.1, -values.2, hash(id));
      }
    }
  }

  let shovel_coords = get_coords(hash("SHOVEL"), &node);
  let x_coords = get_coords(hash("X"), &node);

  (format!("{:?}",shovel_coords),format!("{:?}",x_coords))
}
