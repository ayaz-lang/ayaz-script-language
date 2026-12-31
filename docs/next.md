# Next

What is open, and what will never come. What works today stands on the [language](language.md) page.

**Strict in how it is written, free in what is done with it.** The ground stays small. What is forbidden today can be allowed tomorrow, and no page breaks; what is allowed today can never be taken back without breaking somebody's page. But what is forbidden has to prevent an accident; see L41 in the [law](law.md).

## A secret

`secret` is in the language since 0.32.0, and it is a thought that we try out. It says: "This is mine, leave it alone." We have made it as simple as we could, and maybe too simple.

What speaks for it: a value that is only a step on the way, such as `hay_wanted` in the [evening](../samples/evening/README.md), is nobody else's business. If another page hangs on it, it breaks on the day on which somebody works it out in another way.

What is open:

- **Is it needed at all?** Whoever takes something with `use` says so in his first lines. Maybe that is enough, and then the word goes away.
- **How far does it reach?** Today it is one page. Everything else in a package is seen by all pages of the folder, so this is the only exception. Whoever divides a page into two has to take the word away.
- **Is there somebody who may look in?** Today nobody may, whatever his rank. In other languages there are steps: only I, my family, everybody. Each step is one more place where it gets out.
- **Should the thing say who may use it,** instead of saying that nobody may?

It began strict, so to open it later breaks nobody. To take it away breaks nobody either: only the word in front goes.

## Many things

