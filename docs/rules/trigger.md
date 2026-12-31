# `trigger`

Says what wakes a script up.

## Syntax

```
trigger
   <condition>
end trigger
```

Or it is about one of many:

```
trigger
   pass <name> from <measure many>
end trigger
```

```
trigger
   pass <name> from <many> when <event>
end trigger
```

The condition is an event, a question, a comparison or the result of a script, or several of them joined. It stands on one line.

## Where it is allowed

In a script, above `work`. A script without a `trigger` is started by another script, with [await](await.md) or [task](task.md).

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Bool is_open()
   fun Bool is_locked()
   fun Number guests()
   fun open()
   fun close()
end type

type Bell
   event rang
   fun ring()
end type

type Cook
   fun Number open_orders()
   fun make_tea()
end type

type Wolf
   event died
   event bitten
   fun Bool is_near()
   fun Number health()
   fun lie_down()
   fun howl()
end type

type Forest
   fun many Wolf wolf()
end type

type Cave
   fun many Wolf wolf()
   fun lock()
end type

def Door door
def Bell bell
def Cave cave
def Cook cook
def Forest forest

const Number enough 2
const Number all_apples 12
const Time short 2.second
const Number weak 20

measure Number guest_count from door.guests()
measure Number share from all_apples / guest_count
```

## What wakes a script

### trigger.1

An event wakes the script when it happens, and every time it happens. When an event happens is said at the [event](event.md) itself.

```ayaz
script Example
   trigger
      bell.rang
   end trigger
   work
      cook.make_tea()
   end work
end script
```

```
0.0  > bell.rang
0.0  cook.make_tea()
0.0  [Example flawless]
3.0  > bell.rang
3.0  cook.make_tea()
3.0  [Example flawless]
```

### trigger.2

A question wakes the script when its answer *becomes* yes. While it stays yes, nothing happens. When it was no in between and becomes yes again, the script wakes up again.

Here the host says at 1.0 that the door is open. At 2.0 it says so once more, and that is nothing new.

```ayaz
script Example
   trigger
      door.is_open()
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  > not door.is_open()
0.0  > not door.is_open()
1.0  > door.is_open()
1.0  bell.ring()
1.0  [Example flawless]
2.0  > door.is_open()
3.0  > not door.is_open()
4.0  > door.is_open()
4.0  bell.ring()
4.0  [Example flawless]
```

It is the same with a comparison. The third guest wakes the script, and the fourth one does not. What the first line means stands in [trigger.7](#trigger7).

```ayaz
script Example
   trigger
      door.guests() > enough
   end trigger
   work
      cook.make_tea()
   end work
end script
```

```
0.0  nobody knows: door.guests() is not in the notebook. The host has to write it: a number.
0.0  > door.guests() 2
1.0  > door.guests() 3
1.0  cook.make_tea()
1.0  [Example flawless]
2.0  > door.guests() 4
```

### trigger.3

An event may be joined with questions by `and`. They must be true in the moment in which the event happens.

The first knock finds the door locked, so nobody opens.

```ayaz
script Example
   trigger
      door.knocked and not door.is_locked()
   end trigger
   work
      door.open()
   end work
end script
```

```
0.0  > door.is_locked()
1.0  > door.knocked
2.0  > not door.is_locked()
3.0  > door.knocked
3.0  door.open()
3.0  [Example flawless]
```

The question alone does not wake the script: at 2.0 the door is no longer locked, and nothing happens until somebody knocks.

> **Take care with an event that has no `when`.** The host tells it, and Ayaz believes it. If the host says `door.knocked` while the door stands open, the script wakes up all the same. So whoever writes the script asks, behind `and`, for everything that has to be true: `door.knocked and not door.is_open()`. And whoever writes the host tells an event only when it has really happened.
>
> An event that has a `when`, such as `event knocked when knock_force() > soft_touch`, brings its condition with it. Ayaz finds out by itself when it happens, and the host may not tell it. Then only the number has to be right.

### trigger.4

Several events may be joined with `or`. Each of them wakes the script.

```ayaz
script Example
   trigger
      door.knocked or bell.rang
   end trigger
   work
      cook.make_tea()
   end work
