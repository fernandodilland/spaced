# spaced

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![crates.io downloads](https://img.shields.io/crates/d/spaced?style=social&logo=rust)](https://crates.io/crates/spaced)
[![docs.rs](https://img.shields.io/docsrs/spaced?style=social&logo=docsdotrs)](https://docs.rs/spaced)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/spaced/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/spaced/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25797695-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25797695)

Baraja sin dejar dos iguales juntos, y cada orden que cumple tiene la misma probabilidad.

```rust
let mut rng = rand::rng();

// Never two songs of the same artist together.
spaced::shuffle(&mut songs, |song| song.artist, &mut rng)?;

// Up to two trials in a row with the same condition.
spaced::Shuffle::new().max_run(2).shuffle(&mut trials, |trial| trial.condition, &mut rng)?;
```

Es para listas de canciones sin el mismo artista dos veces seguidas, preguntas sin repetir tema,
anuncios sin repetir marca, o los ensayos de un experimento.

## Uso

```sh
cargo add spaced rand
```

- La función da el grupo de cada elemento: un número, un `&'static str`, o cualquier cosa con `Eq` y
  `Hash`.
- `Shuffle::order` recibe solo los grupos, también prestados como `&String`, y devuelve las nuevas
  posiciones.
- Funciona con cualquier generador de `rand` 0.10, así que la misma semilla da el mismo orden.

Si demasiadas canciones son del mismo artista, como 5 de 8, no hay ningún orden. Entonces las
canciones se quedan como están, y el error trae el grupo y el menor `max_run` posible. Para tener
siempre un orden, usa ese:

```rust
match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
    Err(Error::Impossible { max_run, .. }) => {
        Shuffle::new().max_run(max_run).shuffle(&mut songs, artist, &mut rng)?;
    }
    other => other?,
}
```

`cargo run --example playlist` lo hace.

## Por qué no algo más simple

- **Barajar hasta que cumpla.** Con 100 canciones de 10 artistas, solo cumple 1 de cada 12,486
  órdenes. Con 80 ensayos de 4 condiciones, 1 de cada 2,650 millones.
- **Tomar siempre del grupo al que más le queda.** Con grupos de 4, 2 y 2 hay 24 órdenes que cumplen,
  y solo pueden salir 8.
- **Tomar al azar de los otros grupos, y empezar de nuevo si no queda ninguno.** Con los mismos grupos
  hay que empezar de nuevo 44 % de las veces, y unos órdenes salen el doble que otros.

`spaced` cuenta cuántos órdenes cumplen, y usa los conteos para elegir uno.

## Cómo funciona

Los grupos entran uno por uno, cortados en bloques. Donde quedan juntos dos elementos del mismo
grupo, alguno de los grupos siguientes tiene que ir en medio. Basta saber cuántos de esos lugares hay
para contar de cuántas maneras puede ir lo demás. Los conteos son de Eifler, Reid y Roselle,
["Sequences with adjacent elements unequal"](https://doi.org/10.1007/bf01819761), 1971, y elegir con ellos es el método de
Flajolet, Zimmermann y Van Cutsem, ["A calculus for the random generation of labelled combinatorial
structures"](https://doi.org/10.1016/0304-3975(94)90226-7), 1994.

Si hay muchos grupos chicos es más rápido barajar hasta que cumpla, y eso hace. Las probabilidades
son las mismas.

| Elementos | Grupos | `max_run` | Tiempo |
|---|---|---|---|
| 100 | 10 | 1 | 0.09 ms |
| 1,000 | 100 | 1 | 7 ms |
| 10,000 | 1,000 | 1 | 0.1 s |
| 10,000 | 10 | 1 | 0.6 s |
| 400 | 4 | 2 | 0.25 s |
| 700 | 4 | 2 | 2.2 s |

Si va a tardar demasiado, devuelve `Error::TooLarge`. El límite está cerca de 40,000 elementos en 10
grupos, o 700 en 4 grupos si puede haber dos juntos. Justo antes del límite, un orden tomó de 2 a 30
segundos. Los más lentos tenían muchos miles de grupos chicos y unos pocos grandes.

## Artículo

Las demostraciones, un límite para el error de redondeo y las pruebas a mayor escala están en un
preprint de [Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Exact Uniform Sampling of Multiset Permutations with Bounded Runs"](https://doi.org/10.5281/zenodo.25797695), 2026 (en inglés).

Para citar el artículo o esta librería, usa [CITATION.cff](../CITATION.cff).

## Antes de usarla

- Solo mira a los vecinos. No promete que haya cinco canciones entre dos del mismo artista, que es
  otro problema, y mucho más difícil.
- Cada elemento tiene un solo grupo: no el artista y el género a la vez.
- No compara el final de una lista con el inicio de la siguiente.
- Los conteos tienen 13 cifras correctas, no todas. No es posible notarlo en los órdenes.
- No la uses si alguien puede ganar algo adivinando el orden, salvo con un generador hecho para eso.

## Cómo se prueba

- 40 totales de hasta 199 elementos, contra enteros exactos en Python con otra fórmula: son iguales
  con 13 cifras.
- En 9 casos chicos se listan los órdenes que cumplen: salen todos, no sale ningún otro, y con la
  misma frecuencia (prueba de χ²).
- En 7 casos de 22 a 64 elementos, cada cuánto el primero y el tercero son del mismo grupo, contra la
  probabilidad exacta de Python.
- Con grupos al azar, el orden cumple si hay alguno, y si no, el `max_run` del error es el menor
  posible.

## Versión mínima de Rust

Rust 1.88. La única dependencia es `rand_core`.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/spaced/discussions) para las preguntas.

## Licencia

[spaced](https://github.com/fernandodilland/spaced) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
