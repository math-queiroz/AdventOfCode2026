fn min_instruct(barcode: &str) -> usize {
  let mut seen = [false; 256];
  let distinct = barcode
    .as_bytes()
    .iter()
    .filter(|&&b| b != b'?' && !std::mem::replace(&mut seen[b as usize], true))
    .count();
  if distinct == 0 {
    return 1;
  }

  'outer: for rem in distinct..=barcode.len() {
    let mut rem_char = vec![b'?'; rem];
    for (i, &c) in barcode
      .as_bytes()
      .iter()
      .enumerate()
      .filter(|(_, &c)| c != b'?')
    {
      let slot = &mut rem_char[i % rem];
      if *slot == b'?' {
        *slot = c;
      } else if *slot != c {
        continue 'outer;
      }
    }
    return rem;
  }
  unreachable!()
}

#[aoc::day(04, "Perilous Pier")]
#[aoc::asserts("8057", "1921")]
fn main(input: String, le: &str) -> (usize, usize) {
  let data = input.split(le);
  (
    data.map(min_instruct).sum(),
    min_instruct(&input.replace(le, "")),
  )
}
