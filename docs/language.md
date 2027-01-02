# Language

How Ayaz works, from the first line to the last. The sentences are short, and every piece of code on this page is checked.

- Want to try it first? Read [Start](start.md).
- Want to know one keyword exactly? Read its page in the [rules](rules/README.md).
- What is decided, and binds everything here, stands in the [law](law.md).

## The house

All examples happen in one house. Here is what there is:

```ayaz
type Door
   event knocked
   fun Bool is_open()
   fun Bool is_locked()
   fun Number guests()
   fun open()
   fun close()
   fun push()
end type

type Bell
   event rung
   fun ring()
end type

type Kitchen
   fun Number cakes()
   fun Bool is_hot()
   fun heat()
   fun cool()
   fun lay_out(Number how_many)
   fun bake()
      event smelled_good
   end fun
end type

type Guest
   fun Bool is_hungry()
   fun Number hunger()
   fun eat()
end type

type House
   fun many Guest guest()
   fun say(Text what)
end type

def Door door
def Bell bell
def Kitchen kitchen
def House house

const Number enough 5
const Number push_count 3
const Time short_rest 2.second
const Time long_rest 10.second
const Text welcome "Welcome."
const Text cake_is_ready "The cake is ready."
```

Below some examples stands what happens. `>` is what the host tells, and the other lines are what the script does. The number in front is the time in seconds.

The **host** is the program around the scripts, such as a game or a page. It owns the door and the kitchen. The script says what shall happen, and the host does it.

## Lines and names

One line says one thing. What belongs to a line stands below it, exactly 3 spaces further in.

| What | How it is written | |
|---|---|---|
| a type, a trait, a script | big letters at the beginning of each word | `Door`, `LetThemIn` |
| everything else | small letters, `_` between the words | `door`, `short_rest` |

Names may have letters of every alphabet: `ön_kapı`, `正門`. One name uses one alphabet only, because some letters look alike and are not the same.

## Comments

What stands behind `#` is for people. Ayaz does not read it.

```ayaz
script LetThemIn
   # First the bell, so that the cook knows.
   trigger
      door.knocked   # by hand, and not with a stick
   end trigger
   work
      bell.ring()
      door.open()
   end work
end script
```

There is no sign for a comment of many lines. Each line has its own `#`. A comment right above a declaration is shown by the editor wherever the name is used.

## Blocks

A block begins with a word and ends with `end` and the same word.

```ayaz
if door.is_locked() then
   bell.ring()
else if kitchen.is_hot() then
   kitchen.cool()
else
   door.open()
end if
```

These are blocks:

| Where | Which |
|---|---|
| at the edge of the file | `type`, `trait`, `script`, and a `measure` of many lines |
| in a type | a `fun` with events in it |
| in a script | all its parts, such as `trigger` and `work` |
| in the work | `if`, `repeat`, `each`, `on` |

All other lines have no `end`. A type with nothing in it is one line too: `type Mouse extend Living`. If an `end` is missing, it is an error, and it says which line opened the block.

## Files and folders

All files lie in one folder, `src`. The folders give the address:

```
src/
   castle.server/            a solution
      town/                  a module
         market/             a package
            Fish.ayaz        package @castle.server.@town.market
   main.ayaz                 outside of everything
```

The first line of a file is its address, the same as its folders. All files of one folder see each other. What comes from somewhere else is brought with `use`:

```ayaz
package @house.@garden

use @house.@shed.Rake

def Rake old_rake

script Clean
   work
      old_rake.pull()
   end work
end script
package @house.@shed

type Rake
   fun pull()
end type
```

