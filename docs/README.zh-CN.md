# spaced

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![crates.io downloads](https://img.shields.io/crates/d/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![docs.rs](https://img.shields.io/docsrs/spaced?style=social&logo=docsdotrs)](https://docs.rs/spaced)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/spaced/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/spaced/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25797695-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25797695)

打乱顺序，同时不让同组的元素相邻，而且每一种符合要求的排列出现的概率都相同。

```rust
let mut rng = rand::rng();

// Never two songs of the same artist together.
spaced::shuffle(&mut songs, |song| song.artist, &mut rng)?;

// Up to two trials in a row with the same condition.
spaced::Shuffle::new().max_run(2).shuffle(&mut trials, |trial| trial.condition, &mut rng)?;
```

适用于同一歌手不连续出现的播放列表、同一主题不连续出现的题目、同一品牌不连续出现的广告，或者实验中的试次。

## 用法

```sh
cargo add spaced rand
```

- 闭包给出每个元素所属的组：可以是数字、`&'static str`，或任何实现了 `Eq` 和 `Hash` 的类型。
- `Shuffle::order` 只接收各元素的组，也可以是 `&String` 这样的借用，返回新的位置。
- 它适用于 `rand` 0.10 的任何随机数生成器，所以相同的种子会得到相同的排列。

如果同一歌手的歌太多，比如 8 首里有 5 首，就不存在符合要求的排列。这时歌曲保持原样，错误中会带有相应的组，以及可行的最小 `max_run`。如果想总能得到一个排列，就用这个值：

```rust
match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
    Err(Error::Impossible { max_run, .. }) => {
        Shuffle::new().max_run(max_run).shuffle(&mut songs, artist, &mut rng)?;
    }
    other => other?,
}
```

`cargo run --example playlist` 就是这样做的。

## 为什么不用简单的办法

- **一直打乱，直到符合要求**：10 位歌手的 100 首歌，每 12,486 种排列中只有 1 种符合要求。4 种条件的 80 个试次，则是每 26.5 亿种中只有 1 种。
- **总是从剩余最多的组里取**：三个组分别有 4、2、2 个元素时，符合要求的排列有 24 种，而这样只能得到其中 8 种。
- **从其他组里随机取，取不到就重来**：同样的分组，有 44 % 的概率需要重来，而且某些排列出现的频率是其他排列的两倍。

`spaced` 会计算符合要求的排列有多少种，再根据这些计数选出一种。

## 工作原理

各组被切成若干块，逐组放入。凡是同组的两个元素挨在一起的地方，就必须由后面某个组的元素插到中间。只要知道这样的位置有多少个，就能算出其余元素有多少种放法。计数方法来自 Eifler、Reid 和 Roselle 的 ["Sequences with adjacent elements unequal"](https://doi.org/10.1007/bf01819761)（1971 年），利用计数进行选择的方法则来自 Flajolet、Zimmermann 和 Van Cutsem 的 ["A calculus for the random generation of labelled combinatorial structures"](https://doi.org/10.1016/0304-3975(94)90226-7)（1994 年）。

如果有很多小组，一直打乱到符合要求反而更快，这时它就会这么做。概率不变。

| 元素 | 组 | `max_run` | 时间 |
|---|---|---|---|
| 100 | 10 | 1 | 0.09 ms |
| 1,000 | 100 | 1 | 7 ms |
| 10,000 | 1,000 | 1 | 0.1 s |
| 10,000 | 10 | 1 | 0.6 s |
| 400 | 4 | 2 | 0.25 s |
| 700 | 4 | 2 | 2.2 s |

如果耗时会太长，它会返回 `Error::TooLarge`。上限大约是 10 个组共 40,000 个元素；如果允许两个相连，则是 4 个组共 700 个。在略低于上限时，得到一个排列需要 2 到 30 秒。最慢的情况是有成千上万个小组，外加少数几个大组。

## 论文

证明、舍入误差的上界以及更大规模的测试，见 [Fernando Dilland](https://orcid.org/0009-0009-4639-2082) 的预印本 ["Exact Uniform Sampling of Multiset Permutations with Bounded Runs"](https://doi.org/10.5281/zenodo.25797695)（2026 年，英文）。

引用论文或这个 crate 时，请使用 [CITATION.cff](../CITATION.cff)。

## 使用之前

- 它只看相邻的元素。它不保证同一歌手的两首歌之间隔着五首歌，那是另一个问题，而且难得多。
- 每个元素只能属于一个组：不能同时按歌手和流派来分。
- 不会比较一个列表的结尾和下一个列表的开头。
- 计数有 13 位有效数字是准确的，并非每一位都准确。从排列结果中不可能察觉到这一点。
- 如果有人能靠猜中排列获利，就不要用它，除非搭配专为这种场合设计的随机数生成器。

## 如何测试

- 40 个总数，最多涉及 199 个元素，与 Python 中用另一个公式算出的整数对照：前 13 位相同。
- 在 9 个小规模的例子中，列出所有符合要求的排列：它们全都出现了，没有出现别的排列，而且频率相同（χ² 检验）。
- 在 7 个有 22 到 64 个元素的例子中，统计第一个和第三个元素同组的频率，与 Python 算出的精确概率对照。
- 使用随机分组时，只要存在符合要求的排列，结果就符合要求；如果不存在，错误中的 `max_run` 就是可行的最小值。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 只依赖 `rand_core`。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/spaced/discussions) 提问。

## 许可证

[spaced](https://github.com/fernandodilland/spaced) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