end script
```

```
0.0  > bell.rang
0.0  cook.make_tea()
0.0  [Example flawless]
1.0  > door.knocked
1.0  cook.make_tea()
1.0  [Example flawless]
```

Two events must not be joined with `and`, and an event and a question must not be joined with `or`. These are the same rules as in [wait until](wait.md#wait8).

```ayaz
script Example
   trigger
      door.knocked and bell.rang
   end trigger
   work
      door.open()
   end work
end script
```

```
error: Events come in one by one, so two of them are never there together. If both have to happen, wait for the second one in a line of its own in 'work': wait until bell.rang. If one of them is enough, write 'or'.
```

Even if somebody knocks and rings at the very same time, the host can only tell one after the other. So the first one wakes the script, and the script waits for the second one.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      wait until bell.rang
      door.open()
   end work
end script
```

```
0.0  > door.knocked
2.0  > bell.rang
2.0  door.open()
2.0  [Example flawless]
```

### trigger.5

The end of another script may wake a script. Behind the name of the script there must be a result, or several joined with `or`.

If scripts wake each other in this way for ever and no time passes, the engine stops them after 1000 times and says so.

```ayaz
script Welcome
   trigger
      door.knocked
   end trigger
   work
      door.open()
      wait short
      door.close()
   end work
end script

script SayGoodbye
   trigger
      Welcome flawless or flawed
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
2.0  door.close()
2.0  [Welcome flawless]
2.0  bell.ring()
2.0  [SayGoodbye flawless]
```

## When nothing happens

### trigger.6

A script runs once at a time. What would wake it while it runs is lost.

Here the tea takes two seconds. Whoever rings meanwhile is not heard, and gets no tea.

```ayaz
script Example
   trigger
      bell.rang
   end trigger
   work
      await cook.make_tea()
   end work
end script
```

```
0.0  > bell.rang
0.0  cook.make_tea()
1.0  > bell.rang
2.0  > cook.make_tea() is done
2.0  [Example flawless]
5.0  > bell.rang
5.0  cook.make_tea()
7.0  > cook.make_tea() is done
7.0  [Example flawless]
```

A ring is over in a moment, but an order stays until it is done. The host counts the orders, and the script goes on until none is left.

```ayaz
script Example
   trigger
      cook.open_orders() > 0
   end trigger
   work
      repeat until cook.open_orders() = 0
         await cook.make_tea()
      end repeat
   end work
end script
```

```
0.0  nobody knows: cook.open_orders() is not in the notebook. The host has to write it: a number.
0.0  > cook.open_orders() 1
0.0  cook.make_tea()
1.0  > cook.open_orders() 2
2.0  > cook.open_orders() 1
2.0  > cook.make_tea() is done
2.0  cook.make_tea()
4.0  > cook.open_orders() 0
4.0  > cook.make_tea() is done
4.0  [Example flawless]
```

### trigger.7

If the condition needs a number, or a yes or no, that the host has never told, the script sleeps on. It is not `failed`. The host is informed once.

```ayaz
script Example
   trigger
      bell.rang and guest_count > enough
   end trigger
   work
      cook.make_tea()
   end work
end script
```

```
0.0  > bell.rang
0.0  nobody knows: door.guests() is not in the notebook. The host has to write it: a number.
1.0  > door.guests() 3
2.0  > bell.rang
2.0  cook.make_tea()
2.0  [Example flawless]
```

### trigger.8

