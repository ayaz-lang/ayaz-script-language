# Why there is no `break` and no `continue`, yet

Many languages have both. `break` leaves a loop in the middle, and `continue` leaves out the rest of a round. Ayaz has neither of them today. This page tells why, how one writes it instead, and what would change our mind. **This door is not shut.**

## The accident

In Ayaz a round that has begun is always finished. One can rely on it: what is opened at the top of a round is closed at its end.

With `break` that would be over. This is not Ayaz:

```
repeat
   door.open()
   wait short_break
   if guard.is_near() then
      break
   end if
   door.close()
   wait short_break
end repeat
```

The guard comes, the script leaves, and **the door stays open**. Nothing has gone wrong, so the script even says `flawless`. In ten lines one sees it. In a script that three people have changed, one does not.

`continue` does the same more quietly: it jumps over `door.close()` and goes on.

## How to write it

| What you want | In Ayaz |
|---|---|
| Stop when it is so | `repeat until guard.is_near()` |
| Do it first, and then ask | `end repeat until dice.shows() = lucky_side` |
| Stop for one of two reasons | `repeat until guard.is_near() or door.is_locked()` |
| Try ten times, and then give up | `within try_count.turn` |
| Leave something out in this round | `if` |

So the door from above is always closed, whenever the guard comes:

```ayaz
type Door
   fun open()
   fun close()
end type

type Guard
   fun Bool is_near()
end type

def Door door
def Guard guard

const Time short_break 2.second

script AirTheRoom
   work
      repeat until guard.is_near()
         door.open()
         wait short_break
         door.close()
         wait short_break
      end repeat
   end work
end script
```

## Where it pinches

We know one case that is not nice today: the decision falls in the middle of a round. "Roll the dice. If it is a six, stop at once. If not, hum and wait." Then the question stands there twice:

```ayaz
type Dice
   fun Number shows()
   fun roll()
end type

type Bell
   fun hum()
end type

def Dice dice
def Bell bell

const Number lucky_side 6
const Time short_break 2.second

script RollTheDice
   work
      repeat
         await dice.roll()
         if dice.shows() <> lucky_side then
            bell.hum()
            wait short_break
         end if
      end repeat until dice.shows() = lucky_side
   end work
end script
```

It works, but it is said twice. If that is your everyday, we want to know.

## What would change our mind

A word that is added later breaks nobody's script. A word that is taken away breaks many. So we wait until somebody needs it.

Do you? Then open an issue, and tell us:

1. **the story,** in plain words: what shall happen,
2. **the script,** as you have to write it today, and where it pinches,
3. **what happens to a round that is left in the middle:** who closes the door?

The third one is the hard one. Whoever has a good answer to it has half of the solution. When several people come with the same story, we think about it anew.

This is not like `run`. That one will not come, and [why](why-no-run.md) is another story.