[each](rules/each.md), [measure many](rules/select.md#select11) and the [trigger that hands one of them over](rules/trigger.md#trigger10) are in the language since 0.40.0. The `pass` in the `trigger` came the same night, in 0.41.0. Before, a type stood there, `Wolf wolf.died`; it looked like a new wolf, and it searched the whole project. What we do not know yet:

- **Two of them at once.** In a `trigger` one is handed over. With two, ten guards and five horses would be fifty pairs, and the script would run for each. It makes sense when something joins them, `horse.is_near(guard)`. To allow it later breaks nobody.
- **Those who are there from the beginning.** When the game begins, everybody whom the measure chooses wakes the script up, as a question does that is true from the beginning. Whoever wants only those who come later needs an event.
- **Are all of them so?** "When all the guards are awake" is a `measure Bool` that asks whether one of them sleeps, and a `not` in the `trigger`. It works, and one has to think the other way round.
- **One fails, and all the others go without.** In an `each` it is as everywhere: what fails, fails the script. Whoever wants to go on gives one of them a script of his own. Maybe that is too much to write for something that is often wanted.
- **To count what was chosen.** A `measure many` goes only into an `each`. That another measure counts the same ones, `from hungry_ones`, would be natural, and is not there.
- **All at once, and then go on.** "Everybody goes home, and when the last one is there, the gate is closed." There is no `task` in an `each`, because all of them would have the same name.

## A player with closed eyes

It stands in [samples/blind](../samples/blind/README.md): scripts play a level that they never see, stumble, and learn from it. What could come next:

- **He could take along what he knows.** Every game is a new level, and he measures his own body anew each time. Who begins with that knowledge should need fewer tries. Only that would show that he has learned, and not merely remembered.
- **A rival with a neural network**, on the same level. Which of the two stumbles less often? The rival could not say why he jumps.
- **A bridge to a real game.** Two numbers of it would be enough, where he is and how high. No game that belongs to somebody else is put into this repository.
- **He could watch the walkers.** Now he learns only where to jump, not whom he jumps over.

What it has shown about the language: whoever is handed over by `pass` can be asked in an `if`, but `wait jump.hold()` is refused, because `wait` wants a name. So `JumpAsPlanned` asks three times how strong the jump is.

## A ready host

An idea of 30 December 2026, and not built yet. A child has downloaded Ayaz and writes `ball.grow(bigger)`, but nobody is there who draws a ball. The host would do it, and the child cannot write one.

So a few hosts shall come ready made, each with a page of Ayaz that says what it can do:

```
use @ayaz.canvas.@drawing.Circle

def Circle ball

script Play
   trigger
      ball.clicked
   end trigger
   work
      ball.grow(bigger)
   end work
end script
```

The child writes only the story. The language needs nothing new for it; `ayaz check` reads such a project today. `ayaz.canvas` and its names are only an example.

- **The first one draws in the browser.** Everybody has one, and it can draw already.
- **The second one is a window of its own,** with [raylib](https://www.raylib.com), a small library in C that brings the window, the pictures, the keys and the sound. The script stays the same, because the commands are the same.
- **`ayaz-raylib` stands between the two.** raylib is taken as it is, as a finished `.dll`, and nothing is written into it. Our layer is in Rust: it hears `ball.grow` from the runtime and tells raylib what to draw, and it hears a click from raylib and tells the runtime. The pages of a script never name raylib, so another library can take its place.
- **Others write their own:** for music, for a robot, for a house.
- **It stands beside the engine and not in it,** so the engine still takes no package of somebody else.
- **The first one is very small:** a circle, a text, a click, a sound. A command that is there can hardly be changed later, because the scripts of all children hang on it.

**Ayaz says what is wanted, and the others fit in.** A page such as `Drawing.ayaz` belongs to us, and it says what a circle can do. raylib, the browser and whoever comes later each do their share of it. So no library decides what the language looks like. The best day will be the one on which the people of such a library write the layer for Ayaz themselves. That is the hardest thing to get, and nobody can order it: it comes when many use Ayaz. The goal is big, and the boat stays small.

It comes after the engine in Rust has caught up.

## A pool of solutions

An idea of 30 December 2026, and not built yet. What somebody has written once, nobody should have to write again. He gives it to the pool, and others build on top of it, as with NuGet, npm or crates.io:

```
ayaz.raylib            draws circles
   mehmet.platform     makes a hero who runs and jumps out of them
      my.game          the game of a child
```

**What works today:** a solution is a folder in `src`. Whoever copies the one of somebody else beside his own can use it at once, `use @ayaz.raylib.@drawing.Circle`. A pool only does the copying, so no script changes on the day on which it comes.

What we think so far, and none of it is decided:

- **It needs no server of our own.** The pool can be a list in a repository under `ayaz-lang`: a name, where it lies, and which versions there are. Whoever wants to be in it asks for it there, as with the [keywords](../keywords/README.md).
- **A name begins with its owner,** `ayaz.raylib` or `mehmet.raylib`. So two people may both write something for raylib.
- **A version that is out never changes and never goes away.** Others stand on it.
- **What is taken from the pool is not changed by hand.** Otherwise the next version would wipe it out.
- **The pages are harmless, the program beside them is not.** A script can do only what the host allows. A `.dll` can do everything on the computer. The pool has to say of every solution whether it brings one.

- **A solution says about itself what the pool has to know,** in a file of its own, such as `hunting.ayazsol`: its version, and which other solutions it needs. Its name does not stand there, because the folder says it already. Whoever does not give his solution away needs no such file.

What is open: what happens when two solutions need two versions of the same third one.

## The whole address is the name

Decided and built on 30 December 2026, in the engine in Rust. A name has to be the only one in its own package, and nowhere else. What tells two things apart is the whole address:

```
@hunting.@weapon.bow
@my.game.@home.bow
```

These are two bows, and they never meet. A type may do this already. In the first engine a `def` could not: there was only one of each name in the whole project, because the host called it by its short name. With a pool that could not stay, since nobody knows what others have called their things.

An address begins at the very beginning, so nothing like the `global::` of C# is needed.

**The host says where it is at home,** and then it speaks as shortly as before:

```rust
let mut home = runtime.at("@my.game.@home");
home.fire("bow.drawn")?;
```

What it does not find there it does not look for elsewhere. If it might say `bow` without a home, as long as there is only one, then a solution out of the pool could break a program that worked yesterday, because it brings a second one. To guess is the business of an editor: it proposes, and a person chooses.

What is open:

- **Two of the same name on one page.** `use` brings both, and one name is one thing. One of them would need another name there.

## Open

- **Ayaz in every mother tongue** (L1). There are only 52 keywords, and each has one job, so a list of words makes a translation. That list is the [Ayaz Standard Keyword Schema](../keywords/README.md), since 30 December 2026: every word with its one job. Each community writes its own words beside it and decides on them, not we. What is missing: the engine and the editor do not read such a list yet. Names may stand in every alphabet since 0.26.0; the keywords are read in English today. Thought of: the file keeps the common form, and the editor shows it in the language of whoever reads. So a Turkish and a Japanese child can work on the same script, and each reads his own words. The errors and the pages come from files, one for each language, as in the show of İsmail el-Cezerî.
- `break` and `continue`: not in the language at the opening, because a round that is left in the middle leaves things half done. The door is not shut; see [Why there is no `break`](why-no-break.md).
- `inject`: what a script is given from outside, and by whom.
- `within` behind a script that is awaited, `await Camera main_camera within camera_time`, and behind `wait until`.
- `on failed` under an awaited function. Today only what the function tells of itself stands there.
- `repeat 5.second`: as many as there are in this time, with no promise.
- To round a number for its own sake. To share something without a loss there is `mod` since 0.28.0. `Number(10, 3)`, as in SQL, was thought of and put aside: everybody would have to learn two more numbers before his first `Number`, and it would round in silence.
- A gate was opened, and then somebody shut it: is the promise kept? Today it is, because it was done.
- What wakes a script again while it runs is lost, and nobody hears of it.
- A script that begins to wait for the end of another one, in the same moment in which that one ended, may still hear of it. By the rule it should not.
- `distinct` in a query, and `sum`, `max` or `order` over things by one of their numbers, such as the strongest wolf.
- A query counts all over again when one of its things changes. For `count` and `sum` one step up or down would do.
- `ayaz check` could say what a line costs: this measure goes through a thousand wolves, every time one of them changes.
- A test that knows time: a script that says what happens and when, and what has to be so by then. The world has a clock of its own, so ten minutes can be lived through in a moment.
- Saving a world and loading it again, so that a waiting script outlives a restart.
- An `interface` for the host out of every `type`, so that the compiler notices when he forgets something. Today the host is tied on with text, `on("Door.open", ...)`, and hears of it when the scripts start.
- The engine in the browser, as WebAssembly. Since 0.15.0 a page can be the host, but the engine runs beside it. Then a link would be enough, with nothing to install.

## Never

- `run`, or a `task` inside `repeat`: scripts that nobody owns. Whoever needs that writes it in the language of the host; see [Why there is no `run`](why-no-run.md).
- `goto` and labels. A script is read from top to bottom, and nobody has to look for the place where it goes on. What they are good for elsewhere, above all to clear away in one place when something went wrong, `finally` does here, and it cannot be forgotten.
- `insert`, `update`, `delete`: a query only looks. What changes something is a function.
- An empty value (`null`).
- `while`, `do` for a loop, and `switch`. There is `repeat`, asked above, below or not at all, and for more than one outcome there is `on`.
- `use @world.*`: nobody would see any more who plays on this page, and a new type in `@world` could break a page that nobody touched. `use @world.Animal, Guard` neither. One `use`, one name, one line; the editor writes it by itself.
