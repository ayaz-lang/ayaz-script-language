use crate::ayaz_answer::AyazAnswer;
use crate::ayaz_colour::AyazColour;
use crate::ayaz_shelf::{AyazShelf, AyazShelfPage};
use crate::ayaz_talk::AyazTalk;
use ayaz_host::AyazJson;
use ayaz_lexer::{AyazError, AyazVocabulary};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Duration;

/// Speaks with an editor in the language that editors have in common, the Language Server Protocol.
/// The editor asks, and `ayaz-language-service` knows the answer; here it is only carried over.
pub struct AyazServer {
    /// The projects.
    pub shelf: AyazShelf,
    /// The files that show a mistake now, by their project, so that it can be taken away again.
    marked: HashMap<String, BTreeSet<String>>,
}

/// What comes back for a question: an answer, or why there is none.
pub type AyazReply = Result<AyazJson, String>;

impl AyazServer {
    /// So long nobody has to type before the mistakes are shown. Whoever is in the middle of a word
    /// is not disturbed.
    const REST: Duration = Duration::from_millis(60);

    /// Speaks until the editor is gone.
    pub fn run(words: AyazVocabulary) {
        let mut own = Self { shelf: AyazShelf::new(words), marked: HashMap::new() };
        let talk = AyazTalk::begin();
        loop {
            let rest = (!own.shelf.changed.is_empty()).then_some(Self::REST);
            let Ok(message) = talk.next(rest) else { return };
            let Some(message) = message else {
                for root in std::mem::take(&mut own.shelf.changed) {
                    own.mark(&root);
                }
                continue;
            };
            let method = message.get("method").text();
            if method == "exit" {
                return;
            }
            let answer = own.hear(method, message.get("params"));
            // What has no number is no question, and an answer of the editor has no name.
            if !method.is_empty() && *message.get("id") != AyazJson::Null {
                AyazTalk::answer(message.get("id"), answer);
            }
        }
    }

    /// Hears one message, and finds the answer.
    fn hear(&mut self, method: &str, given: &AyazJson) -> AyazReply {
        let document = given.get("textDocument");
        let uri = document.get("uri").text();
        match method {
            "initialize" => return Ok(Self::what_it_can()),
            "textDocument/didOpen" => self.shelf.write(uri, document.get("text").text()),
            "textDocument/didChange" => {
                if let Some(last) = given.get("contentChanges").all().last() {
                    self.shelf.write(uri, last.get("text").text());
                }
            }
            "textDocument/didClose" => self.shelf.close(uri),
            "workspace/didChangeWatchedFiles" => {
                for change in given.get("changes").all() {
                    self.shelf.touch_disk(change.get("uri").text());
                }
            }
            "workspace/symbol" => return Ok(self.find_symbols(given.get("query").text())),
            _ => {
                let Some(page) = self.shelf.page(uri) else { return Ok(AyazJson::Null) };
                return self.ask(method, given, &page);
            }
        }
        Ok(AyazJson::Null)
    }

    /// Answers a question about a page.
    fn ask(&self, method: &str, given: &AyazJson, page: &AyazShelfPage) -> AyazReply {
        let answer = AyazAnswer { server: self, page, given };
        let found = match method {
            "textDocument/semanticTokens/full" => Some(answer.colours()),
            "textDocument/hover" => answer.tell(),
            "textDocument/definition" => answer.places(true),
            "textDocument/references" => answer.places(false),
            "textDocument/documentHighlight" => answer.same_here(),
            "textDocument/prepareRename" => answer.name_here(),
            "textDocument/rename" => return answer.rename(),
            "textDocument/completion" => Some(answer.propose()),
            "textDocument/codeAction" => Some(answer.repair()),
            "textDocument/documentSymbol" => Some(answer.symbols()),
            _ => None,
        };
        Ok(found.unwrap_or_default())
    }

