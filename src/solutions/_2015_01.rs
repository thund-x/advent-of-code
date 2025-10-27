pub fn part1(input: &str) -> i64 {
    let input = input.as_bytes();
    // Remove trailing newline, leaving us only with "(", and ")"
    let input = &input[..input.len() - 1];
    let mut floor = 0;

    let (chunks, rest) = input.as_chunks::<64>();

    for chunk in chunks {
        let mut paren = 0_u64;

        #[allow(clippy::needless_range_loop)]
        for idx in 0..chunk.len() {
            paren |= ((chunk[idx] & 0b1) as u64) << idx;
        }

        floor += paren.count_zeros() as i64;
        floor -= paren.count_ones() as i64;
    }

    for b in rest {
        match b {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => {}
        }
    }

    floor
}

pub fn part2(input: &str) -> i64 {
    let input = input.as_bytes();
    let mut floor = 0;
    let mut pos = 0;

    for b in input {
        pos += 1;

        match b {
            b'(' => floor += 1,
            b')' => {
                floor -= 1;

                if floor == -1 {
                    return pos;
                }
            }
            _ => {}
        }
    }

    pos
}
