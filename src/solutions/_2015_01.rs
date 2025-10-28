use std::arch::x86_64::_MM_CMPINT_EQ;
use std::arch::x86_64::_mm512_cmp_epu8_mask;
use std::simd::u8x64;

const LINES: usize = 512 / u8::BITS as usize;
const INC_FLOOR: u8 = b'(';

pub fn part1(input: &str) -> i64 {
    // Remove trailing newline, leaving us only with "(", and ")"
    let input = &input.as_bytes()[..input.len() - 1];
    let (prefix, middle, suffix) = input.as_simd::<LINES>();
    let mut floor = 0;

    floor += seq_algorithm(prefix);
    for chunk in middle {
        let mask = unsafe { _mm512_cmp_epu8_mask::<_MM_CMPINT_EQ>((*chunk).into(), u8x64::splat(INC_FLOOR).into()) };

        // Count the amount of INC_LEVELs and subtract the amount of DEC_LEVELs
        // floor += mask.count_ones() as i64 - (u64::BITS - mask.count_ones()) as i64;
        floor += 2 * mask.count_ones() as i64 - u64::BITS as i64;
    }
    floor += seq_algorithm(suffix);

    return floor;

    #[inline(always)]
    fn seq_algorithm(input: &[u8]) -> i64 {
        let mut counter = 0;

        for b in input {
            counter += 1 - 2 * (b & 0b1) as i64;
        }

        counter
    }
}

pub fn part2(input: &str) -> i64 {
    // Remove trailing newline, leaving us only with "(", and ")"
    let input = &input.as_bytes()[..input.len() - 1];
    let (prefix, middle, suffix) = input.as_simd::<LINES>();
    let mut pos_off = 0;
    let mut floor = 0;

    if let Some(idx) = seq_algorithm(prefix, &mut floor) {
        return idx as i64 + 1;
    } else {
        pos_off += prefix.len();
    }

    for chunk in middle.iter() {
        let mut mask =
            unsafe { _mm512_cmp_epu8_mask::<_MM_CMPINT_EQ>((*chunk).into(), u8x64::splat(INC_FLOOR).into()) };
        let mut bits_left = 64;

        while bits_left != 0 {
            let ups = mask.leading_ones();
            mask <<= ups;
            floor += ups as i64;
            bits_left -= ups;

            let downs = mask.leading_zeros().min(bits_left);
            mask <<= downs;
            floor -= downs as i64;
            bits_left -= downs;

            if floor < 0 {
                return pos_off as i64 + 64 - bits_left as i64 + floor + 1;
            }
        }

        pos_off += chunk.len();
    }

    if let Some(idx) = seq_algorithm(suffix, &mut floor) {
        return (pos_off + idx) as i64 + 1;
    }

    unreachable!("problem has no solution");

    #[inline(always)]
    fn seq_algorithm(input: &[u8], floor: &mut i64) -> Option<usize> {
        input.iter().enumerate().find_map(|(lvl_idx, lvl)| {
            *floor += 1 - 2 * (lvl & 0b1) as i64;

            (*floor == -1).then_some(lvl_idx)
        })
    }
}
