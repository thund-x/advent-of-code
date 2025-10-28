use std::arch::x86_64::_MM_CMPINT_EQ;
use std::arch::x86_64::_mm512_cmp_epu8_mask;
use std::simd::u8x64;

pub fn part1(input: &str) -> i64 {
    // Remove trailing newline, leaving us only with "(", and ")"
    let input = &input.as_bytes()[..input.len() - 1];
    let (prefix, middle, suffix) = input.as_simd::<{ 512 / 8 }>();
    let mut floor = 0;

    floor += naive_counter(prefix);
    floor += middle
        .iter()
        .map(|chunk| {
            let mask = unsafe { _mm512_cmp_epu8_mask::<_MM_CMPINT_EQ>((*chunk).into(), u8x64::splat(b'(').into()) };

            mask.count_ones() as i64 - (u64::BITS - mask.count_ones()) as i64
        })
        .sum::<i64>();
    floor += naive_counter(suffix);

    return floor;

    #[inline(always)]
    fn naive_counter(input: &[u8]) -> i64 {
        let mut counter = 0;

        for b in input {
            match b {
                b'(' => counter += 1,
                b')' => counter -= 1,
                _ => {}
            }
        }

        counter
    }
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
