//! Shuffles a playlist, and never plays the same artist twice in a row if it is possible.

use spaced::{Error, Shuffle};

const SONGS: &[Song] = &[
    ("Bach", "Air"),
    ("Bach", "Toccata and Fugue"),
    ("Bach", "Badinerie"),
    ("Bach", "Prelude in C"),
    ("Satie", "Gymnopédie No. 1"),
    ("Satie", "Gnossienne No. 1"),
    ("Chopin", "Nocturne No. 2"),
    ("Chopin", "Minute Waltz"),
];

type Song = (&'static str, &'static str);

fn play(songs: &[Song]) -> Result<(), Error> {
    let mut rng = rand::rng();
    let mut songs = songs.to_vec();
    let artist = |song: &Song| song.0;
    match Shuffle::new().shuffle(&mut songs, artist, &mut rng) {
        // There are too many of one. The error has the smallest number that is possible.
        Err(Error::Impossible { max_run, .. }) => {
            println!("Up to {max_run} in a row:");
            Shuffle::new()
                .max_run(max_run)
                .shuffle(&mut songs, artist, &mut rng)?;
        }
        other => other?,
    }
    for (artist, song) in songs {
        println!("  {artist}: {song}");
    }
    Ok(())
}

fn main() -> Result<(), Error> {
    println!("All the songs:");
    play(SONGS)?;
    println!("Only the first five, four of the same artist.");
    play(&SONGS[..5])
}
