# `wait`

Stops the script at this line until a time is over or something has happened. Other scripts continue.

## Syntax

```
wait <time>
wait until <condition>
```

The condition is a question, a comparison, an event or the result of a script, or several of them joined. It stands on the same line, as it does behind `if`. `wait` is no block and has no `end`.

## Where it is allowed

In `work`, and inside `if`, `repeat` and `on` within `work`. Not in `finally`; see [wait.10](#wait10).

## Declarations for the examples

```ayaz
type Door
   event knocked
   event slammed
   fun Bool is_open()
   fun Number crack()
   fun Time patience()
   fun open()
   fun close()
end type

type Bell
   event rang
   fun ring()
end type

def Door door
def Door back_door
def Bell bell

const Number wide 2
const Time short 2.second
const Time long 5.second

measure Time how_long from door.patience()
measure Time below_zero from short - long
measure Time nothing from short - short
```

## Waiting for a time

### wait.1

Behind `wait` there must be the name of a time. The name may belong to a `const`, a `measure` or an `input`.

```ayaz
wait short
door.open()
```

```
0.0  > door.knocked
2.0  door.open()
2.0  [Example flawless]
```

```ayaz
wait 5
```

```
error: No bare number here. Give it a name with a constant (const).
```

```ayaz
wait wide
```

```
error: 'wide' is a number. Here stands how long, and that is a time, such as: const Time short_rest 3.second
```

### wait.2

The script continues when the time is over. Other scripts may run while it waits.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      wait long
      door.open()
   end work
end script

script Other
   trigger
      bell.rang
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
1.0  > bell.rang
1.0  bell.ring()
1.0  [Other flawless]
5.0  door.open()
5.0  [Example flawless]
```

### wait.3

The time is read once, when the script reaches the line. A later change has no effect on this `wait`.

```ayaz
wait how_long
door.open()
```

```
0.0  > door.patience() 3
0.0  > door.knocked
1.0  > door.patience() 60
3.0  door.open()
3.0  [Example flawless]
```

### wait.4

If the host has never told the time, the script is `failed`.

```ayaz
wait how_long
door.open()
```

```
0.0  > door.knocked
0.0  [Example failed]
     wait how_long: door.patience() is not in the notebook. The host has to write it: a time.
```

### wait.5

The time must not be below zero. If it is, the script is `failed`.

```ayaz
wait below_zero
door.open()
```

```
0.0  > door.knocked
0.0  [Example failed]
     wait below_zero: below_zero is below zero, -3 seconds
```

Zero is allowed. The script continues at once.

```ayaz
wait nothing
door.open()
```

```
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

## Waiting for a question or a comparison

### wait.6

If the condition is already true, the script continues at once.

```ayaz
wait until door.is_open()
door.close()
```

```
0.0  > door.is_open()
0.0  > door.knocked
0.0  door.close()
0.0  [Example flawless]
```

If it is not, the script continues in the moment in which the condition becomes true. The condition may be joined with `and`, `or`, `xor` and `not`.

```ayaz
wait until door.is_open() and door.crack() > wide
door.close()
```

```
0.0  > not door.is_open()
0.0  > door.crack() 1
0.0  > door.knocked
1.0  > door.is_open()
4.0  > door.crack() 3
4.0  door.close()
4.0  [Example flawless]
```

### wait.7

If the condition needs a number, or a yes or no, that the host has never told, the script keeps waiting. It is not `failed`. The host is informed once.

```ayaz
wait until door.crack() > wide
door.close()
```

```
0.0  > door.knocked
0.0  nobody knows: door.crack() is not in the notebook. The host has to write it: a number.
3.0  > door.crack() 3
3.0  door.close()
3.0  [Example flawless]
```

## Waiting for an event or a result

### wait.8

The script continues when the event happens. An event that happened before the script reached the line does not count.

```ayaz
wait until door.slammed
door.open()
```

```
0.0  > door.slammed
1.0  > door.knocked
4.0  > door.slammed
4.0  door.open()
4.0  [Example flawless]
```

Several events may be joined with `or`. The script continues when the first of them happens.

```ayaz
wait until door.slammed or back_door.slammed
door.open()
```

```
0.0  > door.knocked
4.0  > back_door.slammed
4.0  door.open()
4.0  [Example flawless]
```

An event may be joined with questions and comparisons by `and`. They must be true in the moment in which the event happens. If they are not, the script keeps waiting.

```ayaz
wait until door.slammed and back_door.is_open()
door.open()
```

```
0.0  > not back_door.is_open()
0.0  > door.knocked
1.0  > door.slammed
2.0  > back_door.is_open()
3.0  > door.slammed
3.0  door.open()
3.0  [Example flawless]
```

Two events must not be joined with `and`.

```ayaz
wait until door.slammed and back_door.slammed
```

```
error: Events come in one by one, so two of them are never there together. If both have to happen, wait for the second one in a line of its own in 'work': wait until back_door.slammed. If one of them is enough, write 'or'.
```

An event and a question must not be joined with `or`.

```ayaz
wait until door.slammed or door.is_open()
```

```
error: 'or' joins events with events and questions with questions, not one with the other.
```

These are the same rules as in `trigger`.

### wait.9

The end of another script counts as an event. Behind the name of the script there must be a result, or several joined with `or`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      wait until Other flawless or flawed
      door.open()
   end work
end script

script Other
   trigger
      bell.rang
   end trigger
   work
      wait short
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
1.0  > bell.rang
3.0  bell.ring()
3.0  [Other flawless]
3.0  door.open()
3.0  [Example flawless]
```

## Limits

### wait.10

`wait` must not stand in `finally`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   finally
      wait short
   end finally
end script
```

```
error: 'finally' does not wait; it is done at once.
```

### wait.11

`wait until` has no time limit. If the condition never becomes true, the script never ends, unless scripts wait for each other in a ring; see [wait.12](#wait12). `within` must not stand behind it.

```ayaz
wait until door.is_open()
door.close()
```

```
0.0  > not door.is_open()
0.0  > door.knocked
```

```ayaz
wait until door.is_open() within short
```

```
error: The line ends here; 'within' is too much.
```

### wait.12

Scripts may wait for each other in a ring, so that none of them could ever go on. The script that closes the ring is `failed` at once, and says who waits for whom.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      wait until Other flawless
      door.open()
   end work
end script

script Other
   trigger
      door.knocked
   end trigger
   work
      wait until Example flawless
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
0.0  [Other failed]
     wait until Example flawless: Other waits for Example, and Example waits for Other. None of them could ever go on.
```

`Example` is no longer in a ring. It waits for the next time that `Other` ends `flawless`.

If something else can still move one of them, it is no ring: an event of the host, a time limit in [ensure](ensure.md), or a script without a `trigger`, which somebody may start again.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      wait until Other flawless
      door.open()
   end work
   ensure
      within long
   end ensure
end script

script Other
   trigger
      door.knocked
   end trigger
   work
      wait until Example flawless
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
5.0  [Example failed]
     within long: not over after 5 seconds. Still open: wait until Other flawless
```

## Why it is so

- A time has a name, because `5` does not say what it is for.
- A time below zero is always a slip somewhere else, such as two times taken away the wrong way round. If the script went on as if nothing were wrong, nobody would find it.
- `finally` cleans up. If it could wait, a script that has ended would still not be over.
- An event is over in the moment in which it happens. They come in one by one, so `and` between two events would wait for ever.
- Two that wait for each other cannot know it: each of them only sees that the other is not ready yet. The engine sees both, so it says so.