- Inside a module a file may use whatever it brings with `use`, from above, from beside and from below.
- Only work goes downwards: a script starts those of its own package and below it, and never one that lies above or beside it. [The ship](ship.md) tells it as a story.
- `secret` in front of a declaration says that only this page may use it: `secret def Letter letter`. No other page sees it, not even one in the same folder. It is a sign on the door, and no lock.
- An address is always whole, at home too: the solution, the module, the folders, and the name. `use @castle.shared.@item.Sword`. The editor leads through it: behind `@` it shows the solutions, behind the second `@` the modules, and behind each dot what lies there.
- Two modules never need each other.
- When a package needs something from outside, it says so with a `trait` of its own. The type outside gets that trait.
- Two packages may use the same name, but not for a `def`. There is only one thing of that name in the whole project, because the host calls it so.
- `main.ayaz` sees everybody. Nobody sees `main.ayaz`.

A `use`, a `def`, a `const` or a `measure` that nobody uses is an error. A `type`, a `trait` and a `script` are an offer, so they may wait for somebody.

Exactly: [package](rules/package.md), [secret](rules/secret.md).

## Things and values

| Line | It says |
|---|---|
| `type Door` | there are doors, and this is what they can do |
| `def Door door` | there is one, and it is called `door` |
| `const Number enough 5` | a number that never changes |
| `const Time short_rest 2.second` | a time: `.millisecond` `.second` `.minute` `.hour` `.day` |
| `const Text welcome "Welcome."` | a text |

In a script a value always has a name. So one reads what it is for.

```ayaz
if door.guests() > 5 then
   door.close()
end if
```

```
error: No bare number here. Give it a name with a constant (const).
```

Only zero needs no name: `door.guests() > 0`.

A text stands in quotes and may have many lines. A quote inside it is written twice. When the last quote stands alone on its line, the spaces in front of it are taken away from every line. Ayaz hands the text on as it is, so it may be Markdown too.

```ayaz
const Text old_story
   "
   # The old house

   Nobody lived here for **a hundred years**.
   Then somebody said: ""I will bake a cake.""
   "
```

Exactly: [type](rules/type.md), [def](rules/def.md), [const](rules/const.md).

## Commands, questions, events

What a thing can do stands in its type. There are three kinds:

| In the type | In a script | |
|---|---|---|
| `fun open()` | `door.open()` | a **command**: it gives back nothing, and the host does something |
| `fun Bool is_open()` | `door.is_open()` | a **question**: it gives back something |
| `event knocked` | `door.knocked` | an **event**: it happened, and it is over |

A command and a question have parentheses. An event has none. So one sees at once which of them it is.

- It is always one certain thing, a dot, and what it does. `Door.open()` does not exist, because nobody knows which door.
- A command may take values and things: `kitchen.lay_out(enough)`. With `Any` in the type it takes everything: `fun follow(Any target)`.
- An event brings nothing with it. Whoever wants to know more asks a question.
- `many` gives back many things: `fun many Guest guest()`. A query takes them, and an `each`.
- The script never asks the host. The host tells an answer when it changes, and the script looks at what was told last. See [the notebook](notebook.md).

Exactly: [fun](rules/fun.md), [event](rules/event.md).

### With `when`

A type may say more about itself:

```ayaz
type Oven
   fun Bool is_on()
   fun turn_on() when not is_on()
   event got_hot when heat() > very_hot
   event broke when turn_on() failed
   fun Number heat()
end type

const Number very_hot 200
```

| Line | It says |
|---|---|
| `fun turn_on() when not is_on()` | the command may be given only then. At another time the script is `failed`, and the host never hears of it |
| `event got_hot when heat() > very_hot` | it happens in the moment in which this becomes true, and not while it stays true |
| `event broke when turn_on() failed` | it happens when the command has ended so |

- An event with `when` follows by itself. Nobody may tell it, not even the host.
- What is already true when the world starts is no news, so no event comes from it.
- Behind the end of a command one may ask for more: `event still_hungry when eat() flawless and hunger() > hungry`.
- **Take care with an event without `when`.** The host tells it, and Ayaz believes it. If something else must be true at the same time, ask for it: `door.knocked and not door.is_open()`.

## What it is, and what it can do

```ayaz
type Living
   fun make_sound()
end type

trait MouseHunter
   fun hunt()
end trait

type Cat extend Living
   trait MouseHunter
end type

type Owl extend Living
   trait MouseHunter
   fun fly()
end type
```

