# spaced

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![crates.io downloads](https://img.shields.io/crates/d/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![docs.rs](https://img.shields.io/docsrs/spaced?style=social&logo=docsdotrs)](https://docs.rs/spaced)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/spaced/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/spaced/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25797695-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25797695)

Mischt so, dass nie zwei gleiche Nachbarn entstehen, und jede gültige Reihenfolge ist gleich
wahrscheinlich.

```rust
let mut rng = rand::rng();

// Never two songs of the same artist together.
spaced::shuffle(&mut songs, |song| song.artist, &mut rng)?;

// Up to two trials in a row with the same condition.
spaced::Shuffle::new().max_run(2).shuffle(&mut trials, |trial| trial.condition, &mut rng)?;
```

Gedacht ist es für Playlists, in denen nie zweimal hintereinander derselbe Künstler kommt, für
Fragen, bei denen sich das Thema nicht direkt wiederholt, für Werbung, bei der sich die Marke nicht
direkt wiederholt, oder für die Durchgänge eines Experiments.

## Verwendung

```sh
cargo add spaced rand
```

- Die Funktion liefert die Gruppe jedes Elements: eine Zahl, einen `&'static str` oder irgendetwas
  mit `Eq` und `Hash`.
- `Shuffle::order` nimmt nur die Gruppen entgegen, auch geliehene wie `&String`, und gibt die neuen
  Positionen zurück.
- Es funktioniert mit jedem Generator von `rand` 0.10; derselbe Seed ergibt also dieselbe
  Reihenfolge.

Sind zu viele Songs vom selben Künstler, etwa 5 von 8, gibt es keine gültige Reihenfolge. Dann
bleiben die Songs, wie sie sind, und der Fehler enthält die Gruppe und das kleinste mögliche
`max_run`. Willst du immer eine Reihenfolge bekommen, nimm diesen Wert:

```rust
match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
    Err(Error::Impossible { max_run, .. }) => {
        Shuffle::new().max_run(max_run).shuffle(&mut songs, artist, &mut rng)?;
    }
    other => other?,
}
```

`cargo run --example playlist` macht genau das.

## Warum nicht einfacher

- **Mischen, bis es passt.** Bei 100 Songs von 10 Künstlern ist nur 1 von 12.486 Reihenfolgen
  gültig. Bei 80 Durchgängen mit 4 Bedingungen ist es 1 von 2.650 Millionen.
- **Immer aus der Gruppe nehmen, von der am meisten übrig ist.** Bei Gruppen mit 4, 2 und 2
  Elementen gibt es 24 gültige Reihenfolgen, und nur 8 davon können herauskommen.
- **Zufällig aus den anderen Gruppen nehmen und von vorn anfangen, wenn keine mehr da ist.** Bei
  denselben Gruppen muss man in 44 % der Fälle von vorn anfangen, und manche Reihenfolgen kommen
  doppelt so oft heraus wie andere.

`spaced` zählt, wie viele gültige Reihenfolgen es gibt, und wählt anhand dieser Anzahlen eine aus.

## So funktioniert es

Die Gruppen kommen eine nach der anderen hinein, in Blöcke zerlegt. Wo zwei Elemente derselben
Gruppe nebeneinanderliegen, muss eine der nächsten Gruppen dazwischen. Es genügt zu wissen, wie
viele solcher Stellen es gibt, um zu zählen, auf wie viele Arten der Rest hineinpasst. Die Anzahlen
stammen von Eifler, Reid und Roselle, ["Sequences with adjacent elements unequal"](https://doi.org/10.1007/bf01819761), 1971; mit ihnen
auszuwählen ist die Methode von Flajolet, Zimmermann und Van Cutsem, ["A calculus for the random
generation of labelled combinatorial structures"](https://doi.org/10.1016/0304-3975(94)90226-7), 1994.

Bei vielen kleinen Gruppen geht es schneller, so lange zu mischen, bis es passt, und dann wird das
auch so gemacht. Die Wahrscheinlichkeiten sind dieselben.

| Elemente | Gruppen | `max_run` | Zeit |
|---|---|---|---|
| 100 | 10 | 1 | 0,09 ms |
| 1.000 | 100 | 1 | 7 ms |
| 10.000 | 1.000 | 1 | 0,1 s |
| 10.000 | 10 | 1 | 0,6 s |
| 400 | 4 | 2 | 0,25 s |
| 700 | 4 | 2 | 2,2 s |

Würde es zu lange dauern, kommt `Error::TooLarge` zurück. Die Grenze liegt bei etwa 40.000 Elementen
in 10 Gruppen oder 700 in 4 Gruppen, wenn zwei nebeneinander erlaubt sind. Knapp darunter dauerte
eine Reihenfolge 2 bis 30 Sekunden. Am langsamsten waren die mit vielen Tausend kleinen und einigen
wenigen großen Gruppen.

## Artikel

Die Beweise, eine Schranke für den Rundungsfehler und die Tests in größerem Umfang stehen in einem
Preprint von [Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Uniform Sampling of Multiset Permutations with Bounded Runs"](https://doi.org/10.5281/zenodo.25797695), 2026 (auf Englisch).

Um den Artikel oder dieses Crate zu zitieren, verwende [CITATION.cff](../CITATION.cff).

## Bevor du es verwendest

- Es betrachtet nur die Nachbarn. Es verspricht nicht, dass zwischen zwei Songs desselben Künstlers
  fünf andere liegen; das ist ein anderes und viel schwierigeres Problem.
- Jedes Element hat nur eine Gruppe: nicht Künstler und Genre zugleich.
- Das Ende einer Liste und der Anfang der nächsten werden nicht verglichen.
- Bei den Anzahlen stimmen 13 Stellen, nicht alle. An den Reihenfolgen lässt sich das nicht
  bemerken.
- Verwende es nicht, wenn jemand etwas gewinnen kann, indem er die Reihenfolge errät, es sei denn
  mit einem Generator, der dafür gemacht ist.

## Wie es getestet wird

- 40 Gesamtzahlen mit bis zu 199 Elementen, verglichen mit ganzen Zahlen in Python und einer anderen
  Formel: Sie stimmen auf 13 Stellen überein.
- In 9 kleinen Fällen werden alle gültigen Reihenfolgen aufgelistet: Alle kommen heraus, keine
  andere, und alle gleich häufig (χ²-Test).
- In 7 Fällen mit 22 bis 64 Elementen wird verglichen, wie oft das erste und das dritte zur selben
  Gruppe gehören, und zwar mit der exakten Wahrscheinlichkeit aus Python.
- Bei zufälligen Gruppen ist die Reihenfolge gültig, wenn es eine gibt; wenn nicht, ist das
  `max_run` des Fehlers das kleinstmögliche.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hängt nur von `rand_core` ab.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/spaced/discussions) für
Fragen.

## Lizenz

[spaced](https://github.com/fernandodilland/spaced) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
