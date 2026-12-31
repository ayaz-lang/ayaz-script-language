# `each`

Does all of it once for each of many things, one after the other.

## Syntax

```
each <name> from <many>
   ...
end each
```

| Line | Meaning |
|---|---|
| `each wolf from forest.wolf()` | all that this question gives |
| `each wolf from strongest_wolf` | those that a [measure many](select.md#select11) has chosen |

`each` is for things, and [repeat](repeat.md) is for an action.

## Where it is allowed

In the `work` of a script, in `finally`, and in every block that stands in there.

## Declarations for the examples

```ayaz
type Door
   event knocked
end type

type Wolf
   fun Bool is_near()
   fun Number health()
   fun howl()
   fun go_home()
end type

type Forest
   fun many Wolf wolf()
end type

def Door door
def Forest forest

const Time short 2.second
```

## One after the other

### each.1

What stands inside is done once for each of them, in the order in which the host has named them. Without a `wait` or an `await` inside, all of it is done in the same moment.

```ayaz
each wolf from forest.wolf()
   wolf.howl()
end each
```

```
0.0  > forest.wolf() has anna, ben, carl
1.0  > door.knocked
1.0  anna.howl()
1.0  ben.howl()
1.0  carl.howl()
1.0  [Example flawless]
```

### each.2

With a `wait` or an `await` inside, the next one has his turn only when the one before him is done.

```ayaz
each wolf from forest.wolf()
   await wolf.go_home()
   wait short
end each
```

```
0.0  > forest.wolf() has anna, ben
1.0  > door.knocked
1.0  anna.go_home()
4.0  > anna.go_home() is done
6.0  ben.go_home()
7.0  > ben.go_home() is done
9.0  [Example flawless]
```

What everybody shall do at the same time, each at his own pace, gets a script of its own for each of them: with a [trigger that hands one of them over](trigger.md#trigger10).

### each.3

Who is there is looked at once, at the beginning. Whoever comes later is not among them, and whoever has gone meanwhile is passed over. So an `each` always comes to its end.

Here `carl` comes at 1.0, and `ben` goes.

```ayaz
each wolf from forest.wolf()
   wolf.howl()
   wait short
end each
```

```
0.0  > forest.wolf() has anna, ben, dora
0.0  > door.knocked
0.0  anna.howl()
1.0  > forest.wolf() has anna, dora, carl
2.0  dora.howl()
4.0  [Example flawless]
```

### each.4

When there is nobody, nothing is done, and the script goes on.

```ayaz
each wolf from forest.wolf()
   wolf.howl()
end each
```

```
0.0  > door.knocked
0.0  [Example flawless]
```

### each.5

Everything is allowed inside that is allowed in `work`, except [task](#each8). An `if` leaves somebody out.

```ayaz
each wolf from forest.wolf()
   if wolf.is_near() then
      wolf.go_home()
   end if
end each
```

```
0.0  > forest.wolf() has anna, ben, carl
0.0  > not Wolf.is_near()
0.0  > ben.is_near()
1.0  > door.knocked
1.0  ben.go_home()
1.0  [Example flawless]
```

### each.6

When something fails for one of them, the script has `failed`, as everywhere, and the others have no turn any more.

```ayaz
each wolf from forest.wolf()
   await wolf.go_home()
end each
```

```
0.0  > forest.wolf() has anna, ben
1.0  > door.knocked
1.0  anna.go_home()
2.0  > anna.go_home() is not done
2.0  [Example failed]
     await wolf.go_home(): not done
```

Whoever wants to go on all the same gives one of them a script of his own, and says what is done when it fails: [on failed](on.md).

### each.7

In `finally` it is allowed too, as long as nothing in it waits.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      wait short
   end work
   finally
      each wolf from forest.wolf()
         wolf.go_home()
      end each
   end finally
end script
```

```
0.0  > forest.wolf() has anna, ben
1.0  > door.knocked
3.0  anna.go_home()
3.0  ben.go_home()
3.0  [Example flawless]
```

## What is not allowed

### each.8

No `task` starts inside. All of them would have the same name.

```ayaz
script Follow
   input
      Wolf who
   end input
   work
      who.howl()
   end work
end script

script Example
   trigger
      door.knocked
   end trigger
   work
      each wolf from forest.wolf()
         task Follow following(who: wolf)
      end each
   end work
end script
```

```
error: Here one would start for each of them, and all of them would have the same name. What goes on beside, once for each, wakes up by itself: a script with a 'trigger' that hands one of them over.
```

### each.9

A `repeat` for ever must not stand in it. The others would never have their turn.

```ayaz
each wolf from forest.wolf()
   repeat
      wolf.howl()
      wait short
   end repeat
end each
```

```
error: Only the first of them would ever get his turn, because the 'repeat' in this 'each' goes on for ever.
```

### each.10

`each` goes through things, and not through numbers.

```ayaz
each count from 1 to 3
   wait short
end each
```

```
error: 'each' goes through things, and not through numbers. How often something is done says 'repeat': repeat push_count.turn
```

## The name

### each.11

The name stands for the one whose turn it is, and only between `each` and its `end`. Below it nobody knows the name any more, and the next `each` may use it again.

```ayaz
each wolf from forest.wolf()
   wolf.howl()
end each
wolf.go_home()
```

```
error: I do not know 'wolf'.
```

### each.12

It is a new name. Whoever has a name already keeps it.

```ayaz
each forest from forest.wolf()
   forest.howl()
end each
```

```
error: 'forest' is a name already. One name is one thing.
```

## Why it is so

- `from` says where they come from, as in a query. One word has one job.
- There is no counter and no place number. A story says "each wolf", and not "wolf number three".
- Who is there is looked at once. Otherwise a wolf that brings another one would keep the script busy for ever.
- What somebody is, and which of them are meant, says a [measure](select.md#select11). What is done with them says the script. So both can be read alone.
