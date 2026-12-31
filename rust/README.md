# The engine in Rust

Decided on 30 December 2026: the engine is written anew, in Rust. This page holds its rules, and they came before the first line.

There was [a first one](first-engine.md), in C#. It was the teacher of this one, and it is gone; what it has said stays in the tests.

## Where it stands

Everything is written. Claude wrote all of it, and the tests hold it. Alper has read it, but nobody has gone through it step by step yet to see whether the logic holds. Whoever knows Rust: this is where your eyes are worth the most.

```
cd rust
cargo test
cargo clippy
```

To try it out, from the folder of the repository:

```
cargo install --path rust/ayaz-command
ayaz check samples/evening
ayaz run samples/evening
```

The first line builds the command and puts it where the computer looks for commands. After a `git pull` it is typed once more. The extension for VS Code asks `ayaz lsp` as soon as this command is there; see [its page](https://github.com/ayaz-lang/ayaz-lang-vscode). On Windows VS Code has to be closed while the command is built anew, because a program that runs cannot be written over.

One letter in a project of 1000 pages and 105000 lines takes 0.23 seconds until the answer is there. A page that has not changed is not read again.

`cargo test` plays every example on the pages in `docs`, holds the engine against what the first one has said, and looks after the rules; `cargo clippy` looks after rules 8 and 11.

To read `ayaz-lexer`, begin with `ayaz_token.rs`, then `ayaz_lexer.rs`, then `ayaz_line_reader.rs`. The others are small helpers, and `ayaz_normal_form.rs` may come last. In `ayaz-parser`, begin with `ayaz_block.rs`, then `ayaz_address.rs` and `ayaz_use.rs`, `ayaz_type.rs`, `ayaz_function.rs`, `ayaz_constant.rs`, `ayaz_condition.rs`, `ayaz_measure.rs`, `ayaz_calculation.rs`, `ayaz_query.rs`, `ayaz_script.rs` and `ayaz_statement.rs`, and last `ayaz_parser.rs`; the house stands in `ayaz_project.rs`. In `ayaz-analyzer`, begin with `ayaz_symbol.rs`, then `ayaz_model.rs` and `ayaz_scope.rs`, and then the steps, `ayaz_name_step.rs`, `ayaz_type_step.rs`, `ayaz_offer_step.rs`, `ayaz_when_step.rs`, `ayaz_measure_step.rs`, `ayaz_script_step.rs` and `ayaz_use_step.rs`. Whom a name in a sentence means is found out in `ayaz_binder.rs`, and what comes out of it stands in `ayaz_bound_script.rs`: that is what the runtime runs. In `ayaz-runtime`, begin with `ayaz_thing.rs`, `ayaz_argument.rs`, `ayaz_order.rs` and `ayaz_run.rs`, which say what there is. Then comes `ayaz_scheduler.rs`: whose turn is it? Then `ayaz_walk.rs`: how does a script go from line to line? And then `ayaz_ending.rs`. How the host speaks to it stands in `ayaz_home.rs`, and an example in `ayaz_runtime.rs`. In `ayaz-language-service`, begin with `ayaz_meaning.rs` and `ayaz_spoken.rs`, then `ayaz_declaring.rs` and `ayaz_wandering.rs`, then `ayaz_telling.rs`. What may be written begins in `ayaz_writing.rs`, which looks around, and goes on in `ayaz_proposing.rs`. Its steps are: what every word means; what may be written at a place, and a new name for something; the talk with the editor, `ayaz lsp`; the drawing.

## The root rule

**What is ours begins with `Ayaz`.** Without an exception, and it needs no reason: wherever one looks into the code, one knows what is ours.

| What | Example |
|---|---|
| things of the language | `AyazSolution`, `AyazModule`, `AyazType`, `AyazFunction`, `AyazScript` |
| tools of the engine | `AyazToken`, `AyazLexer`, `AyazParser` |
| lists to choose from | `AyazResult`, `AyazTokenKind` |
| files | `ayaz_function.rs` |
| packages | `ayaz-lexer` |

A variable, and a function inside of something, does not have it: its owner has it already.

**A name speaks of one.** It is `AyazToken`, and many of them are a `Vec<AyazToken>`, not `AyazTokens`. So nobody has to ask whether something is a collection: its type says so. No machine can look after that, only whoever reads.

## The parts

They have the names that the literature gives them.

| Package | What it does |
|---|---|
| `ayaz-lexer` | cuts the text into words |
| `ayaz-parser` | makes sentences out of the words: "here a `trigger` was expected" |
| `ayaz-analyzer` | asks whether a sentence makes sense: "a door cannot fly" |
| `ayaz-runtime` | runs the scripts |
| `ayaz-language-service` | tells an editor about them, and gives a script as boxes to whoever draws it |
| `ayaz-host` | whatever a program around the scripts needs: the files, the keyboard, the clock and the drawing |
| `ayaz-command` | the command `ayaz`: `check`, `run`, `serve` and `lsp` |
| `ayaz-docs` | plays every example on the pages in `docs`, and compares it with what stands below it |
| `ayaz-rules` | looks after the rules below |

In the runtime, `ayaz_scheduler.rs` says which script goes on, `AyazClock` holds the time, and `AyazMemory` what is known. In the literature the last one is the working memory; in our stories it is the notebook. There is one `AyazRuntime` for each player.

## The other rules

A rule that no machine looks after is forgotten. So each one says who does. The numbers in the second are a guess; if one is too tight, it is changed here, for all, and nowhere in secret.

| | Rule | Who looks after it |
|---|---|---|
| 2 | A file has at most 300 lines, a function 40, a line 100 letters | a test |
| 3 | **A thing and its word are two things.** `AyazFunction` is the thing, `fun` is how the standard writes it, and a community may write it in another way. The words stand in one file, and nowhere else | a test |
| 4 | The house is real: an `AyazSolution` has `AyazModule`s, in them stand packages, and in these the pages | whoever reads it |
| 5 | One direction: lexer, parser, analyzer, runtime. Nobody knows the one that comes after him | the compiler |
| 6 | The engine does not look outside: no clock, no file, no internet. It is told what time it is. Only `ayaz-host` and `ayaz-command` do, because somebody has to | a test |
| 7 | The engine takes no package of somebody else | a test |
| 8 | It never falls over. A wrong script gets an error that teaches. No `unwrap`, no `panic`, no `unsafe` | the compiler, and `cargo clippy` |
| 9 | What it has once said it goes on saying, letter for letter. Where it shall not, that is a decision, and the album is changed with it | a test |
| 10 | What is new in the language stands in `docs` with its examples before it is built | we |
| 11 | **Everything says what it is for,** in simple English: every file, class, field and function, also those that nobody sees from outside. Not what the code does, that stands there, but why, and with an example where one helps | `cargo clippy` |

**A part is finished** when the tests pass and a person has gone through it and says that he understands it. The second one matters more: a long function can be cut in two without any sense, and only somebody who reads sees that.