`extend` says what something **is**. A cat is a living thing, so it can do all that a `Living` can do. `trait` says what something **can do**. A cat and an owl can both hunt mice.

- Where a `Living` is asked for, a cat and an owl are both welcome. But one can say to it only what every `Living` knows.
- A type extends one other type at most. It may have many traits.
- A trait extends nothing, and no thing is made from it: `def MouseHunter tom` does not exist.
- A type never gets two functions of the same name. Only two traits may bring the same one, when both are written alike.

Exactly: [type](rules/type.md).

## Comparing and joining

| Written | It is true when |
|---|---|
| `a = b` `a <> b` | they are equal, they are not equal |
| `a > b` `a < b` | it is more, it is less |
| `a >= b` `a <= b` | it is at least, it is at most |
| `a and b` | both are true |
| `a or b` | one is enough |
| `a xor b` | one is true, and not both |
| `not a` | `a` is not true |

`=` only compares. Nothing gets a new value by it.

Two different words never stand side by side without parentheses. So nobody has to know which one goes first:

```ayaz
if door.is_open() and kitchen.is_hot() or door.is_locked() then
   bell.ring()
end if
```

```
error: 'and' and 'or' stand here together. Which one goes first? Say it with parentheses: a and (b or c).
```

```ayaz
if door.is_open() and (kitchen.is_hot() or door.is_locked()) then
   bell.ring()
end if
```

- One pair of parentheses is enough. What needs more gets a name with `measure`, or is said in two scripts.
- Events come in one by one. So `or` may join two of them, and `and` may not.
- Numbers are exact: `0.1` and `0.2` make `0.3`, and not a little more.

Exactly: [and](rules/and.md).

## Measures

A measure is a name for a value that is always up to date. It is like a mirror: it shows what is there now, and nobody can write into it.

```ayaz
measure Number guest_count from door.guests()

script LayTheTable
   trigger
      door.knocked
   end trigger
   work
      kitchen.lay_out(guest_count)
   end work
end script
```

```
0.0  > door.guests() 4
1.0  > door.knocked
1.0  kitchen.lay_out(4)
1.0  [LayTheTable flawless]
2.0  > door.guests() 5
3.0  > door.knocked
3.0  kitchen.lay_out(5)
3.0  [LayTheTable flawless]
```

First stands what it is, a `Number`, a `Time` or a `Bool`. Then its name. Behind `from` stands where the value comes from.

Exactly: [measure](rules/measure.md).

### Calculating

A calculation stands in a measure, and there it gets a name.

```ayaz
measure Number guest_count from door.guests()
measure Number cake_count from kitchen.cakes()
measure Number cakes_left from mod(cake_count, guest_count)
measure Number cakes_each from (cake_count - cakes_left) / guest_count

script Share
   trigger
      door.knocked
   end trigger
   work
      kitchen.lay_out(cakes_each)
      kitchen.lay_out(cakes_left)
   end work
end script
```

```
0.0  > kitchen.cakes() 10
0.0  > door.guests() 3
1.0  > door.knocked
1.0  kitchen.lay_out(3)
1.0  kitchen.lay_out(1)
1.0  [Share flawless]
```

| Written | |
|---|---|
| `a + b` `a - b` `a * b` `a / b` | two different signs need parentheses |
| `min(a, b)` `max(a, b)` | the smallest, the biggest |
| `mod(a, b)` | what is left over: `mod(10, 3)` is 1 |

- `min`, `max` and `mod` stand alone in a measure.
- Two times may be added, taken away, or put into `min`, `max` and `mod`. They are not multiplied or divided.
- A number below zero is written `-5`. A name is not turned round like this: not `-gold`, but `zero - gold`.
- A number that gets too big stops at the end of the scale.

### Nobody has told it

A number that nobody has told is **not** zero. Ayaz does not make one up. Here nobody has said how many guests there are:

```ayaz
measure Number guest_count from door.guests()

script LayTheTable
   trigger
      door.knocked
   end trigger
   work
      kitchen.lay_out(guest_count)
   end work
end script
```

