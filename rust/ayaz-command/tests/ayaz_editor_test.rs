//! Speaks with `ayaz lsp` as an editor does: opens a page that is not on the disk, types, asks.

#[path = "../src/ayaz_uri.rs"]
mod ayaz_uri;

use ayaz_host::{AyazJson, AyazJsonReader};
use ayaz_uri::AyazUri;
use std::io::{BufRead, BufReader, Error, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// The page of which everything is asked.
const PAGE: &str = "file:///nowhere/first/src/first/home/Home.ayaz";

/// An editor, as small as it can be.
struct AyazEditor {
    /// The program beside it.
    child: Child,
    /// Where one speaks to it.
    input: ChildStdin,
    /// Where one hears it.
    output: BufReader<ChildStdout>,
    /// The number of the last question.
    last: usize,
}

impl AyazEditor {
    /// Starts the program, and says hello.
    fn start() -> std::io::Result<Self> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ayaz"));
        let mut child = command.arg("lsp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let nothing = || Error::other("it does not speak");
        let input = child.stdin.take().ok_or_else(nothing)?;
        let output = BufReader::new(child.stdout.take().ok_or_else(nothing)?);
        let mut own = Self { child, input, output, last: 0 };
        let hello = own.ask("initialize", AyazJson::object([]))?;
        assert_eq!(hello.get("serverInfo").get("name").text(), "ayaz in Rust");
        Ok(own)
    }

    /// Says something.
    fn say(&mut self, message: &AyazJson) -> std::io::Result<()> {
        let body = message.to_string();
        write!(self.input, "Content-Length: {}\r\n\r\n{body}", body.len())?;
        self.input.flush()
    }

    /// Tells of something to which no answer comes.
    fn tell(&mut self, method: &str, given: AyazJson) -> std::io::Result<()> {
        self.say(&AyazJson::object([("method", method.into()), ("params", given)]))
    }

    /// Opens the page, or types on it.
    fn write(&mut self, text: &str) -> std::io::Result<()> {
        let page = [("uri", PAGE.into()), ("text", text.into())];
        let given = AyazJson::object([("textDocument", AyazJson::object(page))]);
        self.tell("textDocument/didOpen", given)
    }

    /// Hears the next message.
    fn hear(&mut self) -> std::io::Result<AyazJson> {
        let (mut line, mut length) = (String::new(), 0);
        while self.output.read_line(&mut line)? > 0 && !line.trim().is_empty() {
            let count =
                line.strip_prefix("Content-Length:").and_then(|own| own.trim().parse().ok());
            length = count.unwrap_or(length);
            line.clear();
        }
        let mut body = vec![0; length];
        self.output.read_exact(&mut body)?;
        let text = String::from_utf8_lossy(&body);
        AyazJsonReader::read(&text).ok_or_else(|| Error::other("that is no JSON"))
    }

    /// Asks, and hears until the answer comes. What is wrong with a "no" stands behind `message`.
    fn ask(&mut self, method: &str, given: AyazJson) -> std::io::Result<AyazJson> {
        self.last += 1;
        let id = self.last;
        let question = [("id", id.into()), ("method", method.into()), ("params", given)];
        self.say(&AyazJson::object(question))?;
        loop {
            let message = self.hear()?;
            if message.get("id").count() == id {
                let error = message.get("error");
                let is_no = *error != AyazJson::Null;
                return Ok(if is_no { error.clone() } else { message.get("result").clone() });
            }
        }
    }

    /// Asks something about a place on the page.
    fn point(&mut self, method: &str, line: usize, column: usize) -> std::io::Result<AyazJson> {
        let place = [("line", line.into()), ("character", column.into())];
        let given = AyazJson::object([
            ("textDocument", AyazJson::object([("uri", PAGE.into())])),
            ("position", AyazJson::object(place)),
            ("newName", "if".into()),
        ]);
        self.ask(method, given)
    }

    /// Hears until the mistakes of the page are told.
    fn mistakes(&mut self) -> std::io::Result<Vec<String>> {
        loop {
            let message = self.hear()?;
            if message.get("method").text() == "textDocument/publishDiagnostics" {
                assert_eq!(message.get("params").get("uri").text(), PAGE);
                let all = message.get("params").get("diagnostics").all().iter();
                return Ok(all.map(|own| own.get("message").text().to_string()).collect());
            }
        }
    }
}

/// A page with a knock at a door.
fn page(work: &str) -> String {
    format!(
        "package @first.@home\ntype Door\n   event knocked\n   fun open()\nend type\ndef Door \
         gate\nscript LetIn\n   trigger\n      gate.knocked\n   end trigger\n   work\n      {work}\
         \n   end work\nend script\n"
    )
}

#[test]
fn an_editor_gets_its_answers() -> std::io::Result<()> {
    let mut editor = AyazEditor::start()?;
    editor.write(&page("gate.opne()"))?;
    assert_eq!(editor.mistakes()?, ["'Door' has no 'opne'. Did you mean 'open'?"]);
    editor.write(&page("gate.open()"))?;
    assert!(editor.mistakes()?.is_empty());
    let told = editor.point("textDocument/hover", 11, 12)?;
    let told = told.get("contents").get("value").text();
    assert!(
        told.starts_with("`@first.@home.Door.open`\n\n```ayaz\ntype Door\n   fun open()"),
        "{told}"
    );
    let place = editor.point("textDocument/definition", 11, 7)?;
    let start = place.all().first().map(|own| own.get("range").get("start").clone());
    let start = start.unwrap_or_default();
    assert_eq!((start.get("line").count(), start.get("character").count()), (5, 9));
    let refused = editor.point("textDocument/rename", 11, 7)?;
    assert_eq!(refused.get("message").text(), "'if' is a keyword.");
    let proposed = editor.point("textDocument/completion", 11, 11)?;
    let labels: Vec<_> = proposed.get("items").all().iter().collect();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels.first().map(|own| own.get("label").text()), Some("open"));
    let colours = editor.point("textDocument/semanticTokens/full", 0, 0)?;
    assert_eq!(colours.get("data").all().len() % 5, 0);
    assert!(colours.get("data").all().len() > 30);
    // Nobody knows such a page, and nobody falls over.
    editor.tell("textDocument/didOpen", AyazJson::Null)?;
    assert_eq!(editor.ask("textDocument/hover", AyazJson::Null)?, AyazJson::Null);
    editor.tell("exit", AyazJson::Null)?;
    assert!(editor.child.wait()?.success());
    Ok(())
}

