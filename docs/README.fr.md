# spaced

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![crates.io downloads](https://img.shields.io/crates/d/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![docs.rs](https://img.shields.io/docsrs/spaced?style=social&logo=docsdotrs)](https://docs.rs/spaced)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/spaced/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/spaced/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25797695-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25797695)

Mélange sans laisser deux voisins identiques, et tous les ordres valides ont la même probabilité.

```rust
let mut rng = rand::rng();

// Never two songs of the same artist together.
spaced::shuffle(&mut songs, |song| song.artist, &mut rng)?;

// Up to two trials in a row with the same condition.
spaced::Shuffle::new().max_run(2).shuffle(&mut trials, |trial| trial.condition, &mut rng)?;
```

C'est fait pour des playlists sans le même artiste deux fois de suite, des questions sans le même
thème, des publicités sans la même marque, ou les essais d'une expérience.

## Utilisation

```sh
cargo add spaced rand
```

- La fonction donne le groupe de chaque élément : un nombre, un `&'static str`, ou tout ce qui a
  `Eq` et `Hash`.
- `Shuffle::order` ne prend que les groupes, y compris empruntés comme `&String`, et renvoie les
  nouvelles positions.
- Elle fonctionne avec n'importe quel générateur de `rand` 0.10, donc la même graine donne le même
  ordre.

Si trop de chansons sont du même artiste, par exemple 5 sur 8, aucun ordre n'est possible. Les
chansons restent alors telles quelles, et l'erreur contient le groupe et le plus petit `max_run`
possible. Pour toujours obtenir un ordre, utilisez cette valeur :

```rust
match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
    Err(Error::Impossible { max_run, .. }) => {
        Shuffle::new().max_run(max_run).shuffle(&mut songs, artist, &mut rng)?;
    }
    other => other?,
}
```

`cargo run --example playlist` le fait.

## Pourquoi pas une méthode simple

- **Mélanger jusqu'à ce que ce soit valide.** Avec 100 chansons de 10 artistes, seul 1 ordre sur
  12 486 l'est. Avec 80 essais de 4 conditions, 1 sur 2 650 millions.
- **Prendre toujours dans le groupe où il reste le plus d'éléments.** Avec des groupes de 4, 2 et 2,
  il y a 24 ordres valides, et seuls 8 d'entre eux peuvent sortir.
- **Prendre au hasard dans les autres groupes, et recommencer s'il n'y en a plus.** Avec les mêmes
  groupes, il faut recommencer 44 % du temps, et certains ordres sortent deux fois plus que d'autres.

`spaced` compte combien il y a d'ordres valides, et se sert de ces nombres pour en choisir un.

## Comment ça marche

Les groupes entrent un par un, découpés en blocs. Là où deux éléments du même groupe se touchent, l'un
des groupes suivants doit venir entre eux. Il suffit de savoir combien il y a de ces emplacements pour
compter de combien de façons le reste peut se placer. Les dénombrements viennent d'Eifler, Reid et
Roselle, ["Sequences with adjacent elements unequal"](https://doi.org/10.1007/bf01819761), 1971, et les utiliser pour choisir est la
méthode de Flajolet, Zimmermann et Van Cutsem, ["A calculus for the random generation of labelled
combinatorial structures"](https://doi.org/10.1016/0304-3975(94)90226-7), 1994.

S'il y a beaucoup de petits groupes, il est plus rapide de mélanger jusqu'à ce que ce soit valide, et
c'est ce qu'elle fait. Les probabilités sont les mêmes.

| Éléments | Groupes | `max_run` | Temps |
|---|---|---|---|
| 100 | 10 | 1 | 0,09 ms |
| 1 000 | 100 | 1 | 7 ms |
| 10 000 | 1 000 | 1 | 0,1 s |
| 10 000 | 10 | 1 | 0,6 s |
| 400 | 4 | 2 | 0,25 s |
| 700 | 4 | 2 | 2,2 s |

Si cela devait prendre trop de temps, elle renvoie `Error::TooLarge`. La limite est proche de 40 000
éléments dans 10 groupes, ou de 700 dans 4 groupes si deux peuvent se suivre. Juste en dessous, un
ordre a pris de 2 à 30 secondes. Les plus lents avaient de nombreux milliers de petits groupes et
quelques grands.

## Article

Les démonstrations, une borne de l'erreur d'arrondi et les tests à plus grande échelle se trouvent
dans une prépublication de [Fernando Dilland](https://orcid.org/0009-0009-4639-2082) : ["Exact Uniform Sampling of Multiset Permutations with Bounded Runs"](https://doi.org/10.5281/zenodo.25797695), 2026 (en anglais).

Pour citer l'article ou ce crate, utilisez [CITATION.cff](../CITATION.cff).

## Avant de l'utiliser

- Elle ne regarde que les voisins. Elle ne promet pas qu'il y ait cinq chansons entre deux du même
  artiste, ce qui est un autre problème, bien plus difficile.
- Il n'y a qu'un groupe par élément : pas l'artiste et le genre en même temps.
- La fin d'une liste et le début de la suivante ne sont pas comparés.
- Les dénombrements ont 13 chiffres corrects, pas tous. Il est impossible de le remarquer dans les
  ordres.
- Ne l'utilisez pas si quelqu'un peut gagner quelque chose en devinant l'ordre, sauf avec un
  générateur conçu pour cela.

## Comment elle est testée

- 40 totaux allant jusqu'à 199 éléments, face à des nombres entiers en Python avec une autre
  formule : ils sont identiques sur 13 chiffres.
- Dans 9 petits cas, tous les ordres valides sont listés : ils sortent tous, aucun autre ne sort, et
  avec la même fréquence (test du χ²).
- Dans 7 cas de 22 à 64 éléments, la fréquence à laquelle le premier et le troisième sont du même
  groupe, face à la probabilité exacte calculée en Python.
- Avec des groupes aléatoires, l'ordre est valide s'il en existe un ; sinon, le `max_run` de
  l'erreur est le plus petit possible.

## Version minimale de Rust prise en charge

Rust 1.88. Le crate ne dépend que de `rand_core`.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/spaced/discussions) pour
vos questions.

## Licence

[spaced](https://github.com/fernandodilland/spaced) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
