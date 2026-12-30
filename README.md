# spaced

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![crates.io downloads](https://img.shields.io/crates/d/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![docs.rs](https://img.shields.io/docsrs/spaced?style=social&logo=docsdotrs)](https://docs.rs/spaced)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/spaced/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/spaced/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25797695-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25797695)

Shuffles without two equal neighbors, and every order that is valid is equally likely.

```rust
let mut rng = rand::rng();

// Never two songs of the same artist together.
spaced::shuffle(&mut songs, |song| song.artist, &mut rng)?;

// Up to two trials in a row with the same condition.
spaced::Shuffle::new().max_run(2).shuffle(&mut trials, |trial| trial.condition, &mut rng)?;
```

It is for playlists without the same artist twice in a row, questions without the same topic, ads
without the same brand, or the trials of an experiment.

## Usage

```sh
cargo add spaced rand
```

- The function gives the group of each item: a number, a `&'static str`, or anything with `Eq` and
  `Hash`.
- `Shuffle::order` takes only the groups, also borrowed ones such as `&String`, and returns the new
  positions.
- It works with any generator of `rand` 0.10, so the same seed gives the same order.

If too many songs are of the same artist, such as 5 of 8, there is no order. Then the songs stay as
they are, and the error has the group and the smallest `max_run` that is possible. To always get an
order, use that one:

```rust
match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
    Err(Error::Impossible { max_run, .. }) => {
        Shuffle::new().max_run(max_run).shuffle(&mut songs, artist, &mut rng)?;
    }
    other => other?,
}
```

`cargo run --example playlist` does it.

## Why not a simple way

- **Shuffle until it is valid.** With 100 songs of 10 artists, only 1 in 12,486 orders is. With
  80 trials of 4 conditions, 1 in 2,650 million.
- **Take always from the group with the most items left.** With groups of 4, 2 and 2 there are 24
  valid orders, and only 8 of them can come out.
- **Take at random from the other groups, and start again if there is none.** With the same groups it
  has to start again 44 % of the time, and some orders come out twice as often as others.

`spaced` counts how many valid orders there are, and uses the counts to choose one.

## How it works

The groups go in one by one, cut into blocks. Where two items of the same group are together, one of
the next groups has to go between them. It is enough to know how many of those places there are, to
count in how many ways the rest can go. The counts are from Eifler, Reid and Roselle,
["Sequences with adjacent elements unequal"](https://doi.org/10.1007/bf01819761), 1971, and to choose with them is the method of
Flajolet, Zimmermann and Van Cutsem, ["A calculus for the random generation of labelled
combinatorial structures"](https://doi.org/10.1016/0304-3975(94)90226-7), 1994.

If there are many small groups, it is faster to shuffle until it is valid, and it does that. The
chances are the same.

| Items | Groups | `max_run` | Time |
|---|---|---|---|
| 100 | 10 | 1 | 0.09 ms |
| 1,000 | 100 | 1 | 7 ms |
| 10,000 | 1,000 | 1 | 0.1 s |
| 10,000 | 10 | 1 | 0.6 s |
| 400 | 4 | 2 | 0.25 s |
| 700 | 4 | 2 | 2.2 s |

If it would take too long, it returns `Error::TooLarge`. The limit is near 40,000 items in 10 groups,
or 700 in 4 groups if two can be together. Just below it, an order took from 2 to 30 seconds. The
slowest ones had many thousands of small groups and a few large ones.

## Paper

The proofs, a bound on the rounding error and the tests at a larger scale are in a preprint by
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Uniform Sampling of Multiset Permutations with Bounded Runs"](https://doi.org/10.5281/zenodo.25797695), 2026.

To cite the paper or this crate, use [CITATION.cff](CITATION.cff).

## Before you use it

- It only looks at the neighbors. It does not promise that there are five songs between two of the
  same artist, which is another problem, and much more difficult.
- There is only one group for each item: not the artist and the genre at the same time.
- The end of a list and the start of the next one are not compared.
- The counts have 13 correct digits, not all of them. It is not possible to notice it in the orders.
- Do not use it if someone can win something by guessing the order, except with a generator that is
  made for that.

## How it is tested

- 40 totals of up to 199 items, against whole numbers in Python with another formula: they are the
  same with 13 digits.
- In 9 small cases, all the valid orders are listed: all of them come out, no other one does, and
  with the same frequency (test of χ²).
- In 7 cases of 22 to 64 items, how often the first and the third are of the same group, against the
  exact chance from Python.
- With random groups, the order is valid if there is one, and if not, the `max_run` of the error is
  the smallest possible.

## Minimum supported Rust version

Rust 1.88. The only dependency is `rand_core`.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/spaced/discussions) for questions.

## License

[spaced](https://github.com/fernandodilland/spaced) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
