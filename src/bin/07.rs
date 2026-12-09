use std::collections::VecDeque;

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
  let mut instruct_q = input.split(le).map(|l| {
    l.split_once(' ').map(|(id,s)| {
      let mut splits = s.split(|c| c==',' || c==' ').collect::<Vec<_>>();
      splits.resize(5,"");
      (hash(id), splits)
    }).expect("bad input")
  }).collect::<VecDeque<(usize,Vec<&str>)>>();

  let mut positions: Vec<Option<(usize, usize)>> = vec![None; hash("ZZZZZZ") + 1];
  let (mut count, mut i, mut changes) = (positions.len(), 0, 0);
  while let Some((id, splits)) = instruct_q.pop_front() {
    i += 1;
    if i >= count {
      if changes == 0 { instruct_q.clear(); break; }
      changes = 0;
      i = 0;
    }
    if splits[1] == "at" {
      positions[id] = Some((
        splits[2].parse().expect("bad input"), 
        splits[3].parse().expect("bad input")
      ));
      count -= 1;
      changes += 1;
    } else if splits[3] == "from" {
      if let Some(p) = positions[hash(splits[4])] {
        positions[id] = Some((
          (p.0 as isize + splits[1].parse::<isize>().expect("bad input")) as usize,
          (p.1 as isize + splits[2].parse::<isize>().expect("bad input")) as usize
        ));
      } else if let Some(p) = positions[id] {
        positions[hash(splits[4])] = Some((
          (p.0 as isize - splits[1].parse::<isize>().expect("bad input")) as usize,
          (p.1 as isize - splits[2].parse::<isize>().expect("bad input")) as usize
        ));
      } else {
        instruct_q.push_back((id, splits));
      }
    } else if splits[1] == "between" {
      if let (Some(a),Some(b)) = (positions[hash(splits[2])], positions[hash(splits[4])]) {
        positions[id] = Some(((a.0 + b.0) / 2, (a.1 + b.1) / 2));
      }
      else {
        instruct_q.push_back((id, splits));
      }
    }
  }

  (format!("{:?}", positions[hash("SHOVEL")]),format!("{:?}",positions[hash("X")]))
}
