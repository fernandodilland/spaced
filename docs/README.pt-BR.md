# spaced

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![crates.io downloads](https://img.shields.io/crates/d/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![docs.rs](https://img.shields.io/docsrs/spaced?style=social&logo=docsdotrs)](https://docs.rs/spaced)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/spaced/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/spaced/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25797695-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25797695)

Embaralha sem deixar dois vizinhos iguais, e todas as ordens válidas têm a mesma probabilidade.

```rust
let mut rng = rand::rng();

// Never two songs of the same artist together.
spaced::shuffle(&mut songs, |song| song.artist, &mut rng)?;

// Up to two trials in a row with the same condition.
spaced::Shuffle::new().max_run(2).shuffle(&mut trials, |trial| trial.condition, &mut rng)?;
```

Serve para playlists sem o mesmo artista duas vezes seguidas, perguntas sem repetir o tema, anúncios
sem repetir a marca, ou as tentativas de um experimento.

## Uso

```sh
cargo add spaced rand
```

- A função fornece o grupo de cada elemento: um número, um `&'static str`, ou qualquer coisa com `Eq`
  e `Hash`.
- `Shuffle::order` recebe só os grupos, inclusive emprestados, como `&String`, e devolve as novas
  posições.
- Funciona com qualquer gerador do `rand` 0.10, então a mesma semente dá a mesma ordem.

Se músicas demais são do mesmo artista, como 5 de 8, não existe nenhuma ordem válida. Nesse caso, as
músicas ficam como estão, e o erro traz o grupo e o menor `max_run` possível. Para sempre obter uma
ordem, use esse valor:

```rust
match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
    Err(Error::Impossible { max_run, .. }) => {
        Shuffle::new().max_run(max_run).shuffle(&mut songs, artist, &mut rng)?;
    }
    other => other?,
}
```

`cargo run --example playlist` faz isso.

## Por que não de um jeito simples

- **Embaralhar até ficar válido.** Com 100 músicas de 10 artistas, só 1 em cada 12.486 ordens é
  válida. Com 80 tentativas de 4 condições, 1 em cada 2.650 milhões.
- **Tirar sempre do grupo que tem mais elementos restantes.** Com grupos de 4, 2 e 2, há 24 ordens
  válidas, e só 8 delas podem sair.
- **Tirar ao acaso dos outros grupos, e recomeçar se não sobrar nenhum.** Com os mesmos grupos, é
  preciso recomeçar 44% das vezes, e algumas ordens saem o dobro de vezes de outras.

`spaced` conta quantas ordens válidas existem e usa as contagens para escolher uma.

## Como funciona

Os grupos entram um a um, cortados em blocos. Onde dois elementos do mesmo grupo ficam juntos, algum
dos grupos seguintes precisa entrar entre eles. Basta saber quantos desses lugares existem para contar
de quantas maneiras o resto pode ser colocado. As contagens são de Eifler, Reid e Roselle,
["Sequences with adjacent elements unequal"](https://doi.org/10.1007/bf01819761), 1971, e escolher com elas é o método de
Flajolet, Zimmermann e Van Cutsem, ["A calculus for the random generation of labelled
combinatorial structures"](https://doi.org/10.1016/0304-3975(94)90226-7), 1994.

Se há muitos grupos pequenos, é mais rápido embaralhar até ficar válido, e é isso que ela faz. As
probabilidades são as mesmas.

| Elementos | Grupos | `max_run` | Tempo |
|---|---|---|---|
| 100 | 10 | 1 | 0,09 ms |
| 1.000 | 100 | 1 | 7 ms |
| 10.000 | 1.000 | 1 | 0,1 s |
| 10.000 | 10 | 1 | 0,6 s |
| 400 | 4 | 2 | 0,25 s |
| 700 | 4 | 2 | 2,2 s |

Se for demorar demais, ela devolve `Error::TooLarge`. O limite fica perto de 40.000 elementos em 10
grupos, ou 700 em 4 grupos se dois puderem ficar juntos. Logo abaixo dele, uma ordem levou de 2 a 30
segundos. As mais lentas tinham muitos milhares de grupos pequenos e alguns poucos grandes.

## Artigo

As demonstrações, um limite para o erro de arredondamento e os testes em maior escala estão em um
preprint de [Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Uniform Sampling of Multiset Permutations with Bounded Runs"](https://doi.org/10.5281/zenodo.25797695), 2026 (em inglês).

Para citar o artigo ou este crate, use [CITATION.cff](../CITATION.cff).

## Antes de usar

- Ela só olha para os vizinhos. Não promete que haja cinco músicas entre duas do mesmo artista, o que
  é outro problema, e muito mais difícil.
- Há um único grupo para cada elemento: não o artista e o gênero ao mesmo tempo.
- O fim de uma lista e o começo da seguinte não são comparados.
- As contagens têm 13 dígitos corretos, não todos. Não é possível perceber isso nas ordens.
- Não use se alguém puder ganhar algo adivinhando a ordem, a não ser com um gerador feito para isso.

## Como ela é testada

- 40 totais de até 199 elementos, contra números inteiros em Python com outra fórmula: são iguais com
  13 dígitos.
- Em 9 casos pequenos, todas as ordens válidas são listadas: todas elas saem, nenhuma outra sai, e
  com a mesma frequência (teste de χ²).
- Em 7 casos de 22 a 64 elementos, a frequência com que o primeiro e o terceiro são do mesmo grupo,
  contra a probabilidade exata calculada em Python.
- Com grupos aleatórios, a ordem é válida se existe alguma; se não existe, o `max_run` do erro é o
  menor possível.

## Versão mínima de Rust suportada

Rust 1.88. O crate depende apenas de `rand_core`.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/spaced/discussions) para
perguntas.

## Licença

O [spaced](https://github.com/fernandodilland/spaced) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