    /// What an editor may ask.
    fn what_it_can() -> AyazJson {
        let colours = AyazColour::ALL.map(|(_, name)| AyazJson::from(name));
        let legend = AyazJson::object([
            ("tokenTypes", AyazJson::list(colours)),
            ("tokenModifiers", AyazJson::list(["declaration".into()])),
        ]);
        let triggers = AyazJson::list([".", "@", "(", " "].map(AyazJson::from));
        // 1 says that the editor sends the whole page each time.
        let mut can = AyazJson::object([("textDocumentSync", 1.into())]);
        for name in [
            "hoverProvider",
            "definitionProvider",
            "referencesProvider",
            "documentHighlightProvider",
            "documentSymbolProvider",
            "workspaceSymbolProvider",
            "codeActionProvider",
        ] {
            can = can.with(name, true);
        }
        let colours = AyazJson::object([("legend", legend), ("full", true.into())]);
        let can = can
            .with("renameProvider", AyazJson::object([("prepareProvider", true.into())]))
            .with("completionProvider", AyazJson::object([("triggerCharacters", triggers)]))
            .with("semanticTokensProvider", colours);
        let version = env!("CARGO_PKG_VERSION");
        let name = AyazJson::object([("name", "ayaz in Rust".into()), ("version", version.into())]);
        AyazJson::object([("serverInfo", name), ("capabilities", can)])
    }

    /// Tells the editor of every mistake of a project, and that those from before are gone.
    fn mark(&mut self, root: &str) {
        let service = self.shelf.project(root);
        let mut files: BTreeMap<String, Vec<AyazJson>> = BTreeMap::new();
        for file in self.marked.remove(root).unwrap_or_default() {
            files.insert(file, Vec::new());
        }
        for mistake in service.mistakes() {
            let file = mistake.place.file.to_string();
            files.entry(file).or_default().push(Self::mistake(mistake));
        }
        let is_marked = |(file, all): (&String, &Vec<_>)| (!all.is_empty()).then(|| file.clone());
        self.marked.insert(root.to_string(), files.iter().filter_map(is_marked).collect());
        for (file, all) in files {
            let uri = self.shelf.uri_of(root, &file);
            let given = [("uri", uri.into()), ("diagnostics", AyazJson::List(all))];
            AyazTalk::send(AyazJson::object([
                ("method", "textDocument/publishDiagnostics".into()),
                ("params", AyazJson::object(given)),
            ]));
        }
    }

    /// One mistake. What nobody uses is shown pale, and for that stands the 1 behind `tags`.
    fn mistake(own: &AyazError) -> AyazJson {
        let message = &own.message;
        let is_idle = message.contains("is never used.") || message.ends_with("is not used here.");
        let tags = is_idle.then_some(AyazJson::from(1));
        let place = &own.place;
        AyazJson::object([
            ("range", AyazAnswer::range(place.line, place.column, Self::length(own))),
            ("severity", 1.into()),
            ("code", own.said.name().into()),
            ("source", "ayaz".into()),
            ("message", message.as_str().into()),
            ("tags", AyazJson::list(tags)),
        ])
    }

    /// A mistake says where it begins. The mark goes on to the end of the word, or of the address.
    fn length(own: &AyazError) -> usize {
        let mut far = 1;
        let front = own.place.text.char_indices().find(|(_, sign)| {
            let is_there = far >= own.place.column;
            far += sign.len_utf16();
            is_there
        });
        let Some((at, first)) = front else { return 1 };
        let rest = own.place.text.split_at_checked(at).map_or("", |(_, rest)| rest);
        let count = |text: &str| text.encode_utf16().count();
        if first == '"' {
            let end = rest.char_indices().skip(1).find(|(_, sign)| *sign == '"');
            let text = end.and_then(|(at, _)| rest.split_at_checked(at + 1));
            return count(text.map_or(rest, |(text, _)| text));
        }
        let is_inside = |sign: &char| {
            sign.is_alphanumeric() || *sign == '_' || first == '@' && "@.".contains(*sign)
        };
        let length = rest.chars().take_while(is_inside).map(char::len_utf16).sum::<usize>();
        length.max(1)
    }

    /// Everybody in the open projects whose name has these letters in it.
    fn find_symbols(&mut self, query: &str) -> AyazJson {
        let query = query.to_lowercase();
        let mut found = Vec::new();
        for root in self.shelf.roots() {
            let service = self.shelf.project(&root);
            let all = service.names().filter_map(|id| service.meaning(id));
            for own in all.filter(|own| own.name.to_lowercase().contains(&query)) {
                let uri = self.shelf.uri_of(&root, &own.place.file);
                let place = [("uri", uri.into()), ("range", AyazAnswer::range_of(own))];
                found.push(AyazJson::object([
                    ("name", own.name.as_str().into()),
                    ("kind", AyazAnswer::symbol_kind(own.kind).into()),
                    ("containerName", own.package.as_str().into()),
                    ("location", AyazJson::object(place)),
                ]));
            }
        }
        AyazJson::List(found)
    }
}
