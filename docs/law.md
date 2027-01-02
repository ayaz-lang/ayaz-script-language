# Law

What is decided. A law here is decided by Alper, and it binds every keyword, every file and every line of code.

Below many laws stands a piece of Ayaz. Where it breaks the law, the error stands below it. All of it is checked, as the [rules](rules/README.md) are.

### L1 A common form, and every mother tongue

Nobody has to know English. The common form of Ayaz has English keywords, so that people from all countries can read each other. That is a meeting place, and not a duty.

Names, comments, texts and the `intent` may stand in any language and in any alphabet. Whoever wants to may translate the keywords, the errors and the pages, and teach Ayaz in the language of his own country. Which words are right in a language, its own community decides. The common form stands in the [Ayaz Standard Keyword Schema](../keywords/README.md), and from it every community makes its own list.

```ayaz
script Example
   intent
      "Kimse yağmurda beklemesin."
   end intent
   trigger
      gate.knocked
   end trigger
   work
      gate.open()   # Kapı açılır.
   end work
end script
```

```ayaz
type 門
   event 叩かれた
   fun 開ける()
end type
```

### L2 One form

Every keyword is singular and in its base form. It is `ensure`, not `ensures`.

### L3 Everything has a name

Whatever a file speaks of is declared once. A script holds no text, only in its `intent` and in comments.

```ayaz
guard.say("Welcome.")
```

```
error: No text here. Give it a name with a constant (const Text).
```

```ayaz
guard.say(greeting)
```

### L4 Every value is a const

A value has a name. No bare number stands in a script, only zero, to compare with it. In a query a number may stand bare.

```ayaz
if guest_count > 5 then
   gate.close()
end if
```

```
error: No bare number here. Give it a name with a constant (const).
```

```ayaz
if guest_count > enough then
   gate.close()
end if
```

### L5 No game inside, and no opinion

The language knows no player, no weather and no scene. Whoever uses it declares these words, and decides what they mean.

### L6 `finally` and `ensure` are a pair

`finally` is done at the end, however the script went. `ensure` looks back: was this really done? If not, the script is `flawed`.

```ayaz
script Example
   trigger
      gate.knocked
   end trigger
   work
      gate.open()
   end work
   finally
      gate.close()
   end finally
   ensure
      promise gate.close()
   end ensure
end script
```

### L7 Rigid

All of it is checked before anything runs. One error, and nothing starts.

### L8 Nothing is calculated by steps

There is no variable, no counter and no assignment. A `measure` is defined once, like a cell in a sheet or in DAX, and it is always true. When something that it reads changes, it changes too, and whoever waits for it wakes up.

```ayaz
measure Number free_seats from seats - gate.guests()
```

### L9 A set is asked, not walked

Things are picked and counted with a query. It reads like SQL. It only looks, and never changes anything.

```ayaz
measure Number weak_wolves
   select wolf
   from forest.wolf()
   where wolf.health() < 10
   do count(wolf)
end measure
```

### L10 Signs only for numbers

Comparing and calculating are written as in school: `=` `<>` `>` `<` `>=` `<=` and `+` `-` `*` `/`. The sign `=` only compares. Everything else is a word: `and`, not `&&`. One more sign is `@`, for the address of a package. Different operations need parentheses.

```ayaz
measure Number all_seats from seats * tables - broken_seats
```

```
error: '*' and '-' stand here together. Which one goes first? Say it with parentheses.
```

```ayaz
measure Number all_seats from (seats * tables) - broken_seats
```

### L11 No function inside a function

One measure, one function. What is in between gets a name of its own.

```ayaz
measure Number best from max(min(seats, tables), broken_seats)
```

```
error: No function (fun) inside a function. Give it a name with 'measure'.
```

### L12 No library

The language brings no library. What a project needs, it declares with `fun`, under the type it belongs to.

### L13 One way to say it

