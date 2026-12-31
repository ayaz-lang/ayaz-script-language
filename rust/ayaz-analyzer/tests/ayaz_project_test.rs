//! Holds the names, the types and what they offer against the reader in C#.
//!
//! `dotnet run --project csharp/Ayaz.Language.Tests -- photograph projects <album> 1000` writes the
//! album, and with `AYAZ_PROJECTS` another one is taken.
//!
//! In one place ours knows better: two letters that have changed places are one slip for it, so
//! `thing_ba` is answered with `thing_ab`. There the album was corrected by hand.

use ayaz_analyzer::{
    AyazAnalyzer, AyazDeclaration, AyazModel, AyazOffer, AyazOfferKind, AyazSymbolId, AyazValueType,
};
use ayaz_lexer::{AyazError, AyazLexer, AyazVocabulary};
use ayaz_parser::{AyazParser, AyazProject};

#[test]
fn the_projects_are_the_same() {
    let own = format!("{}/tests/projects.txt", env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("AYAZ_PROJECTS").unwrap_or(own);
    let album = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<_> = album.lines().collect();
    let (mut clean, mut formed, mut same_name, mut wrong) = (0, 0, 0, Vec::new());
    let is_new = |last: &&str, next: &&str| !next.starts_with('=') || last.starts_with('|');
    for photo in lines.chunk_by(|last, next| is_new(last, next)) {
        let is_page = |line: &&&str| line.starts_with(['=', '|']);
        let pages: Vec<_> = photo.iter().take_while(is_page).copied().collect();
        let said: Vec<_> = photo.iter().skip_while(is_page).copied().collect();
        let ours = say(&pages);
        // In C# there is only one thing of each name in the whole project. Here the address counts.
        if said.iter().any(|line| line.contains("The host calls a thing by its name,")) {
            same_name += 1;
            continue;
        }
        let is_wrong = said.first().is_some_and(|line| line.starts_with('!'));
        *(if is_wrong { &mut formed } else { &mut clean }) += 1;
        if ours != said && !says_more(&said, &ours) {
            wrong.push(format!("{}\n  teacher: {said:#?}\n  ours: {ours:#?}", pages.join("\n")));
        }
    }
    println!(
        "{clean} clean, {formed} with a mistake, {same_name} with one name twice; {} differ",
        wrong.len()
    );
    assert!(clean > 50 && formed > 50, "There is no album at {path}");
    wrong.truncate(6);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// He cuts the way up from a type that has a trait twice, and so he does not see that the next one
/// has it twice, too.
fn says_more(said: &[&str], ours: &[String]) -> bool {
    let is_trait = |line: &&str| line.contains("' has the trait '");
    let is_more = |line: &String| is_trait(&line.as_str()) || said.contains(&line.as_str());
    said.iter().any(is_trait)
        && ours.iter().all(is_more)
        && said.iter().all(|line| ours.iter().any(|own| own == line))
}

/// Reads all the files, and says what was found, as the teacher does.
fn say(pages: &[&str]) -> Vec<String> {
    let vocabulary = AyazVocabulary::standard();
    let mut mistakes: Vec<AyazError> = Vec::new();
    let mut all = Vec::new();
    for file in pages.chunks(2) {
        let [name, text] = file else { continue };
        let name = name.trim_start_matches('=');
        let text = text.trim_start_matches('|').replace("\\n", "\n");
        let (lines, wrong) = AyazLexer::new(name, &text, &vocabulary).read();
        let (page, more) = AyazParser::new(name, &vocabulary).read(lines);
        mistakes.extend(wrong.into_iter().chain(more));
        all.extend(page);
    }
    let (model, found) = AyazAnalyzer::new(&AyazProject::new(all), &vocabulary).read();
    if mistakes.is_empty() {
        mistakes = found;
    }
    mistakes.sort_by_key(|own| (own.place.file.clone(), own.place.line, own.place.column));
    // That nobody needs something is no reason not to look at the rest.
    let is_unused = |own: &AyazError| {
        let message = &own.message;
        message.contains("is never used.") || message.contains("is not used here.")
    };
    let lines = mistakes.iter().map(|own| {
        let sign = if is_unused(own) { '?' } else { '!' };
        format!("{sign}{}", own.to_string().replace('\n', "\\n"))
    });
    let lines: Vec<_> = lines.collect();
    if !mistakes.iter().all(is_unused) {
        return lines;
    }
    let mut symbols: Vec<_> = model.symbols().map(|(id, own)| (own.address(), id)).collect();
    symbols.sort();
    let symbols = symbols.iter().flat_map(|(_, id)| say_symbol(&model, *id, &vocabulary));
    lines.into_iter().chain(symbols).collect()
}

fn address(model: &AyazModel, id: AyazSymbolId) -> String {
    model.symbol(id).map(|own| own.address()).unwrap_or_default()
}

fn say_symbol(model: &AyazModel, id: AyazSymbolId, vocabulary: &AyazVocabulary) -> Vec<String> {
    let Some(symbol) = model.symbol(id) else { return Vec::new() };
    let secret = if symbol.declaration.is_secret() { " secret" } else { "" };
    let own = symbol.address();
    let kind = symbol.own.kind.map(|kind| address(model, kind));
    let word = match &symbol.declaration {
        AyazDeclaration::Constant(_) => return vec![format!(".const {own}{secret}")],
        AyazDeclaration::Definition(_) => {
            return vec![format!(".def {own}{secret} {}", kind.unwrap_or_default())];
        }
        AyazDeclaration::Type(_) if model.is_trait(id) => "trait",
        AyazDeclaration::Type(_) => "type",
        _ => return Vec::new(),
    };
    let extends = kind.map(|kind| format!(" extends {kind}")).unwrap_or_default();
    let traits: String =
        symbol.own.traits.iter().map(|&id| format!(" {}", address(model, id))).collect();
    let mut names: Vec<_> = model.line_of(id).iter().flat_map(|&up| model.offers_of(up)).collect();
    names.sort();
    names.dedup_by(|next, last| next.0 == last.0);
    let offers = names.iter().filter_map(|(name, _)| model.offer(model.offer_of(id, name)?));
    let offers = offers.map(|offer| say_offer(model, offer, vocabulary));
    std::iter::once(format!(".{word} {own}{secret}{extends}{traits}")).chain(offers).collect()
}

fn say_offer(model: &AyazModel, own: &AyazOffer, vocabulary: &AyazVocabulary) -> String {
    let kind = match own.kind {
        AyazOfferKind::Order => "order".to_string(),
        AyazOfferKind::Question(basic) => vocabulary.spelling_of(basic).to_string(),
        AyazOfferKind::Many(id) => format!("many {}", address(model, id)),
        AyazOfferKind::Event => "event".to_string(),
    };
    let takes = own.takes.iter().map(|one| match one {
        AyazValueType::Basic(basic) => vocabulary.spelling_of(*basic).to_string(),
        AyazValueType::Thing(id) => address(model, *id),
    });
    let when = own.when.as_ref().map(|when| format!(" when {}", when.to_text(vocabulary)));
    let tells: String = own.tells.iter().map(|tell| format!(" {tell}")).collect();
    format!(
        ".  {}.{} {kind} ({}){}{tells}",
        address(model, own.owner),
        own.name,
        takes.collect::<Vec<_>>().join(", "),
        when.unwrap_or_default()
    )
}

/// The real pages under `samples`. They have been played, so everything in them makes sense,
/// and every script of them is understood to its last line.
#[test]
fn the_samples_make_sense() {
    let vocabulary = AyazVocabulary::standard();
    let samples = [
        ("evening/src", ["evening/home/Evening.ayaz", "evening/world/World.ayaz"]),
        ("blind/src", ["blind/body/Body.ayaz", "blind/player/Player.ayaz"]),
    ];
    for (sample, files) in samples {
        let pages = files.map(|file| {
            let path = format!("{}/../../samples/{sample}/{file}", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(path).unwrap_or_default();
            let (lines, _) = AyazLexer::new(file, &text, &vocabulary).read();
            let (page, mistakes) = AyazParser::new(file, &vocabulary).read(lines);
            assert_eq!(mistakes, []);
            page.unwrap_or_default()
        });
        let count: usize = pages.iter().map(|page| page.scripts.len()).sum();
        let (model, mistakes) = AyazAnalyzer::new(&AyazProject::new(pages), &vocabulary).read();
        let mistakes: Vec<_> = mistakes.iter().map(ToString::to_string).collect();
        assert!(mistakes.is_empty(), "{}", mistakes.join("\n"));
        assert!(count > 3 && model.scripts.len() == count, "{sample}");
    }
}
