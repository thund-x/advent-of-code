# Advent of Code (AoC) solutions

This repository contains my solutions to some of [Advent of Code](https://adventofcode.com/)'s problems.

To run a solution, run `cargo r -r -- <year> <day> [--bench]` in your terminal. A nightly compiler is required.

> [!NOTE]
> - Some of my solutions expect your CPU to support various vectorized instruction sets such as SSE2, AVX2, and even AVX-512. If you get "illegal instruction" errors, your CPU likely doesn't offer support.
> - My solutions expect input files to contain a trailing newline.
> - My solutions expect input files newlines to follow the line feed (LF) sequence. Windows users, follow [this linked answer](https://stackoverflow.com/a/27814403) to convert `input.txt` files from CRLF to LF, if necessary.

## License

The code is licensed under Unlicense's terms. You may view a copy in [`LICENSE`](./LICENSE)