First the thing, then what is said to it or asked of it. A command and a question have parentheses, an event has none.

```ayaz
gate.open()
```

### L14 A value carries its unit

A time is never without its unit.

```ayaz
const Time short_rest 5
```

```
error: A time is written with its unit, such as 5.second.
```

```ayaz
const Time short_rest 5.second
```

### L15 Big and small

A type and a script start with a big letter: `Gate`, `LetThemIn`. So do the types of the language: `Number`. Everything else is small. Where an alphabet has no big letters, as in Arabic or Japanese, the place of the word says what it is.

### L16 A script does not know that it runs beside another

Whoever starts it decides, with `task` or `await`, in the line where it starts. So one reads from top to bottom when each one begins, and whose it is.

```ayaz
task Watch watch
gate.open()
await watch
```

### L17 One form of text

UTF-8, in quotes, on one line or on many.

### L18 The intent belongs to the person

The code is changed to fit the `intent`. The `intent` is never changed to fit the code.

### L19 No static

A type does nothing by itself, and neither does a package. Everything is said to one certain thing.

```ayaz
Gate.open()
```

```
error: A type does nothing by itself. Say which Gate, such as first_gate.open().
```

```ayaz
gate.open()
```

### L20 Many things are taken, not made

The host has the collection, and gives it with `fun many Wolf`. The language has no list and no array, and it keeps none. A `measure many` only says which of them are meant and in which order, and an `each` goes through them. Whoever wants them again asks again.

### L21 Nothing is empty

There is no `null`. What has to be given must be given, so there is no word `required` either.

### L22 The host remembers

What was done already, and how often, the host knows. A script asks it, and keeps no count.

```ayaz
script Example
   trigger
      gate.knocked and not gate.is_open()
   end trigger
   work
      gate.open()
   end work
end script
```

### L23 Nothing is made up

A number that the host never told is not zero, and a yes or no that it never told is not a no. It is not there. A `trigger` sleeps on until it is told; a command that needs it makes the script `failed`. See [the notebook](notebook.md).

Dividing by zero has no answer, and no other number takes its place. A condition that divides asks first whether it is zero. In a command it makes the script `failed`. A time below zero is no time, and it is not taken for zero.

```ayaz
if cakes_each > enough then
   gate.open()
end if
```

```
error: Here is divided by 'guest_count', and it can be zero. Ask that first, in this line: guest_count <> 0 and ...
```

```ayaz
if guest_count > 0 and cakes_each > enough then
   gate.open()
end if
```

### L24 Only `trigger` wakes a script

The end of another script is an event like any other.

```ayaz
script Example
   trigger
      Watch failed
   end trigger
   work
      gate.close()
   end work
end script
```

### L25 An error teaches

An error does not only say what is wrong. It says what to write instead, so whoever writes learns the language from it.

Whoever reads an error finds the answer to six questions: what, where, when, who, why, and how it is done right.

**We say "how" only where we are sure.** We do not know what somebody had in mind when he wrote the line. So we point in a direction, and he goes the way himself. Where there are several ways, we name them, or we say nothing. To guess is worse than to be silent, because a wrong way leads him further off.

```ayaz
const Number waiting 3.minute
```

```
error: 3.minute is a time: const Time waiting 3.minute
```

### L26 One way up

`extend` says what something is, and there is one at most. `trait` says what it can do, and there may be many.

```ayaz
type Animal
   fun come()
end type

trait Hunter
   fun hunt()
end trait

type Cat extend Animal
   trait Hunter
end type
```

### L27 Work goes downwards

Think of a tree. The trunk gives work to the branches, and the branches to the leaves. No leaf tells the trunk what to do.

So a script starts only what lies in its own package or below it. But everything may be **seen** from everywhere: whoever writes with `use` what he wants, gets it. A lamp is like a book on the table: it does no work, it is only there, so everybody may use it. And everybody may hear how a script has ended. [The ship](ship.md) tells it as a story.

