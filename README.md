<img src="art/mascot/pamuk-night.svg" width="180" alt="Pamuk, the mascot of Ayaz: a small white dog in a frosty night"> <img src="art/logo/ayaz.svg" width="112" alt="The logo of Ayaz: the letter A, from ice on the left to green on the right">

# Ayaz

*Imagined by Alper Atay, coded with [Claude](https://claude.ai). Claude is an artificial intelligence and can make mistakes. So can we.*

> **Alpha.** Try it, play with it, tell us what breaks. Do not use it in a real project yet: keywords, rules and the side of the host can still change without notice, and a script that works today may not work tomorrow.

> **Have you never written a script before?** Then we need you most, because we cannot see any more what is hard at the beginning. Tell us about the moment in which you were stuck: **what did you write, what did you expect, and what did Ayaz say?** There are no silly questions here. If an error sent you the wrong way, the error is wrong, and not you. Open an issue, in any language.

> **Do you know how languages are made?** Then we ask you for one thing above all: read the [rules](docs/rules/README.md) and the [law](docs/law.md), and tell us where the logic breaks. Two rules that contradict each other, a case that nobody thought of, a word that promises more than it does. Now is the time, while everything can still be changed. Open an issue with the number of the rule, such as `task.3`, or of the law, such as `L40`, and the shortest script that shows it. "This is wrong, and here is why" is the best present you can give us.

The little dog is **Pamuk**, which is Turkish for cotton. He says hello.

A small, rigid script language that waits. A script says what it waits for, what it does then, and what it promises at the end.

```
script OpenTheGate
   intent
      "The gate opens once"
      "The storm is over when the script ends, however it ends"
   end intent
   trigger
      sand_gate.entered and not sand_gate.is_open()
   end trigger
   work
      task Camera main_camera
      storm.start()
      wait gate_delay
      sand_gate.open()
      await main_camera
   end work
   finally
      storm.stop()
   end finally
   ensure
      promise sand_gate.open()
      promise storm.stop()
   end ensure
end script
```

No variable, no counter, no `null`. Every name is declared once, and one error anywhere means that nothing starts.

## Why Ayaz

I have seen that agents and coding tools already write far more code than people can, and that the distance will keep growing. So I asked myself what share of this could remain for humanity.

Ayaz began as a script for the quests of a game. At heart it was always a way to put forward our own ideas: to reach the functions of programs that already exist, and to weave them into a plot that means something. We write what we imagine as a script, the way we want it. The enormous amount of code that this needs in the background comes from agents and coding tools.

The purpose of Ayaz is simple. It is not a programming language. It uses what it is offered, and only that, to say what happens, when, and what comes after it. Whether that is a door or a spaceship makes no difference to it. Even a chip that somebody has built himself can be on the other side: he writes the part that speaks with it, in his own language, and Ayaz tells the story. Ayaz is small, and it wants to be useful.

If we think of code and computation as space, Ayaz tries to add the magic of time.

*Alper Atay*

**New here? [Start](docs/start.md)** with a door and a knock.

## It belongs to all of us

Ayaz is not a heap of words. It is a way of thinking, and it says: a script language can also be like this. Here is an example.

The words are English because that is the language of technology today. They could be other ones. **Every people has its own language and its own dialects, and its own community decides which words are right.** The Turkish community sits down and chooses the Turkish words, the Japanese community the Japanese ones. Nobody decides that for them, not even we.

That is also why there are small pictures beside the code in the editor: a lightning for what happens, a scroll for a script, stones for what everything stands on. Everybody understands a picture, whatever he speaks.

Everybody can lend a hand: a word, a page, a story, a mistake that you have found. [How to](CONTRIBUTING.md) stands on a page of its own.

## Try it

```
cargo run --manifest-path samples/evening/Cargo.toml
```

Write `sky.is_night()`, then `gate.knocked`, and the horse comes home. An empty line ends it; end it half way and see that the gate is still closed.

[samples](samples/README.md) holds two projects. `evening` shows everything the language can do, with the small program in Rust that does the work, and in `blind` a player with closed eyes learns a level that he never sees. [İsmail el-Cezerî](https://github.com/ayaz-lang/ayaz-lang-project-cezeri) is a project of its own: a live show in the browser, where scripts say what happens and a page in JavaScript does it. Without a program of your own, `ayaz run folder` plays any project. The command comes from `cargo install --path rust/ayaz-command`.

In VS Code, with [the extension](https://github.com/ayaz-lang/ayaz-lang-vscode), F5 does the same, and draws the script beside the code while it runs.

`check` instead of `run` only looks for errors and says what each script is meant to do. The checks of the language itself: `cargo test` in the folder `rust`.

## What is where

| Folder | |
|---|---|
| [docs](docs/start.md) | the language: how it works, and why |
| [keywords](keywords/README.md) | every word, with its one job |
| [errors](errors/en.txt) | every error with its number, such as `AYAZ2036` |
| [samples](samples/README.md) | whole projects to look at |
| [rust](rust/README.md) | the engine, and the command `ayaz` |
| [art](art/README.md) | the logo, Pamuk, and the pictures of the words |

The others live beside this one, under [ayaz-lang](https://github.com/ayaz-lang):

| Repository | |
|---|---|
| [ayaz-lang-vscode](https://github.com/ayaz-lang/ayaz-lang-vscode) | the extension for VS Code |
| [ayaz-lang-project-cezeri](https://github.com/ayaz-lang/ayaz-lang-project-cezeri) | İsmail el-Cezerî, a live show |

## Pages

- [Start](docs/start.md): ten minutes, from an empty folder to a door that opens in the browser.
- [The notebook](docs/notebook.md): how a script knows things. Read it second, it takes two minutes.
- [The ship](docs/ship.md): who gives orders to whom, and the three ways to give one: a command, `await` and `task`.
- [Rules](docs/rules/README.md): exactly what each keyword does, with examples that are checked.
- [Glossary](docs/glossary.md): one name for each idea.
- [Law](docs/law.md): what is decided.
- [Language](docs/language.md): how it works, from the first line to the last, in short sentences.
- [The host](docs/host.md): how a program or a page works with the scripts.
- [Keyword Schema](keywords/README.md): every word with its one job, so that every community can make the words of its own language.
- [Make your own](docs/make-your-own.md): your own interpreter, your own dialect, and how to find out whether it speaks Ayaz.
- [Style](docs/style.md): advice that nobody has to follow.
- [Why there is no `run`](docs/why-no-run.md): what happens to scripts that nobody owns.
- [Why there is no `break`](docs/why-no-break.md), yet: and what would change our mind.
- [Why a module has one word](docs/why-short-folders.md): for whoever comes from .NET or Java.
- [Next](docs/next.md): open and talked about.

## Licence

[MIT](LICENSE): take it, use it, change it; only leave the name in it.
