# With closed eyes

A player who never sees the level. He runs to the right, falls into a hole or gets stuck in a bush, shakes himself, stands at the beginning again, and tries once more, until he stands at the flag. Nobody tells him that a hole comes near. Nothing ever happens to him: this one does not die.

```
cargo run --manifest-path samples/blind/Cargo.toml
```

It opens your browser, and he begins to try, in a level that nobody has seen before. Nobody knows beforehand how many tries it will be: each one is played only when you come to it. On the left stands the game with the level that only you see, below it the script that is at work, line by line, and on the right what he leaves behind. A yellow name is a script that runs now; click it, and it stays. Change `Player.ayaz`, take a new level, and the changed player tries.

Every level has a number, from 1 to 9999, and the same number is always the same level. Number 1 is made by hand; all others are made by [ayaz_builder.rs](ayaz_builder.rs). We let him try the first 400, and he came to every flag: half of them in 29 tries or fewer, and the longest took 108.

`--record 1` behind the command, after `--`, plays a level to its end at once and writes `watch.html`, a page that needs nothing else and can be given to others.

## What he is told

| He knows | He does not know |
|---|---|
| where he is, and how high | that there are holes, bushes, walls and others |
| that he has stumbled, and where | over what |
| what he has written down himself | how high he jumps, and what pulls him down |

That is all, and one can look it up: [ayaz_player.rs](ayaz_player.rs) stands between the game and the scripts, and nothing else reaches them.

## How he learns

1. **His own body.** In the first try he jumps three times, short, middle and long, and writes down how far each went. During the long one he looks at his height three times. In the second beat he climbs less than in the first, and out of that he works out what pulls him down: `measure Number pull`.
2. **A new place.** He stumbles where he has never stumbled before. So he plans one more jump, a little before that place.
3. **The same place again.** He presses a step earlier. When that does not help, he jumps farther.
4. **Nothing helps.** Then the jump before was the wrong one. He forgets the last one and thinks about that one again.
5. **A wall.** Nobody stumbles there. But whoever runs and still stands at the same place does not come any farther, so he gives up by himself.

He plays the same way every time, and so does the level. Whoever does the same again stumbles at the same place again; that is what he builds on.

## The files

| File | What stands in it |
|---|---|
| [Player.ayaz](src/blind/player/Player.ayaz) | the player: seven scripts, and what he works out |
| [Body.ayaz](src/blind/body/Body.ayaz) | what he can feel, do and write down |
| [ayaz_level.rs](ayaz_level.rs) | what a level is, and the first one |
| [ayaz_builder.rs](ayaz_builder.rs) | makes a level out of a number |
| [ayaz_game.rs](ayaz_game.rs) | one game, try after try |
| [ayaz_door.rs](ayaz_door.rs) | gives the page and the tries to the browser |
| [ayaz_runner.rs](ayaz_runner.rs) | his body, and what the level does to it |
| [ayaz_player.rs](ayaz_player.rs) | between the two |
| [ayaz_plan.rs](ayaz_plan.rs) | what he has written down, because a script forgets everything when it ends |
| [ayaz_record.rs](ayaz_record.rs) | all tries, for the page |
| [blind.html](page/blind.html) | the page on which one watches |

## What it is not

There is no neural network in it. He measures, works out, and remembers, and at every jump one can read why he does it. He also learns each level by heart: in another one only what he knows of his own body would help him, and today he finds that out anew every time.