```ayaz
package @house.@room

type Lamp
   fun shine()
end type

def Lamp lamp

package @house.@room.closet

use @house.@room.lamp

type Closet
   event opened
end type

def Closet closet

script LightUp
   trigger
      closet.opened
   end trigger
   work
      lamp.shine()
   end work
end script
```

```ayaz
package @house.@room

type Broom
   fun sweep()
end type

def Broom broom

script CleanTheRoom
   work
      broom.sweep()
   end work
end script

package @house.@room.closet

use @house.@room.CleanTheRoom

type Closet
   event opened
end type

def Closet closet

script Tidy
   trigger
      closet.opened
   end trigger
   work
      await CleanTheRoom cleaning
   end work
end script
```

```
error: 'CleanTheRoom' stands in @house.@room, and that does not lie inside @house.@room.closet. Work goes only downwards: a script starts what lies in its own package or below it. Give 'CleanTheRoom' a module of its own, and both can start it. Or let it wake up by itself, with a 'trigger'.
```

If two need the same script, it gets a module of its own. Two modules never need each other: then they would be one.

### L28 One address

The first line of a file says where it belongs: `package @castle.server.@town.gate`. That is the solution, the module and the folder. Behind `use` it stands just as whole, also when it leads to the room next door. So there is one way only to write an address, and a page that moves to another solution never finds somebody else of the same name in silence. A solution may have dots and a module has one word; see [why](why-short-folders.md).

### L29 A block is closed

A block is closed by its name. Alper understood programming only when he understood what a block is. Nobody can see a space, but everybody can see `end`. Every part of a script is a block. What has nothing below it has no `end`. The spaces stay too, and they must say the same as the `end`. What is closed is closed: behind an `end` nothing stands inside any more, however far to the right it is written.

```ayaz
if gate.is_open() then
   gate.close()
end work
```

```
error: The 'if' is still open. When it is done, write 'end if'.
```

### L30 One thing, one line

A word that takes one thing has it in its own line, such as `limit 3` or `promise gate.open()`. A block has everything below it.

### L31 A comment is free

What stands behind `#` is for people. It may stand anywhere, and the language does not interfere.

```ayaz
# Tomorrow: ring the bell too.
gate.open()   # slowly
```

### L32 `def` is a thing of a type

Behind `def` stands a type and nothing else. A trait only says what something can do, so nothing is one. A value is a `const`, and what is worked out is a `measure`.

```ayaz
type Horse
   fun drink()
end type

def Horse horse
```

### L33 An event is declared in a type

There and nowhere else, also inside a `fun`. A script declares none. What one hears of a script is how it ended.

### L34 `when` is up to the type

Behind a command it says when the command can be given. At another time the script is `failed`. Behind an event it says when the event happens, and then nobody tells of it. Whoever writes the type decides whether it stands there.

```ayaz
type Gate
   fun Bool is_open()
   fun open() when not is_open()
   event opened when is_open()
end type
```

### L35 Parentheses say what goes first

`and`, `or` and `xor` stand together only with parentheses. So nobody has to know which one goes first. There is one pair in a condition, never one inside another. `xor` stands between two: one of them, and not both.

```ayaz
if gate.is_open() and guard.sleeps() or guest_count > enough then
   gate.close()
end if
```

```
error: 'and' and 'or' stand here together. Which one goes first? Say it with parentheses: a and (b or c).
```

```ayaz
if gate.is_open() and (guard.sleeps() or guest_count > enough) then
   gate.close()
end if
```

### L36 A script tells, the host does

A script gives commands, listens and waits. It does no work itself. When it has ended, it remembers nothing; the host keeps what has to be kept. Ayaz stands beside the programming language of the host, whichever that is, and not against it.

We ask of every new word: is it needed to tell the story, or to do the work? What does the work stays outside.

### L37 Whoever repeats, rests

On every way through a `repeat` stands a `wait` or an `await`. So nobody can lock the world by going round and round.

