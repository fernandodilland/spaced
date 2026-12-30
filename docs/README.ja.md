# spaced

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![crates.io downloads](https://img.shields.io/crates/d/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![docs.rs](https://img.shields.io/docsrs/spaced?style=social&logo=docsdotrs)](https://docs.rs/spaced)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/spaced/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/spaced/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25797695-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25797695)

同じグループの要素が隣り合わないようにシャッフルします。条件を満たす並び順は、どれも同じ確率で選ばれます。

```rust
let mut rng = rand::rng();

// Never two songs of the same artist together.
spaced::shuffle(&mut songs, |song| song.artist, &mut rng)?;

// Up to two trials in a row with the same condition.
spaced::Shuffle::new().max_run(2).shuffle(&mut trials, |trial| trial.condition, &mut rng)?;
```

同じアーティストが続かないプレイリスト、同じテーマが続かない問題、同じブランドが続かない広告、実験の試行順などに使えます。

## 使い方

```sh
cargo add spaced rand
```

- クロージャは各要素のグループを返します。数値、`&'static str` のほか、`Eq` と `Hash` を実装したものなら何でも使えます。
- `Shuffle::order` はグループだけを受け取り、新しい位置を返します。`&String` のような借用したグループも渡せます。
- `rand` 0.10 のどの乱数生成器でも動くので、同じシードからは同じ並び順が得られます。

8 曲中 5 曲のように、同じアーティストの曲が多すぎると、条件を満たす並び順はありません。その場合、曲の順序は元のままで、エラーにはそのグループと、実現できる最小の `max_run` が入ります。必ず並び順を得たいときは、その値を使ってください。

```rust
match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
    Err(Error::Impossible { max_run, .. }) => {
        Shuffle::new().max_run(max_run).shuffle(&mut songs, artist, &mut rng)?;
    }
    other => other?,
}
```

`cargo run --example playlist` がその例です。

## 単純な方法ではいけない理由

- **条件を満たすまでシャッフルする**：10 組のアーティストの 100 曲では、条件を満たす並び順は 12,486 通りに 1 通りしかありません。4 条件の 80 試行では、26.5 億通りに 1 通りです。
- **常に残りが最も多いグループから取る**：4 個、2 個、2 個のグループでは条件を満たす並び順が 24 通りありますが、そのうち 8 通りしか出てきません。
- **ほかのグループからランダムに取り、取れるものがなくなったら最初からやり直す**：同じグループの場合、44 % の確率でやり直しになり、並び順によっては、ほかの二倍の頻度で出てきます。

`spaced` は条件を満たす並び順が何通りあるかを数え、その数を使って一つを選びます。

## 仕組み

グループをブロックに分けながら、一つずつ入れていきます。同じグループの要素が隣り合った場所には、後から入れるグループの要素を間に入れる必要があります。そのような場所の数さえわかれば、残りの入れ方が何通りあるかを数えられます。数え方は Eifler、Reid、Roselle の ["Sequences with adjacent elements unequal"](https://doi.org/10.1007/bf01819761)（1971 年）によるもので、その数を使って選ぶ方法は Flajolet、Zimmermann、Van Cutsem の ["A calculus for the random generation of labelled combinatorial structures"](https://doi.org/10.1016/0304-3975(94)90226-7)（1994 年）によるものです。

小さなグループがたくさんある場合は、条件を満たすまでシャッフルするほうが速いので、そうします。確率は変わりません。

| 要素数 | グループ数 | `max_run` | 時間 |
|---|---|---|---|
| 100 | 10 | 1 | 0.09 ms |
| 1,000 | 100 | 1 | 7 ms |
| 10,000 | 1,000 | 1 | 0.1 s |
| 10,000 | 10 | 1 | 0.6 s |
| 400 | 4 | 2 | 0.25 s |
| 700 | 4 | 2 | 2.2 s |

時間がかかりすぎる場合は `Error::TooLarge` を返します。限界の目安は、10 グループで約 40,000 個、二つまで続いてよい場合は 4 グループで約 700 個です。限界の直前では、一つの並び順を得るのに 2～30 秒かかりました。最も遅かったのは、数千を大きく超える小さなグループと、少数の大きなグループがある場合です。

## 論文

証明、丸め誤差の上限、より大規模なテストは、[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) のプレプリント ["Exact Uniform Sampling of Multiset Permutations with Bounded Runs"](https://doi.org/10.5281/zenodo.25797695)（2026 年、英語）にまとめてあります。

論文またはこのクレートを引用するときは、[CITATION.cff](../CITATION.cff) を使ってください。

## 使う前に

- 見るのは隣同士だけです。同じアーティストの曲の間に五曲入る、といったことは保証しません。それは別の問題で、はるかに難しいものです。
- 一つの要素が持てるグループは一つだけです。アーティストとジャンルを同時に指定することはできません。
- リストの終わりと次のリストの始まりは比較しません。
- 並び順の数は 13 桁まで正確で、全桁が正確なわけではありません。並び順からその違いに気づくことはできません。
- 並び順を言い当てることで誰かが得をする場面では使わないでください。そのために作られた乱数生成器を使う場合は別です。

## テスト方法

- 最大 199 個の要素について求めた 40 個の総数を、Python で別の公式を使って整数で計算した値と比較し、13 桁まで一致しています。
- 9 個の小さなケースでは、条件を満たす並び順をすべて列挙しています。そのすべてが出てきて、それ以外は出てこず、頻度も等しくなっています（χ² 検定）。
- 22～64 個の要素からなる 7 個のケースでは、最初と三番目の要素が同じグループになる頻度を、Python で求めた正確な確率と比較しています。
- ランダムなグループでは、条件を満たす並び順があれば結果は必ずそれを満たし、なければエラーの `max_run` が実現できる最小の値になっています。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートは `rand_core` だけです。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/spaced/discussions) をご利用ください。

## ライセンス

[spaced](https://github.com/fernandodilland/spaced) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
