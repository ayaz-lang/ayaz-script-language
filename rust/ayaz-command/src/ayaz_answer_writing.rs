use crate::ayaz_answer::AyazAnswer;
use ayaz_host::AyazJson;
use ayaz_language_service::{AyazMeaningKind, AyazProposal};
use ayaz_lexer::AyazKeyword;
use std::collections::HashSet;

/// Helps somebody who writes.
impl AyazAnswer<'_> {
    /// What may be written here.
    pub fn propose(&self) -> AyazJson {
        let (line, column) = self.pointed();
        let (from, all) = self.page.service.propose(&self.page.file, line, column);
        let (mut had, mut items) = (HashSet::new(), Vec::new());
        for own in &all {
            if had.insert((&own.label, &own.needs)) {
                let range = Self::range(line, from, column.saturating_sub(from));
                items.push(self.proposal(own, range, items.len()));
            }
        }
        AyazJson::object([("isIncomplete", false.into()), ("items", AyazJson::List(items))])
    }

    /// One proposal. They keep the order in which they were found, and what needs a line more at
    /// the top comes last.
    fn proposal(&self, own: &AyazProposal, range: AyazJson, at: usize) -> AyazJson {
        let edit = [("range", range), ("newText", own.text.as_str().into())];
        let mut item = AyazJson::object([
            ("label", own.label.as_str().into()),
            ("kind", Self::item_kind(own.kind).into()),
            ("detail", own.detail.as_str().into()),
            ("sortText", format!("{}{at:04}", u8::from(own.needs.is_some())).into()),
            ("textEdit", AyazJson::object(edit)),
        ]);
        if own.text.contains('$') {
            // 2 says that `$0` is a place, and no text.
            item = item.with("insertTextFormat", 2);
        }
        let is_open = own.text.ends_with(".$0") || own.text.ends_with("($0)");
        if own.kind == AyazMeaningKind::Package || is_open {
            // Something has to follow, so the list opens again.
            let again = [("title", "".into()), ("command", "editor.action.triggerSuggest".into())];
            item = item.with("command", AyazJson::object(again));
        }
        match &own.needs {
            Some(needs) => item
                .with("additionalTextEdits", AyazJson::list([self.add_line(needs)]))
                .with("labelDetails", AyazJson::object([("description", needs.as_str().into())])),
            None => item,
        }
    }

    /// The number of a picture beside a proposal.
    fn item_kind(kind: AyazMeaningKind) -> usize {
        match kind {
            AyazMeaningKind::Function => 2,
            AyazMeaningKind::Script | AyazMeaningKind::Math => 3,
            AyazMeaningKind::Field => 5,
            AyazMeaningKind::Type => 7,
            AyazMeaningKind::Trait => 8,
            AyazMeaningKind::Unit => 11,
            AyazMeaningKind::Measure => 12,
            AyazMeaningKind::Keyword => 14,
            AyazMeaningKind::Package => 19,
            AyazMeaningKind::Constant => 21,
            AyazMeaningKind::Event => 23,
            _ => 6,
        }
    }

    /// Puts a `use` below the last one, or below the package.
    fn add_line(&self, needs: &str) -> AyazJson {
        let lines = self.page.service.lines(&self.page.file);
        let begins = |keyword| {
            let word = format!("{} ", self.server.shelf.words().spelling_of(keyword));
            move |line: &String| line.starts_with(&word)
        };
        let last = lines.iter().rposition(begins(AyazKeyword::Use));
        let front = if last.is_some() { "\n" } else { "\n\n" };
        let last = last.or_else(|| lines.iter().position(begins(AyazKeyword::Package)));
        let Some((at, line)) = last.and_then(|at| Some((at, lines.get(at)?))) else {
            let text = format!("{needs}\n\n");
            return AyazJson::object([("range", Self::range(1, 1, 0)), ("newText", text.into())]);
        };
        let end = line.encode_utf16().count() + 1;
        let text = format!("{front}{needs}");
        AyazJson::object([("range", Self::range(at + 1, end, 0)), ("newText", text.into())])
    }

    /// Some mistakes say themselves what helps. Then it is one click.
    pub fn repair(&self) -> AyazJson {
        let mut actions = Vec::new();
        for mistake in self.given.get("context").get("diagnostics").all() {
            for (title, edit) in self.repairs(mistake) {
                let uri = self.given.get("textDocument").get("uri").text().to_string();
                let changes = AyazJson::Object(vec![(uri, AyazJson::list([edit]))]);
                actions.push(AyazJson::object([
                    ("title", title.into()),
                    ("kind", "quickfix".into()),
                    ("isPreferred", true.into()),
                    ("diagnostics", AyazJson::list([mistake.clone()])),
                    ("edit", AyazJson::object([("changes", changes)])),
                ]));
            }
        }
        AyazJson::List(actions)
    }

    /// What helps against one mistake: how it is called, and what is written.
    fn repairs(&self, mistake: &AyazJson) -> Vec<(String, AyazJson)> {
        let (message, range) = (mistake.get("message").text(), mistake.get("range"));
        let start = range.get("start");
        let (line, column) = (start.get("line").count(), start.get("character").count());
        let write = |range: AyazJson, text: &str| {
            AyazJson::object([("range", range), ("newText", text.into())])
        };
        let mut all = Vec::new();
        if let Some(needs) = Self::between(message, "Write '", "' at the top.") {
            all.push((format!("Write '{needs}'"), self.add_line(needs)));
        }
        if let Some(meant) = Self::between(message, "Did you mean '", "'?") {
            all.push((format!("Write '{meant}'"), write(range.clone(), meant)));
        }
        if message.starts_with("An event has no parentheses.") {
            let range = Self::range(line + 1, column + 1, 2);
            all.push(("Take the parentheses away".to_string(), write(range, "")));
        }
        if message.ends_with("is not used here.") {
            let (start, end) = (Self::position(line, 0), Self::position(line + 1, 0));
            let range = AyazJson::object([("start", start), ("end", end)]);
            all.push(("Take this line away".to_string(), write(range, "")));
        }
        all
    }

    /// What stands between these two in a text.
    fn between<'t>(text: &'t str, front: &str, behind: &str) -> Option<&'t str> {
        let (_, rest) = text.split_once(front)?;
        let (inside, _) = rest.split_once(behind)?;
        (!inside.contains('\'')).then_some(inside)
    }
}