If the condition divides by something that may be zero, it must ask for that first, as in [if.9](if.md#if9).

```ayaz
script Example
   trigger
      share > enough
   end trigger
   work
      bell.ring()
   end work
end script
```

```
error: Here is divided by 'guest_count', and it can be zero. Ask that first, in this line: guest_count <> 0 and ...
```

```ayaz
script Example
   trigger
      guest_count > 0 and share > enough
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  nobody knows: door.guests() is not in the notebook. The host has to write it: a number.
0.0  > door.guests() 0
1.0  > door.guests() 3
1.0  bell.ring()
1.0  [Example flawless]
```

## Many scripts

### trigger.9

One event may wake many scripts. All of them look at the same moment before any of them does something, so it makes no difference which one stands first.

Here both of them find the door open. `CloseIt` closes it, and `ServeTea` makes tea all the same, because it has looked already.

```ayaz
script CloseIt
   trigger
      bell.rang and door.is_open()
   end trigger
   work
      door.close()
   end work
end script

script ServeTea
   trigger
      bell.rang and door.is_open()
   end trigger
   work
      cook.make_tea()
   end work
end script
```

```
0.0  > door.is_open()
1.0  > bell.rang
1.0  door.close()
1.0  [CloseIt flawless]
1.0  cook.make_tea()
1.0  [ServeTea flawless]
```

## Which one was it?

`pass` hands one of many over to the script. What stays so and what happens are written in two ways, because a measure can hold the one and not the other.

### trigger.10

`pass wolf from weak_wolf` listens to a [measure many](select.md#select11). Whoever comes to those whom it chooses wakes the script up, and `wolf` stands for him. While he stays among them, nothing happens; when he goes and comes back, the script wakes up again. It is the same as with a question, which wakes when it *becomes* true.

```ayaz
measure many Wolf weak_wolf
   select one
   from forest.wolf()
   where one.health() < weak
end measure

script Example
   trigger
      pass wolf from weak_wolf
   end trigger
   work
      wolf.howl()
   end work
end script
```

```
0.0  > Wolf.health() 50
0.0  > forest.wolf() has anna, ben
1.0  > ben.health() 10
1.0  ben.howl()
1.0  [Example (ben) flawless]
2.0  > ben.health() 5
3.0  > ben.health() 40
4.0  > ben.health() 10
4.0  ben.howl()
4.0  [Example (ben) flawless]
```

The measure says **who**, and the `trigger` listens. So nothing is chosen in a `trigger`, and an [each](each.md) can use the same measure.

### trigger.11

An event is over in a moment, so no measure can hold it. It stands behind `when`, and in front of that, whose they are.

```ayaz
script Mourn
   trigger
      pass wolf from forest.wolf() when wolf.died
   end trigger
   work
      wolf.lie_down()
   end work
end script
```

```
0.0  > forest.wolf() has anna, ben
1.0  > ben.died
1.0  ben.lie_down()
1.0  [Mourn (ben) flawless]
```

Behind `when` stands only what happens to that one: an event, or several with `or`. What stays so is chosen by a measure.

```ayaz
script Example
   trigger
      pass wolf from forest.wolf() when wolf.is_near()
   end trigger
   work
      wolf.howl()
   end work
end script
```

```
error: Behind 'when' stands only an event, such as wolf.died. What stays so is chosen by a 'measure many', and its name stands behind 'from'.
```

### trigger.12

Whoever is handed over is known in the whole script: in `work`, `output`, `finally` and `ensure`. The script runs for him.

```ayaz
script Mourn
   trigger
      pass wolf from forest.wolf() when wolf.died
   end trigger
   work
      wait short
   end work
   finally
      wolf.lie_down()
   end finally
end script
```

```
0.0  > forest.wolf() has anna, ben
1.0  > ben.died
3.0  ben.lie_down()
3.0  [Mourn (ben) flawless]
```

### trigger.13

It runs once for each of them. When two die, it runs for both of them at the same time. For one and the same wolf it runs once at a time.

Here `anna` is bitten once more while the script still runs for her, and that is passed by.

```ayaz
script Example
   trigger
      pass wolf from forest.wolf() when wolf.bitten
   end trigger
   work
      wait short
      wolf.howl()
   end work
end script
```

```
0.0  > forest.wolf() has anna, ben
1.0  > anna.bitten
2.0  > ben.bitten
2.5  > anna.bitten
3.0  anna.howl()
3.0  [Example (anna) flawless]
4.0  ben.howl()
4.0  [Example (ben) flawless]
5.0  > anna.bitten
7.0  anna.howl()
7.0  [Example (anna) flawless]
```

### trigger.14

Without `pass`, nobody is handed over. The script hears that it has happened to one of them, and runs for nobody in particular. So it runs once at a time, and what happens meanwhile is passed by.

```ayaz
script Example
   trigger
      wolf from forest.wolf() when wolf.died
   end trigger
   work
      bell.ring()
      wait short
   end work
end script
```

```
0.0  > forest.wolf() has anna, ben
1.0  > ben.died
1.0  bell.ring()
2.0  > anna.died
3.0  [Example flawless]
```

The name ends with the `trigger` then.

```ayaz
script Example
   trigger
      wolf from forest.wolf() when wolf.died
   end trigger
   work
      wolf.lie_down()
   end work
end script
```

```
error: 'wolf' has not been handed over, so nobody knows him here. In the 'trigger' write 'pass' in front of him.
```

And whoever is handed over has to be needed.

```ayaz
script Example
   trigger
      pass wolf from forest.wolf() when wolf.died
   end trigger
   work
      bell.ring()
   end work
end script
```

```
error: 'wolf' is handed over, and nobody needs him. Use him, or take 'pass' away.
```

Whether there is somebody at all among those whom a measure chooses needs no `pass` either. That is a `measure Bool` with [exist](select.md#select3).

### trigger.15

`from` has to be there. Whoever belongs to somebody else wakes nobody, though he is of the same type. Here `carl` is a wolf of the cave.

```ayaz
script Example
   trigger
      pass wolf from forest.wolf() when wolf.died
   end trigger
   work
      wolf.lie_down()
      cave.lock()
   end work
end script
```

```
0.0  > forest.wolf() has anna, ben
0.0  > cave.wolf() has carl
1.0  > carl.died
2.0  > ben.died
2.0  ben.lie_down()
2.0  cave.lock()
2.0  [Example (ben) flawless]
```

A type alone does not say whose they are. There may be wolves in every corner of a project.

```ayaz
script Example
   trigger
      Wolf wolf.died
   end trigger
   work
      wolf.lie_down()
   end work
end script
```

```
error: Say whose they are: pass wolf from castle.guard() when ... A type alone would mean every Wolf that there is, wherever he may be.
```

### trigger.16

A script that runs for somebody goes on, also when he is gone meanwhile. What the host has told about him is forgotten then, so whoever asks for it has `failed`.

```ayaz
script Example
   trigger
      pass wolf from forest.wolf() when wolf.died
   end trigger
   work
      wait short
      wolf.lie_down()
   end work
end script
```

```
0.0  > forest.wolf() has anna, ben
1.0  > ben.died
2.0  > forest.wolf() has anna
3.0  ben.lie_down()
3.0  [Example (ben) flawless]
```

### trigger.17

With an order and a `limit`, somebody else may be chosen without anything new about himself. Here `ben` becomes the strongest one at 2.0, and at 3.0 it is `anna` again, because `ben` has lost.

```ayaz
measure many Wolf strongest_wolf
   select one
   from forest.wolf()
   order one.health() descend
   limit 1
end measure

script Example
   trigger
      pass wolf from strongest_wolf
   end trigger
   work
      wolf.howl()
   end work
end script
```

```
0.0  > Wolf.health() 40
0.0  > forest.wolf() has anna, ben
0.0  anna.howl()
0.0  [Example (anna) flawless]
2.0  > ben.health() 60
2.0  ben.howl()
2.0  [Example (ben) flawless]
3.0  > ben.health() 30
3.0  anna.howl()
3.0  [Example (anna) flawless]
```

### trigger.18

The name is a new one. Whoever has a name already keeps it.

```ayaz
script Example
   trigger
      pass bell from forest.wolf() when bell.died
   end trigger
   work
      bell.ring()
   end work
end script
```

```
error: 'bell' is a name already. One name is one thing.
```

## Why it is so

- Whoever tells the host's news does not have to know who listens. A new script can listen to the same bell, and no line of the old ones changes.
- What *stays* so can be asked together: `door.is_open() and door.is_locked()`. What only *happens* cannot, because the first one is over when the second one comes.
- A question wakes only when it becomes true. Otherwise a door that stands open would ring the bell for ever.
- A script that could run twice at the same time would open a door and close it at once. So it runs once.
- A query stands in a measure, and nowhere else. A `trigger` that chose by itself would be a second way to write the same.
- A script to which somebody is handed over runs once for each. So there are never more of them than there are wolves, and each has somebody to whom it belongs.
- Whose they are has to be said. A script that listened to every wolf there is would also hear those of a module that somebody has brought in from outside.
