# The notebook: how a script knows things

This is the one idea that surprises everybody. It takes two minutes.

## Two lines that look alike

```
gate.open()
wolf.health()
```

Both have parentheses. But they go two different ways.

- `gate.open()` is a **command**. The script says to the game: "Open the gate." The game does it.
- `wolf.health()` is a **question**. The script does **not** go to the game. It looks into a notebook.

## The notebook

Think of a notebook between the game and the scripts.

```
   the game    --- writes --->   the notebook   <--- read ---   the scripts

                                 wolf.health()    5
                                 gate.is_open()   yes
```

The **game writes**. Each time the health of the wolf changes, it writes the new number. In Rust this is one line:

```rust
home.set_float("wolf.health()", 5.0)?;
```

In a page in the browser it looks the same:

```js
world.set('wolf.health()', 5);
```

The **script reads**. It always finds the last number that was written.

## An example

```ayaz
type Wolf
   fun Number health()
end type

type Gate
   event knocked
end type

type Bell
   fun ring()
end type

def Wolf wolf
def Gate gate
def Bell bell

const Number weak 10

script HelpTheWolf
   trigger
      gate.knocked
   end trigger
   work
      if wolf.health() < weak then
         bell.ring()
      end if
   end work
end script
```

The game writes 5, and then somebody knocks. The script looks into the notebook, finds 5, and the bell rings:

```
wolf.health() 5
gate.knocked

   bell.ring()
   [HelpTheWolf flawless]
```

## And when nothing was written?

Then the page is empty. Ayaz does not say "it is probably zero". A wolf with zero health is dead, and nobody has said that. So the script stops there and says why:

```
gate.knocked

   [HelpTheWolf failed]
      if wolf.health() < weak then: wolf.health() is not in the notebook. The host has to write it: a number.
```

If you see **is not in the notebook**, your game has forgotten to write this line. Write it once at the beginning, and again each time it changes.

It is the same with yes and no. In the notebook stands a yes, or a no, or nothing:

| In the notebook | The script |
|---|---|
| `gate.is_open()` yes | knows that it is open |
| `gate.is_open()` no | knows that it is not open |
| nothing | knows nothing, and says so: `gate.is_open() is not in the notebook. The host has to write it: yes or no.` |

Why not simply take it for a no? Think of somebody who has forgotten to write it. He would always get a no, and would believe that he had not forgotten anything.

## One line for all

A thousand wolves, and none of them is dead. Nobody has to write a thousand lines. One line with the type in front counts for all of them, also for those that come later:

```rust
home.set("Wolf.is_dead()", false)?;     // all wolves
home.set("wolf_17.is_dead()", true)?;   // but this one is
```

When a script asks for `wolf_17`, Ayaz looks for his own line first. Only if there is none, it takes the line for all.

That is no guess. The game has written it.

## Why it is so

Because a script waits:

```
wait until wolf.health() < weak
```

If the script asked the game, it would have to ask again and again, a hundred times in a second: "How much now? How much now?" With the notebook it sleeps. When the game writes a new number, Ayaz looks who waits for it, and wakes that script up. A thousand scripts may wait, and it costs almost nothing.

## In one line

**The game writes, the script reads. Only a command goes from the script to the game.**

The two never touch each other. The notebook is a messenger between them, and nobody blames the messenger: it says only what was written.
