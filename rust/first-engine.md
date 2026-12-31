# The first engine

Ayaz began with an engine in C#. The one in Rust was written anew beside it, and the first one was its teacher: both got the same script, and a part was not finished until both said the same. That was on 30 December 2026. In the night to the 31st nothing was left to learn, and its folder was taken out.

- **What it has said stays with us.** The `.txt` files under `tests` of each package hold its answers: some of its random pages, and in `lessons.txt` whatever its own checks have read and played. `cargo test` still holds the engine against them.
- What was compared, all in all: 517775 pages for the lexer; for the parser 400004 pages for the blocks, 300284 for the top, 374913 for what is declared, 515000 conditions, 400000 measures and 253000 scripts; 288000 projects for the analyzer; more than 300000 stories, 33463 of them held and played step by step; a million lines of arithmetic; 113784 scripts as boxes; and 199221 questions about what may be written.

## Where the two differ

Each of these is a decision, and the engine in Rust still does it so.

- **An emoji is one sign.** C# sees two halves, and complains about half of one.
- **The same letter written in two ways is the same letter.** `é` can be one sign, or an `e` with a mark behind it, as some systems write it. The engine in C# was to make one of both and does not: .NET leaves it out when it is told to work without the languages of the system, and ours is told so. Rust does it by itself. For the comparison this setting of the teacher was turned off.
- **The form first, and then the sense.** C# asks both at once, line by line. Rust has two parts for it, so on a page with two mistakes it may tell of the other one first. That a name is unknown, the analyzer will say.
- **A Turkish `ışık` begins big as `Işık`.** C# does not know the big letter of `ı` and shows the same small one again.
- **A proposal keeps every word.** For `measure Number least min(two, four)` C# proposes `from four)`, and Rust `from (two, four)`.
- **Below a calculation stands nothing.** If a line stands there, one step to the right, C# explains the order of a query, though there is none. Rust says that the line belongs to nothing.
- **Parentheses in a calculation go 100 deep.** C# has no limit, and with some thousands of them the whole program falls. Rust says that they are too many.
- **All mistakes of a script at once.** C# tells of the first one in each script. Rust reads every part and every line for itself, from the top to the bottom, and leaves out only what follows from a mistake above.
- **An `else` behind `end if` has no `if`.** C# lets it through, because it has thrown away the `end if` by then. For the same reason it sometimes takes the `else` of the outer `if` for one of the inner.
- **Who compares, turns the sign round.** For an empty `if a > b then` with an `else` below it, C# proposes `if not a > b`, and then calls that wrong itself. Rust says: ask the other way round.
- **One condition stands in a `trigger`.** For a second line C# asks where the `work` is, and Rust says how to join the two.
- **The whole address is the name.** Two packages may both have a `def` with the name `bow`. In C# there is only one `bow` in the whole project; see [next](../docs/next.md#the-whole-address-is-the-name).
- **A trait that comes twice is told of everywhere.** When a type and the one above it have the same trait, C# forgets what the type extends, and does not see the same mistake in the next one below.
- **A mistake points at the name, and says what the name is.** For `if two then` C# points at `then` and wants a sign there. Rust points at `two`, and says that it is a number and has to be compared.
- **A circle of measures, or of scripts, is told of once.** C# tells of it again for everybody who reaches it.
- **The host says where it stands.** In C# it says `world.Fire("gate.knocked")`, and there is only one gate. In Rust it says `runtime.at("@evening.@home").fire("gate.knocked")`, and that is the gate at home there. For somebody else's it says the whole address. It is never searched elsewhere.
- **Whatever the host says, all that is over is heard.** When an order is over and the host then writes a number that stands in the notebook already, C# does not look, and the script goes on only at the next word. Rust looks each time.
- **What waits at the door was understood when it was said.** While somebody holds the scripts, the news of the host wait at the door. C# looks up the names only when they come in, and falls when somebody of that name has left meanwhile. Rust knows from the beginning who was meant.
- **Whoever is handed on is somebody.** After `await Find search` one may write `wait until search.found.is_open()`. C# takes `search.found` for a number there and complains, and the drawing falls over a line that listens to him. Rust does with him whatever it does with a thing that stands behind `def`, as [output.5](../docs/rules/output.md#output5) says.
- **A mistake of the host is an answer and not a fall.** C# throws an `ArgumentException`. In Rust `fire`, `set`, `start` and the others give an `AyazRefusal` back, and the compiler reminds whoever does not look at it.
- **`ayaz check` shows all that is wrong,** and not only the first mistake.
- **A page in the browser says where it stands, too:** `new Ayaz('@first.@home')`, and `world.at('@castle.@forest')` for somebody else's. When it does not, the mistake tells which package it could mean. So the page of İsmail el-Cezerî is not played by the engine in C# any more.
- **`ayaz run` asks which one is meant.** A person may say `bow.drawn` as long as there is only one `bow` in the whole project. When there are two, both addresses are shown. A program always says where it stands.
- **`ayaz run` sees two lines in one.** For `horse.arrivedhorse.hunger() 0`, as it comes out when one pastes, it shows both. It also says at the beginning whose turn it is.
- **`ayaz run` comes to an end.** When the lines come out of a file, the time runs ahead. With a script that goes round for ever, C# never stops. Rust stops the time after 1000 steps and says so.
- **`ayaz run` says what one could write instead:** a number without a number behind it, or a yes with one. C# says there that the question does not exist.
- **Nobody is told to start a script that wakes up by itself.** While its `trigger` is only half written, C# forgets that there is one, and proposes the script behind `task`. Rust does not.
- **Two things in two packages may have one name,** so one may also be renamed to it. C# says that the host could not tell them apart.

