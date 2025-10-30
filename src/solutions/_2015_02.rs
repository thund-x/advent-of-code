use std::arch::x86_64::__m512i;
use std::arch::x86_64::_mm512_add_epi8;
use std::arch::x86_64::_mm512_and_epi32;
use std::arch::x86_64::_mm512_cmpeq_epu8_mask;
use std::arch::x86_64::_mm512_mask_set1_epi8;
use std::arch::x86_64::_mm512_maskz_permutexvar_epi8;
use std::arch::x86_64::_mm512_sll_epi16;
use std::simd::u8x64;
use std::simd::u16x8;

pub fn part1(input: &str) -> i64 {
    let mut output = 0_i64;

    on_each_pair(
        input,
        #[inline(always)]
        |l, w, h| {
            let a = l * w;
            let b = w * h;
            let c = h * l;

            output += (2 * (a + b + c) + a.min(b).min(c)) as i64;
        },
    );

    output
}

pub fn part2(input: &str) -> i64 {
    let mut output = 0_i64;

    on_each_pair(
        input,
        #[inline(always)]
        |l, w, h| {
            let mut a = u16::MAX;
            let mut b = u16::MAX;

            for x in [l, w, h] {
                if x < a {
                    b = a;
                    a = x;
                } else if x < b {
                    b = x;
                }
            }

            output += (2 * (a + b) + l * w * h) as i64;
        },
    );

    output
}

#[inline(always)]
pub fn on_each_pair(input: &str, mut f: impl FnMut(u16, u16, u16)) {
    let mut input = input.as_bytes();

    while input.len() >= 64 {
        let chunk: __m512i = u8x64::from_slice(&input[..64]).into();
        let separators = unsafe {
            _mm512_cmpeq_epu8_mask(chunk, u8x64::splat(b'x').into())
                | _mm512_cmpeq_epu8_mask(chunk, u8x64::splat(b'\n').into())
        };

        // Remove separators
        let chunk = unsafe { _mm512_mask_set1_epi8(chunk, separators, 0) };
        // Convert ASCII to real numbers
        let chunk = unsafe { _mm512_and_epi32(chunk, u8x64::splat(0xF).into()) };

        // chunk * 10 = chunk << 3 + chunk << 1
        let tens_a = unsafe { _mm512_sll_epi16(chunk, u16x8::from_array([3, 0, 0, 0, 0, 0, 0, 0]).into()) };
        let tens_b = unsafe { _mm512_sll_epi16(chunk, u16x8::from_array([1, 0, 0, 0, 0, 0, 0, 0]).into()) };
        let tens = unsafe { _mm512_add_epi8(tens_a, tens_b) };
        // A really nice observation is if you shift the separators to the left
        // by two, they align exactly at the tens of a number.
        //
        // Permutation shifts elements to the right by one to align ones with
        // tens for the following vertical addition.
        let tens = unsafe {
            _mm512_maskz_permutexvar_epi8(
                separators << 2,
                u8x64::from_array([
                    0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
                    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
                    51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62,
                ])
                .into(),
                tens,
            )
        };

        let chunk = unsafe { u8x64::from(_mm512_add_epi8(chunk, tens)).to_array() };
        // Indices that point to the numbers in chunk. Well, the bit position
        // itself is the index, hence the repetitive code below.
        //
        // How is it the index? It turns out the numbers are always beside a
        // separator. Cool, isn't it?
        let mut useful_places = separators >> 1;

        // First iteration is special, which is why it stays outside the loop
        let mut idx = useful_places.trailing_zeros() as usize;
        useful_places >>= idx + 1;
        let l = chunk[idx] as u16;

        let w = {
            let zeros = useful_places.trailing_zeros();
            useful_places >>= zeros + 1;
            idx += zeros as usize + 1;

            chunk[idx] as u16
        };

        let h = {
            let zeros = useful_places.trailing_zeros();
            useful_places >>= zeros + 1;
            idx += zeros as usize + 1;

            chunk[idx] as u16
        };

        f(l, w, h);

        loop {
            let l = {
                let zeros = useful_places.trailing_zeros();
                useful_places >>= zeros + 1;
                idx += zeros as usize + 1;

                chunk[idx] as u16
            };

            let w = {
                let zeros = useful_places.trailing_zeros();
                useful_places >>= zeros + 1;
                idx += zeros as usize + 1;

                chunk[idx] as u16
            };

            let h = {
                let zeros = useful_places.trailing_zeros();
                useful_places >>= zeros + 1;
                idx += zeros as usize + 1;

                chunk[idx] as u16
            };

            f(l, w, h);

            // Ensure we will process a triple
            if useful_places.count_ones() < 3 {
                break;
            }
        }

        // skip trailing newline
        input = &input[idx + 1..];
    }

    // skip trailing newline
    input = &input[1..];

    loop {
        let Ok((l, off)) = atoi_simd::parse_any_pos::<u16>(input) else {
            break;
        };
        input = &input[off + 1..];
        let (w, off) = atoi_simd::parse_any_pos::<u16>(input).unwrap();
        input = &input[off + 1..];
        let (h, off) = atoi_simd::parse_any_pos::<u16>(input).unwrap();
        input = &input[off + 1..];

        f(l, w, h);
    }
}
