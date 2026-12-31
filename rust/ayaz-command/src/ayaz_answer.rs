use crate::ayaz_colour::AyazColour;
use crate::ayaz_server::{AyazReply, AyazServer};
use crate::ayaz_shelf::AyazShelfPage;
use ayaz_host::AyazJson;
use ayaz_language_service::{AyazMeaning, AyazMeaningId, AyazMeaningKind, AyazSpoken};
use std::collections::BTreeMap;

/// Answers one question about a page. An editor counts lines and columns from 0, and people from 1.
pub struct AyazAnswer<'a> {
    /// Who was asked.
    pub server: &'a AyazServer,
    /// The page.
    pub page: &'a AyazShelfPage,
    /// What came with the question.
    pub given: &'a AyazJson,
}

impl AyazAnswer<'_> {
    /// A place in a line.
    pub fn position(line: usize, column: usize) -> AyazJson {
        AyazJson::object([("line", line.into()), ("character", column.into())])
    }

    /// Some letters of a line, counted as people count.
    pub fn range(line: usize, column: usize, length: usize) -> AyazJson {
        let (line, column) = (line.saturating_sub(1), column.saturating_sub(1));
        AyazJson::object([
            ("start", Self::position(line, column)),
            ("end", Self::position(line, column + length)),
        ])
    }

    /// Where something got its name.
    pub fn range_of(own: &AyazMeaning) -> AyazJson {
        Self::range(own.place.line, own.place.column, own.name.encode_utf16().count())
    }

    /// Where a word stands.
    fn range_of_word(own: &AyazSpoken) -> AyazJson {
        Self::range(own.place.line, own.place.column, own.length)
    }

    /// The place at which somebody points.
    pub fn pointed(&self) -> (usize, usize) {
        let place = self.given.get("position");
        (place.get("line").count() + 1, place.get("character").count() + 1)
    }

    /// The word there, and what it means.
    fn word(&self) -> Option<(&AyazSpoken, AyazMeaningId, &AyazMeaning)> {
        let (line, column) = self.pointed();
        let word = self.page.service.at(&self.page.file, line, column)?;
        let id = word.meaning?;
        Some((word, id, self.page.service.meaning(id)?))
    }

    /// The colour of every word. Each has five numbers, and the first two are counted from the word
    /// before it.
    pub fn colours(&self) -> AyazJson {
        let (mut numbers, mut last) = (Vec::new(), (1, 1));
        for word in self.page.service.words(&self.page.file) {
            let colour = AyazColour::number_of(word.kind);
            let (line, column) = (word.place.line, word.place.column);
            let from = if line == last.0 { last.1 } else { 1 };
            let own = [line - last.0, column - from, word.length, colour];
            numbers.extend(own.map(AyazJson::from));
            numbers.push(usize::from(word.is_declaration).into());
            last = (line, column);
        }
        AyazJson::object([("data", AyazJson::List(numbers))])
    }

    /// What is told about a word when somebody points at it.
    pub fn tell(&self) -> Option<AyazJson> {
        let (word, id, _) = self.word()?;
        let (code, note) = self.page.service.tell(id);
        let mut text = format!("```ayaz\n{code}\n```");
        if !note.is_empty() {
            text += &format!("\n\n{note}");
        }
        // Where it comes from, whole, so that nobody has to guess which one is meant.
        if let Some(address) = self.page.service.address_of(id) {
            text = format!("`{address}`\n\n{text}");
        }
        let contents = [("kind", "markdown".into()), ("value", text.into())];
        Some(AyazJson::object([
            ("contents", AyazJson::object(contents)),
            ("range", Self::range_of_word(word)),
        ]))
    }

    /// Where it is declared, or everywhere it is spoken of.
    pub fn places(&self, is_declared: bool) -> Option<AyazJson> {
        let (_, id, _) = self.word()?;
        let without = AyazJson::Truth(false);
        let context = self.given.get("context");
        let leaves_out = !is_declared && *context.get("includeDeclaration") == without;
        let all = self.page.service.all_of(id).filter(|word| {
            if is_declared { word.is_declaration } else { !(leaves_out && word.is_declaration) }
        });
        Some(AyazJson::list(all.map(|word| {
            let uri = self.server.shelf.uri_of(&self.page.root, &word.place.file);
            AyazJson::object([("uri", uri.into()), ("range", Self::range_of_word(word))])
        })))
    }

    /// The same word on this page.
    pub fn same_here(&self) -> Option<AyazJson> {
        let (_, id, _) = self.word()?;
        let all = self.page.service.words(&self.page.file).iter();
        let same = all.filter(|word| word.meaning == Some(id));
        Some(AyazJson::list(
            same.map(|word| AyazJson::object([("range", Self::range_of_word(word))])),
        ))
    }

    /// The name that somebody wants to change.
    pub fn name_here(&self) -> Option<AyazJson> {
        self.word().map(|(word, _, _)| Self::range_of_word(word))
    }

    /// Another name, at every place.
    pub fn rename(&self) -> AyazReply {
        let name = self.given.get("newName").text().trim();
        let (_, id, meaning) = self.word().ok_or("No name stands here.")?;
        let why = self.page.service.why_not(id, name).filter(|_| name != meaning.name);
        if let Some(why) = why {
            return Err(why);
        }
        let mut files: BTreeMap<String, Vec<AyazJson>> = BTreeMap::new();
        for word in self.page.service.all_of(id) {
            let uri = self.server.shelf.uri_of(&self.page.root, &word.place.file);
            let edit = [("range", Self::range_of_word(word)), ("newText", name.into())];
            files.entry(uri).or_default().push(AyazJson::object(edit));
        }
        let files = files.into_iter().map(|(uri, all)| (uri, AyazJson::List(all)));
        Ok(AyazJson::object([("changes", AyazJson::Object(files.collect()))]))
    }

    /// Everybody who is declared on the page.
    pub fn symbols(&self) -> AyazJson {
        let service = &self.page.service;
        let all = service.names().filter_map(|id| service.meaning(id));
        let mut all: Vec<_> = all.filter(|own| *own.place.file == *self.page.file).collect();
        all.sort_by_key(|own| own.place.line);
        AyazJson::list(all.into_iter().map(|own| {
            AyazJson::object([
                ("name", own.name.as_str().into()),
                ("kind", Self::symbol_kind(own.kind).into()),
                ("detail", AyazColour::name_of(own.kind).into()),
                ("range", Self::range_of(own)),
                ("selectionRange", Self::range_of(own)),
            ])
        }))
    }

    /// The number of a picture beside a name in a list of names.
    pub fn symbol_kind(kind: AyazMeaningKind) -> usize {
        match kind {
            AyazMeaningKind::Type => 5,
            AyazMeaningKind::Function => 6,
            AyazMeaningKind::Trait => 11,
            AyazMeaningKind::Script => 12,
            AyazMeaningKind::Constant => 14,
            AyazMeaningKind::Measure => 16,
            AyazMeaningKind::Event => 24,
            _ => 13,
        }
    }
}