```
1.0  > door.knocked
1.0  [LayTheTable failed]
     kitchen.lay_out(guest_count): door.guests() is not in the notebook. The host has to write it: a number.
```

A `trigger` and a `wait until` can wait, so they sleep on until somebody tells the number. The host hears of it once.

It is the same with yes and no: as long as the host has said neither, the script says that it `is not in the notebook`. For all things of a type the host may write one line, such as "no guest is hungry"; see [the notebook](notebook.md#one-line-for-all).

### Dividing by zero

It has no answer, and Ayaz does not make one up. In a question one asks for it first, or the file is an error:

```ayaz
measure Number cakes_each from kitchen.cakes() / guest_count
measure Number guest_count from door.guests()

script Feast
   trigger
      cakes_each > enough
   end trigger
   work
      bell.ring()
   end work
end script
```

```
error: Here is divided by 'guest_count', and it can be zero. Ask that first, in this line: guest_count <> 0 and ...
```

`guest_count > 0 and cakes_each > enough` is right. `and` stops at the first no, so nothing is divided. `guest_count >= enough` is right as well, because `enough` is more than zero. `guest_count >= 0` is not.

In `work` the number may change between the question and the command. So a division by zero makes the script `failed` there, as a number that nobody has told does.

### Asking many

A query looks at many things and works out one value from them.

```ayaz
measure Number hungry_guests
   select guest
   from house.guest()
   where guest.is_hungry()
   do count(guest)
end measure

script Bake
   trigger
      hungry_guests > 0
   end trigger
   work
      kitchen.lay_out(hungry_guests)
   end work
end script
```

```
0.0  > not Guest.is_hungry()
0.0  > house.guest() has anna, ben, cem
1.0  > anna.is_hungry()
1.0  kitchen.lay_out(1)
1.0  [Bake flawless]
```

| Line | It says |
|---|---|
| `select guest` | a name for each one that is looked at |
| `from house.guest()` | where they come from; or numbers, `from 0 to 100 step 2` |
| `where guest.is_hungry()` | only those |
| `order x descend` | from big to small; without `descend` from small to big. It needs a `limit` |
| `limit 3` | only the first three |
| `do count(guest)` | what comes out: `count` `exist` `sum` `min` `max` `average` |

- `select`, `from` and `do` are needed. The lines always stand in this order.
- Things can only be counted, `count`, or looked for, `exist`. The others want numbers.
- `exist` answers yes or no, so its measure is a `Bool`.
- When there is nobody, a number is 0 and `exist` is no.
- Here a number needs no name, because the line says what it is for.
- One query looks at 100000 numbers at most.

Whoever wants the things themselves, and not a number about them, writes `many` and leaves out the `do`:

```ayaz
measure many Guest hungriest
   select guest
   from house.guest()
   where guest.is_hungry()
   order guest.hunger() descend
   limit 1
end measure

script Serve
   trigger
      door.knocked
   end trigger
   work
      each guest from hungriest
         guest.eat()
      end each
   end work
end script
```

```
0.0  > not Guest.is_hungry()
0.0  > house.guest() has anna, ben, cem
0.0  > ben.is_hungry()
0.0  > ben.hunger() 30
0.0  > cem.is_hungry()
0.0  > cem.hunger() 80
1.0  > door.knocked
1.0  cem.eat()
1.0  [Serve flawless]
```

It is worked out when it is needed, and nothing is kept of it. It stands behind the `from` of an [each](#one-after-the-other) or of a `pass` in a `trigger`, and nowhere else.

Exactly: [select](rules/select.md).

## Scripts

A script is a story. It runs from top to bottom.

```ayaz
script LetThemIn
   intent
      "Nobody shall wait in the rain."
   end intent
   trigger
      door.knocked and not door.is_locked()
   end trigger
   work
      door.open()
      house.say(welcome)
      wait short_rest
   end work
   finally
      door.close()
   end finally
end script
```

```
0.0  > not door.is_locked()
1.0  > door.knocked
1.0  door.open()
1.0  house.say("Welcome.")
3.0  door.close()
3.0  [LetThemIn flawless]
```

The parts always stand in this order. Only `work` is needed.

| Part | It says |
|---|---|
| `intent` | why the script is there, in words for people |
| `trigger` | what wakes it up |
| `input` | what it is given |
| `work` | what it does |
| `output` | what it hands on |
| `finally` | what is done at the end, however it went |
| `ensure` | what must be true at the end, and how long it may take |

The `intent` never runs. It may be in any language, and `ayaz check` shows it. It belongs to the person: when it and `work` do not agree, `work` is wrong. An AI may change the `work`, and never the `intent`.

Exactly: [script](rules/script.md), [intent](rules/intent.md).

### What wakes a script

| In the `trigger` | It wakes |
|---|---|
| `door.knocked` | every time it happens |
| `door.is_open()` | when the answer **becomes** yes, and not while it stays yes |
| `door.guests() > enough` | when it becomes true |
| `Bake flawless` | when the script `Bake` has ended so |
| `door.knocked or bell.rung` | when one of them happens |

- A script runs once at a time. What would wake it while it runs is lost.
- One event may wake many scripts. All of them look at the same moment before any of them does something. So their order changes nothing.
- What shall happen only once asks for it: `door.knocked and not door.is_open()`. The host knows the answer, also after a restart.
- A script that waits costs nothing.
- When scripts wake each other for ever and no time passes, they are stopped.

A `trigger` may also listen to many, and hand over **which one it was**:

```ayaz
measure many Guest hungry_guest
   select guest
   from house.guest()
   where guest.is_hungry()
end measure

script ServeThem
   trigger
      pass guest from hungry_guest
   end trigger
   work
      guest.eat()
   end work
end script
```

```
0.0  > not Guest.is_hungry()
0.0  > house.guest() has anna, ben, cem
1.0  > ben.is_hungry()
1.0  ben.eat()
1.0  [ServeThem (ben) flawless]
```

| In the `trigger` | It wakes |
|---|---|
| `pass guest from hungry_guest` | when somebody comes to those whom the measure chooses |
| `pass guest from house.guest() when guest.arrived` | when it happens to one of them |
| `guest from house.guest() when guest.arrived` | the same, and the script does not learn to whom |

- `pass` hands him over to the whole script, up to `finally`. It runs once for each of them, and for one and the same guest once at a time.
- What stays so is chosen in the measure. Behind `when` stands only an event.
- `from` has to be there. A guest of another house wakes nobody.

A script without a `trigger` is started by another script.

Exactly: [trigger](rules/trigger.md).

## The work

### If

`if` asks once, and does one block or the other. Behind the question stands `then`. An example stands under [Blocks](#blocks).

Exactly: [if](rules/if.md).

### Wait

```ayaz
door.open()
wait short_rest
house.say(welcome)
wait until bell.rung
door.close()
```

```
0.0  > door.knocked
0.0  door.open()
2.0  house.say("Welcome.")
5.0  > bell.rung
5.0  door.close()
5.0  [Example flawless]
```

`wait` waits for a time. `wait until` waits for a question, an event or the end of a script.

When scripts wait for each other in a ring, nobody could ever go on. The one that closes the ring is `failed`, and says who waits for whom.

Exactly: [wait](rules/wait.md).

### With `await` and without

| Line | It says |
|---|---|
| `door.open()` | "Open the door." The script goes on at once |
| `await door.open()` | "Open the door, and I wait until you are ready." |

```ayaz
await door.open()
house.say(welcome)
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() is done
3.0  house.say("Welcome.")
3.0  [Example flawless]
```

Whoever writes `await` needs what comes of it. So when the door cannot be opened, the script stops and is `failed`:

```ayaz
await door.open()
house.say(welcome)
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() is not done
3.0  [Example failed]
     await door.open(): not done
```

Without `await` the script goes on, and is `flawed` at its end.

A script never ends before its commands are over, also those without `await`.

Exactly: [await](rules/await.md).

### What a command tells on its way

A command may take a while, and something may happen in between. Whoever awaits it may answer with `on`:

```ayaz
await kitchen.bake()
   on smelled_good
      bell.ring()
   end on
house.say(cake_is_ready)
```

```
0.0  > door.knocked
0.0  kitchen.bake()
2.0  > kitchen.bake() tells smelled_good
2.0  bell.ring()
6.0  > kitchen.bake() is done
6.0  house.say("The cake is ready.")
6.0  [Example flawless]
```

The event is not the end. The command is over only when the host says so. If a second event comes while the script still answers the first, it waits for its turn, and nothing is lost.

Exactly: [on](rules/on.md).

### Again and again

| Line | How often |
|---|---|
| `repeat until door.is_open()` | until it is so; asked before each round |
| `repeat … end repeat until door.is_open()` | until it is so; asked after each round |
| `repeat push_count.turn` | so many times |
| `repeat` | for ever, until the script ends |

```ayaz
repeat until door.is_open()
   door.push()
   wait short_rest
end repeat
house.say(welcome)
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
3.0  > door.is_open()
4.0  house.say("Welcome.")
4.0  [Example flawless]
```

- A round is always finished. At 3.0 the door was open, and the script rested until 4.0.
- There must be a `wait` or an `await` in it. Otherwise nobody else would ever get a turn.
- The number of turns must be whole. Nothing is rounded.
- It is for an action. For each one of many things there is `each`.

Exactly: [repeat](rules/repeat.md). Where are `break` and `continue`? [Here](why-no-break.md).

### One after the other

```ayaz
each guest from house.guest()
   guest.eat()
   wait short_rest
end each
house.say(welcome)
```

```
0.0  > house.guest() has anna, ben
0.0  > door.knocked
0.0  anna.eat()
2.0  ben.eat()
4.0  house.say("Welcome.")
4.0  [Example flawless]
```

- With a `wait` or an `await` inside, one comes after the other. Without, all of them in the same moment.
- Who is there is looked at once. Whoever comes later is not among them, and whoever has gone meanwhile is passed over.
- The name stands for the one whose turn it is, and only in there.

What all of them shall do at the same time, each at his own pace, is a script with a `pass` in its `trigger`.

Exactly: [each](rules/each.md).

### In time

`within` says how long it may take. When the time is over, the script is `failed`, and `finally` is still done.

```ayaz
await door.open() within short_rest
house.say(welcome)
```

```
0.0  > door.knocked
0.0  door.open()
2.0  [Example failed]
     await door.open() within short_rest: not done within 2 seconds
9.0  > door.open() is done
```

| Line | It must be over |
|---|---|
| `await door.open() within short_rest` | in this time |
| `repeat until door.is_open() within long_rest` | in this time |
| `repeat until door.is_open() within push_count.turn` | after so many rounds |
| `repeat until door.is_open() within long_rest and push_count.turn` | in both |

A `repeat` is not left in the middle. The round is finished first, and then the script is `failed`.

The host is not stopped. The door may still open later.

## Scripts that work together

One script can start another one. It gives it a name, as behind `def`.

| Line | It says |
|---|---|
| `await Bake baking` | start it, and wait until it is over |
| `task Bake baking` | start it, and go on at once: both run at the same time |
| `await baking` | wait for the task that was started above |

```ayaz
script Bake
   work
      kitchen.heat()
      wait short_rest
   end work
   finally
      kitchen.cool()
   end finally
end script

script Party
   trigger
      door.knocked
   end trigger
   work
      task Bake baking
      house.say(welcome)
      await baking
      house.say(cake_is_ready)
   end work
end script
```

```
0.0  > door.knocked
0.0  kitchen.heat()
0.0  house.say("Welcome.")
2.0  kitchen.cool()
2.0  [Bake flawless]
2.0  house.say("The cake is ready.")
2.0  [Party flawless]
```

A task is a borrowed tool. When the script ends, it is put away: a task that still runs is stopped, and its `finally` is done. That is no failure.

- One name is one start. Whoever needs a second one gives it a second name.
- When a script that is awaited is `failed`, the script that waits is `failed` too. When it is `flawed`, the other one is `flawed` too.
- A task that nobody awaits and that goes wrong makes the script `flawed`.

Exactly: [await](rules/await.md), [task](rules/task.md). Why no script can be started and forgotten: [Why there is no `run`](why-no-run.md).

### Giving and handing on

```ayaz
measure Number guest_count from door.guests()

script CallThem
   input
      Bell with
      Time pause else short_rest
   end input
   work
      with.ring()
      wait pause
   end work
   output
      Number came from guest_count
   end output
end script

script Dinner
   trigger
      door.knocked
   end trigger
   work
      await CallThem calling(with: bell)
      kitchen.lay_out(calling.came)
   end work
end script
```

```
0.0  > door.guests() 3
1.0  > door.knocked
1.0  bell.ring()
3.0  [CallThem flawless]
3.0  kitchen.lay_out(3)
3.0  [Dinner flawless]
```

| Line | It says |
|---|---|
| `Bell with` | this must be given |
| `Time pause else short_rest` | this may be given; if not, it is `short_rest` |
| `CallThem calling(with: bell)` | each thing is given by its name, in any order |
| `Number came from guest_count` | the value is handed on under the name `came` |
| `calling.came` | what `calling` has handed on |

- A value is taken once. An input is taken at the start, an output at the end of `work`. A measure goes on changing: `guest_count` is now, and `calling.came` was then.
- What is handed on may be read only where it is sure that the script has ended and has not `failed`. Otherwise the file is an error.
- A script with an `input` has no `trigger`, because then nobody would be there to give it something.
- A measure stands outside of the scripts, so it does not see an input.

Exactly: [input](rules/input.md), [output](rules/output.md).

### Why the lines look different

Each line says when its value is known.

| Written | When it is known |
|---|---|
| `const Number enough 5` | always. The value stands right behind the name |
| `measure Number guest_count from door.guests()` | now, and it changes. It is a mirror |
| `Number came from guest_count` | when the script has run. It is a photograph |
| `Time pause else short_rest` | when somebody starts the script. Maybe he gives nothing, so the line says what it is otherwise |

## How it ended

Every script ends in one of three ways:

| Result | When |
|---|---|
| `flawless` | everything was done |
| `flawed` | it came to its end, but something was not done |
| `failed` | it broke off. The rest of `work` is left out, and `finally` is still done |

Whoever awaits a script may answer how it went:

```ayaz
script Bake
   work
      await kitchen.heat()
   end work
end script

script Dinner
   trigger
      door.knocked
   end trigger
   work
      await Bake baking
         on flawless
            house.say(cake_is_ready)
         end on
         on flawed or failed
            bell.ring()
         end on
      door.open()
   end work
end script
```

```
0.0  > door.knocked
0.0  kitchen.heat()
2.0  > kitchen.heat() breaks off: the oven is broken
2.0  [Bake failed]
     await kitchen.heat(): the oven is broken
2.0  bell.ring()
2.0  door.open()
2.0  [Dinner flawless]
```

What was answered with `on` is dealt with. So `Dinner` goes on, and it is `flawless`.

- In `finally`, `on` asks how the script itself went.
- `if` never asks for a result.
- There is no `on` inside an `on`.

Exactly: [flawless](rules/flawless.md), [on](rules/on.md), [finally](rules/finally.md).

### What must be true at the end

```ayaz
script LetThemIn
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   ensure
      within long_rest
      promise door.open()
   end ensure
end script
```

```
0.0  > door.knocked
0.0  door.open()
0.0  [LetThemIn flawless]
```

`within` says how long the whole script may take. `promise` names a command that must have been done. If it was not done, the script is `flawed`.

Exactly: [ensure](rules/ensure.md).

## Kept for later

`inject` is a keyword already, and it means nothing yet. It is kept for what a script is given from outside.

## The host

A script can do nothing but what the host gives it. How a program or a page becomes the host stands in [The host](host.md).
