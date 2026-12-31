//! The pages about the language are checked like code: every example is played, and what happens
//! has to be what stands below it. So a page can never say one thing while the language does
//! another.
//!
//! It is no part of the engine. `cargo test` calls it with the pages in `docs`.
//!
//! Whoever wants to read it all begins with `AyazPiece`, which cuts a page into its pieces, and
//! goes on to `AyazExample`, which plays one of them. How the pages are written stands in
//! `docs/rules/README.md`.

/// Plays an example.
mod ayaz_example;
/// What the host says in an example.
mod ayaz_example_host;
/// What only the page of an example declares.
mod ayaz_needed;
/// A page, cut into pieces.
mod ayaz_piece;
/// A page about one keyword.
mod ayaz_rule_page;
/// A page that tells something from its beginning to its end.
mod ayaz_told_page;

pub use ayaz_example::AyazExample;
pub use ayaz_piece::AyazPiece;
pub use ayaz_rule_page::AyazRulePage;
pub use ayaz_told_page::AyazToldPage;
