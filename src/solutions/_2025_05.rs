use arrayvec::ArrayVec;

pub fn part1(input: &str) -> i64 {
    // An implementation of Binary Interval Search.
    //
    // Ryan M. Layer, Kevin Skadron, Gabriel Robins, Ira M. Hall, Aaron R.
    // Quinlan, Binary Interval Search: a scalable algorithm for counting
    // interval intersections, Bioinformatics, Volume 29, Issue 1, January 2013,
    // Pages 1–7, https://doi.org/10.1093/bioinformatics/bts652
    let mut b_start = ArrayVec::<_, { 1 << 8 }>::new();
    let mut b_end = ArrayVec::<_, { 1 << 8 }>::new();
    let mut input = input.as_bytes();
    let mut count = 0;

    loop {
        let (start, off) = atoi_simd::parse_any::<u64>(input).unwrap();
        b_start.push(start);
        debug_assert_eq!(input[off], b'-');
        input = &input[off + 1..]; // Skip '-'

        let (end, off) = atoi_simd::parse_any::<u64>(input).unwrap();
        b_end.push(end);
        debug_assert_eq!(input[off], b'\n');
        input = &input[off + 1..]; // Skip '\n'

        if input[0] == b'\n' {
            input = &input[1..]; // Skip second '\n'
            break;
        }
    }

    b_start.sort_unstable();
    b_end.sort_unstable();

    loop {
        let Ok((id, off)) = atoi_simd::parse_any::<u64>(input) else {
            break count;
        };

        debug_assert_eq!(input[off], b'\n');
        input = &input[off + 1..]; // Skip '\n'

        // The interval in this case is [id, id]
        let first = b_start.binary_search(&id).unwrap_err();
        let last = b_end.binary_search(&id).unwrap_err();

        if first > last {
            count += 1;
        }
    }
}

pub fn part2(_input: &str) -> i64 {
    0
}