```ayaz
repeat until gate.is_open()
   gate.push()
end repeat
```

```
error: This would go round without a rest, and nobody else would ever get his turn. In 'repeat' stands a 'wait' or an 'await', on every way through it.
```

```ayaz
repeat until gate.is_open()
   await gate.push()
end repeat
```

### L38 What is late has failed

What has a time is done in it, or the script is `failed`, because the next line builds on it. The script says what was late, and never guesses why. A block of `repeat` is finished all the same. Whoever cannot get out of one says so at once.

```ayaz
await gate.open() within short_rest
guard.say(greeting)
```

### L39 Nothing is rounded

Where a whole number is needed and there is 2.5, the script is `failed` and says so. To round it would be a guess, and nobody would know in which direction. Whoever wants to share something asks with `mod` what is left over, and nothing is lost.

```ayaz
measure Number seats_left from mod(seats, tables)
```

### L40 Nothing is left behind

A script does not end before its commands are over, those of `finally` too. If it said `flawless` while the engine is still starting, that would be a lie. How long it may take, `ensure` says with `within`.

### L41 Fuel for the imagination

Ayaz helps you to tell your story. It does not tell you which story to tell. The way of writing is strict, but what you do with it is free. We forbid something only when it prevents an accident. Three examples: the world stops, a number is used that nobody told, a line can never be reached. "We do not like it" is not a reason.

### L42 A task is a borrowed tool

A script has its own work. It also borrows tools from others: a camera, a drum, a light. It takes a tool by its name, uses it, and gives it back. When the script ends, all its tools are put away, also when something went wrong. `ensure` can say how long this may take. When the time is over, the script is `failed`, and it says what was still open. So no tool is left without an owner.

### L43 A secret stays on its page

*This law is a thought that we try out. It may change, or go away; see [next](next.md#a-secret).*

Whoever writes `secret` in front of a declaration says: "This is mine, leave it alone." Then only the page on which it stands may use it. There is no rank that opens it: the page above does not see it, the page below does not see it, and a page beside it in the same folder does not see it either.

It is a sign on the door, and no lock. Whoever opens the file reads it. So a password never stands in a script.

```ayaz
package @sea.@ship

type Letter
   fun read()
end type

secret def Letter letter

type Captain
   event sat_down
end type

def Captain captain

script ReadTheMail
   trigger
      captain.sat_down
   end trigger
   work
      letter.read()
   end work
end script

package @sea.@ship.deck

use @sea.@ship.letter

type Mate
   event got_curious
end type

def Mate mate

script Peek
   trigger
      mate.got_curious
   end trigger
   work
      letter.read()
   end work
end script
```

```
error: 'letter' is a secret of its page in @sea.@ship. Only that page may use it.
```

## Keywords

| Group | Keyword |
|---|---|
| Container | `package` `use` `secret` |
| Declaration | `type` `extend` `trait` `def` `const` `fun` `many` `event` `when` `measure` |
| Script | `script` `intent` `trigger` `pass` `input` `work` `task` `output` `on` `finally` `ensure` `promise` |
| Flow | `wait` `until` `await` `repeat` `each` `within` `if` `then` `else` `end` |
| Logic | `and` `or` `xor` `not` |
| Query | `select` `from` `to` `step` `where` `order` `descend` `limit` `do` |
| Result | `flawless` `flawed` `failed` |
| Kept for later | `inject` |

52 in all.

These 18 come with the language too, but they are no keywords. They are names that everybody has from the beginning:

| Group | Word |
|---|---|
| Type | `Number` `Time` `Text` `Bool` `Any` |
| Unit | `millisecond` `second` `minute` `hour` `day` `turn` |
| Calculation | `count` `exist` `sum` `average` `min` `max` `mod` |

`Any` stands for every type.

Each of them in one line stands in [words](words.md), and how they work in [language](language.md).
