# Glossary

One name for each idea. Every page of the language and every error uses these words, and only in this meaning.

A word in `code` is a keyword. All other words here are ordinary English and never appear in a file as part of the language.

## What a project is made of

| Word | Meaning |
|---|---|
| **project** | Everything in one folder `src`. It is read as a whole. |
| **file** | One `.ayaz` file. |
| **package** | One folder of files. Its address is in the first line of each file, behind `package`. |
| **module** | A folder directly inside a solution. |
| **solution** | A folder directly inside `src`. |
| **declaration** | A line that gives a name to something: `type`, `trait`, `def`, `const`, `measure`, `script`. |

## What there is

| Word | Meaning |
|---|---|
| **type** | A kind of thing. It lists the functions and events of its things. |
| **trait** | Functions and events that several types can share. |
| **thing** | One member of a type, declared with `def`: `def Door door`. The host may also bring things that have no `def`. |
| **const** | A value that never changes. |
| **measure** | A value that is always up to date, because it is worked out from other values. |

## What one can say to a thing, and hear from it

| Word | Meaning |
|---|---|
| **function** | Declared with `fun` inside a type or a trait. It is a command or a question. |
| **command** | A function that gives back nothing. The host does something: `door.open()`. |
| **question** | A function that gives back something. The host has told the answer before: `door.is_open()`. |
| **event** | Something that has happened to a thing: `door.knocked`. It has no parentheses and gives back nothing. |
| **answer** | What a question gives back. |

What makes a function a question is its declaration, `fun Bool is_open()`, never its name.

## Scripts

| Word | Meaning |
|---|---|
| **script** | A list of steps, with what starts it. |
| **trigger** | What starts a script. |
| **task** | A script that another script has started with `task`. Both run at the same time. |
| **run** | One life of a script, from its start to its end. A script *starts*, *runs* and *ends*. |
| **result** | How a run ended: `flawless`, `flawed` or `failed`. |
| **promise** | A command that must have been done when the script ends. |

## Around the language

| Word | Meaning |
|---|---|
| **host** | The program that uses Ayaz. It carries out the commands, tells the answers and tells of the events. |
| **engine** | The part that reads the files and runs the scripts. |
| **standard** | Ayaz as it stands in the law, in the rules and in the keyword schema. |
| **dialect** | A language that comes from the standard and says what is different. See [Make your own](make-your-own.md). |
| **error** | Something wrong in a file. It is found before anything starts, and then nothing starts. |
| **failure** | Something that goes wrong while a script runs. The result is `failed`. |

## Rules and style

| Word | Meaning |
|---|---|
| **rule** | The language enforces it. Whoever breaks it gets an error. |
| **style** | Advice. The language never checks it. See [style](style.md). |

In a rule, **must** and **must not** say what is enforced, and **may** says what is allowed.