#[test]
fn files_have_two_names() {
    let both = [
        ("file:///d%3A/GitHub/a%20b/src/main.ayaz", "d:/GitHub/a b/src/main.ayaz"),
        ("file:///home/alper/a%C4%9Fa%C3%A7/src/a/b/A.ayaz", "/home/alper/ağaç/src/a/b/A.ayaz"),
        ("file://computer/share/src/main.ayaz", "//computer/share/src/main.ayaz"),
    ];
    for (uri, path) in both {
        assert_eq!(AyazUri::path_of(uri), path);
        assert_eq!(AyazUri::of_path(path), uri);
    }
    assert_eq!(AyazUri::path_of("file:///d:/a%zz/%"), "d:/a%zz/%");
    let cut = AyazUri::cut("d:/src/castle/src/a/b/A.ayaz");
    assert_eq!(cut, Some(("d:/src/castle/src", "a/b/A.ayaz")));
    assert_eq!(AyazUri::cut("d:/castle/A.ayaz"), None);
    // For Windows big and small letters are the same.
    assert_eq!(AyazUri::key_of("D:/A") == AyazUri::key_of("d:/a"), cfg!(windows));
}

#[test]
fn json_comes_back_as_it_was() {
    let text = r#"{"a":[1,-2.5,true,null,"ğ\n\"\\"],"b":{},"c":[]}"#;
    let read = AyazJsonReader::read(text).unwrap_or_default();
    assert_eq!(read.to_string(), text);
    let emoji = AyazJsonReader::read(r#""\ud83d\ude00\u011f\/""#).unwrap_or_default();
    assert_eq!(emoji.text(), "😀ğ/");
    let deep = "[".repeat(1_000_000);
    for wrong in ["", "{", "[1,]", "{\"a\"}", "nul", "\"a", "1 2", "\"\\ud83d\\u0020\"", &deep] {
        assert_eq!(AyazJsonReader::read(wrong), None);
    }
}
