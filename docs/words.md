# All words

52 words, each with one job. Nobody has to learn them alone: they come in pairs, and the first word tells what the rest will be.

| Word | What it does |
|---|---|
| **Where it belongs** | |
| `package` | the address of the file |
| `use` | brings a name from another address |
| `secret` | in front of a declaration: only this page may use it |
| **What there is** | |
| `type` | a kind of thing: there are horses |
| `extend` | a type that is another one too, and more |
| `trait` | something that different types can do |
| `def` | one thing of a type, with its name: this is the horse |
| `const` | a value that never changes |
| `fun` | a function of a type: a command or a question |
| `many` | many things and not one: a question gives them, or a `measure` |
| `event` | what a thing tells: it happened |
| `when` | behind a `fun`: when the command can be given. Behind an `event`: when it happens. In a `trigger`: what happens to one of many |
| `measure` | a value that is worked out |
| **The parts of a script** | |
| `script` | a story that runs from top to bottom |
| `intent` | what it is meant to do, in words for people |
| `trigger` | what wakes it |
| `pass` | in a `trigger`: hands one of many over to the script |
| `input` | what it is given |
| `work` | what it does, one line after the other |
| `output` | what it hands on at its end |
| `finally` | done at the end, however it went |
| `ensure` | what has to be kept at the end |
| `promise` | one thing that is kept |
| **How it goes on** | |
| `wait` | waits for a time |
| `until` | up to the moment when something happens or is true |
| `await` | gives a command and waits until it is done; or starts another script and waits until it is over |
| `task` | starts another script that runs beside this one from here on; it is stopped when this one ends |
| `repeat` | does all of it again and again, `until` it is so, or so many times: `push_count.turn`; alone, for ever; `end repeat until` asks after each round |
| `each` | does all of it once for each of many things, one after the other |
| `within` | it has to be done in this time, or it has `failed`; in `ensure`, the whole script |
| `on` | what to do when this comes back |
| `if` | only when it is true |
| `then` | ends the question of an `if` |
| `else` | when it is not true |
| `end` | closes a block |
| **Together** | |
| `and` | both |
| `or` | one of them is enough |
| `xor` | one of the two, and not both |
| `not` | the other way round |
| **Asking many** | |
| `select` | a name for each one that is looked at |
| `from` | where they come from |
| `to` | up to this number |
| `step` | in steps of this size |
| `where` | only those for which it is true |
| `order` | from small to big |
| `descend` | from big to small |
| `limit` | so many at most |
| `do` | what is worked out of all that was found: `do count(guest)` |
| **How it went** | |
| `flawless` | everything was done |
| `flawed` | it came to its end, but something was not done |
| `failed` | it broke off |
| **Kept for later** | |
| `inject` | for what a script is given from outside; it means nothing yet |

## Words that are no keywords

18 more come with the language: types, units and calculations.

| Word | What it is |
|---|---|
| **Types** | |
| `Number` | a number |
| `Time` | how long something takes |
| `Text` | words for people |
| `Bool` | yes or no |
| `Any` | any of them; only for what a command takes |
| **Units** | |
| `millisecond` | a thousandth of a second |
| `second` | a second |
| `minute` | 60 seconds |
| `hour` | 60 minutes |
| `day` | 24 hours |
| `turn` | one time round in a `repeat` |
| **Calculations** | |
| `count` | how many there are |
| `exist` | whether there is at least one |
| `sum` | all of them together |
| `average` | what each would have if all had the same |
| `min` | the smallest |
| `max` | the biggest |
| `mod` | what is left over |

All words of this page stand in one list, the [Ayaz Standard Keyword Schema](../keywords/README.md). From it, every community can make the words of its own language.

## The pairs

| Pair | It says |
|---|---|
| `type … end type` | what stands between belongs to it; the same with every block |
| `def Horse horse` | the kind, then the name |
| `wait until` | stand still until then |
| `await … on` | give the command, and answer what comes back |
| `on failed` | when it broke off |
| `if … then … else` | one way or the other |
| `ensure … promise` | what has to be kept |
| `each … from` | every one of them, one after the other |
| `from … to … step` | from here to there, in such steps |
| `order … descend` | in a row, from the biggest |
| `fun … when` | when the command **can be given** |
| `event … when` | when it **happens** |
