//! Holds the arithmetic against the `decimal` of C#.
//!
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph numbers <album> 3000` writes the
//! album, and with `AYAZ_NUMBERS` another one is taken. In each line stand two numbers, and what
//! comes out of `+`, `-`, `*`, `/` and `mod`; a `!` when it is too big.

use ayaz_lexer::AyazNumber;

#[test]
fn the_numbers_are_the_same() {
    let own = format!("{}/tests/numbers.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_NUMBERS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let mut wrong = Vec::new();
    for line in album.lines() {
        let words: Vec<_> = line.split(' ').collect();
        let [a, b, said @ ..] = words.as_slice() else { continue };
        let (Some(a), Some(b)) = (AyazNumber::parse(a), AyazNumber::parse(b)) else {
            wrong.push(format!("{line}: no number"));
            continue;
        };
        let ours = [a.plus(b), a.minus(b), a.multiplied_by(b), a.divided_by(b), a.rest_of(b)];
        let is_same = |(own, said): (&Option<AyazNumber>, &&str)| *own == AyazNumber::parse(said);
        if said.len() != 5 || !ours.iter().zip(said).all(is_same) {
            let ours = ours.map(|own| own.map_or("!".to_string(), |own| own.to_string()));
            wrong.push(format!("{line}\n  ours: {}", ours.join(" ")));
        }
    }
    println!("{} lines, {} differ", album.lines().count(), wrong.len());
    assert!(album.lines().count() > 500, "There is no album at {path}");
    wrong.truncate(10);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
