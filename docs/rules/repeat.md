# `repeat`

Does a block again and again: for ever, until something is so, or as often as a number says.

## Syntax

```
repeat
repeat until <condition>
repeat until <condition> within <time>
repeat until <condition> within <number>.turn
repeat until <condition> within <time> and <number>.turn
repeat <number>.turn
repeat <number>.turn within <time>
```

```
repeat
   ...
end repeat until <condition>
```

Behind `end repeat until` there may be the same limits as above. `repeat` is a block and ends with `end repeat`. One time through the block is a *round*. `turn` is the unit of the number, as `second` is the unit of a time.

## Where it is allowed

In `work`, and inside `if`, `repeat` and `on` within `work`. Not in `finally`; see [repeat.14](#repeat14).

## Declarations for the examples

```ayaz
type Door
   event knocked
   event slammed
   fun Bool is_open()
   fun Number weight()
   fun push()
   fun open()
end type

type Dice
   fun Number shows()
   fun roll()
end type

type Bell
   fun ring()
end type

def Door door
def Bell bell
def Dice dice

const Number push_count 3
const Number light 2
const Number lucky_side 6
const Number one_push 2
const Number half 0.5
const Time short 2.second
const Time long 5.second

measure Number below_zero from light - push_count
measure Number pushes from door.weight() / one_push
```

## Until something is so

### repeat.1

When the condition stands above, it is asked before every round. When it is true, the script continues below `end repeat`.

```ayaz
repeat until door.is_open()
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
3.0  > door.is_open()
4.0  bell.ring()
4.0  [Example flawless]
```

If it is true from the beginning, the block is not done at all. So a result that was worked out inside cannot be read below `end repeat`; see [output.6](output.md#output6).

```ayaz
repeat until door.is_open()
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > door.is_open()
0.0  > door.knocked
0.0  bell.ring()
0.0  [Example flawless]
```

### repeat.2

A round is always finished. If the condition becomes true in the middle, the rest of the round is still done.

If it is true only for a moment in the middle, and no longer when the round is over, the script does not notice.

```ayaz
repeat until door.is_open()
   wait short
   door.push()
end repeat
bell.ring()
```

```
0.0  > not door.is_open()
0.0  > door.knocked
1.0  > door.is_open()
1.5  > not door.is_open()
2.0  door.push()
3.0  > door.is_open()
4.0  door.push()
4.0  bell.ring()
4.0  [Example flawless]
```

### repeat.3

The condition must be a question or a comparison, or several of them joined. An event or the result of a script must not stand there.

```ayaz
repeat until door.slammed
   wait short
end repeat
```

```
error: An event is over in a moment, and 'repeat' looks only between two rounds. Ask a question here; it stays true.
```

To do something each time an event happens, wait for it inside the block.

```ayaz
repeat until door.is_open()
   wait until door.slammed
   bell.ring()
end repeat
```

```
0.0  > not door.is_open()
0.0  > door.knocked
1.0  > door.slammed
1.0  bell.ring()
2.0  > door.slammed
2.0  bell.ring()
2.5  > door.is_open()
3.0  > door.slammed
3.0  bell.ring()
3.0  [Example flawless]
```

### repeat.4

If the condition needs a number, or a yes or no, that the host has never told, it counts as not true, and the block is done again. The host is informed once.

```ayaz
repeat until door.weight() = light
   door.push()
   wait short
end repeat
```

```
0.0  > door.knocked
0.0  nobody knows: door.weight() is not in the notebook. The host has to write it: a number.
0.0  door.push()
2.0  door.push()
3.0  > door.weight() 2
4.0  [Example flawless]
```

## A number of times

### repeat.5

In front of `.turn` there must be the name of a number. The name may belong to a `const`, a `measure` or an `input`.

```ayaz
repeat push_count.turn
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
4.0  door.push()
6.0  bell.ring()
6.0  [Example flawless]
```

```ayaz
repeat 3.turn
   wait short
end repeat
```

```
error: No bare number here. Give it a name with a constant (const), and write: repeat push_count.turn
```

```ayaz
repeat push_count
   wait short
end repeat
```

```
error: How often is said with its unit: push_count.turn
```

```ayaz
repeat short.turn
   wait short
end repeat
```

```
error: 'short' is a time. How often stands here, 'push_count.turn'; how long it may take stands behind it, 'within short'.
```

### repeat.6

The number is read once, before the first round. A later change has no effect on this `repeat`.

```ayaz
repeat pushes.turn
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > door.weight() 4
0.0  > door.knocked
0.0  door.push()
1.0  > door.weight() 40
2.0  door.push()
4.0  bell.ring()
4.0  [Example flawless]
```

Zero is allowed. Then the block is not done at all.

```ayaz
repeat pushes.turn
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > door.weight() 0
0.0  > door.knocked
0.0  bell.ring()
0.0  [Example flawless]
```

### repeat.7

The number must be whole and must not be below zero. If a `const` breaks this rule, it is an error. If any other number does, the script is `failed`. Nothing is rounded.

```ayaz
repeat half.turn
   wait short
end repeat
```

```
error: 'half' is 0.5, and there is no part of a turn. It has to be a whole number.
```

```ayaz
repeat pushes.turn
   door.push()
   wait short
end repeat
```

```
0.0  > door.weight() 5
0.0  > door.knocked
0.0  [Example failed]
     repeat pushes.turn: 'pushes' is 2.5, and there is no part of a turn. It has to be a whole number.
```

```ayaz
repeat below_zero.turn
   door.push()
   wait short
end repeat
```

```
0.0  > door.knocked
0.0  [Example failed]
     repeat below_zero.turn: 'below_zero' is -1, and nobody can do something less often than never.
```

If the host has never told a number that is needed, the script is `failed` too. Here it differs from [repeat.4](#repeat4): a question can be asked again later, but nobody can begin without knowing how often.

```ayaz
repeat pushes.turn
   door.push()
   wait short
end repeat
```

```
0.0  > door.knocked
0.0  [Example failed]
     repeat pushes.turn: door.weight() is not in the notebook. The host has to write it: a number.
```

## A limit

### repeat.8

Behind the condition or the number there may be `within` and the name of a time. If the `repeat` is not over in this time, the script is `failed`.

The block is not left in the middle. The round is finished first, and only then is the script `failed`. The host is informed at the moment in which the time is over.

```ayaz
repeat until door.is_open() within long
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
4.0  door.push()
5.0  late: Example, wait short: the time is over, and I cannot leave this block. I am trying to.
6.0  [Example failed]
     repeat until door.is_open() within long: not so within 5 seconds
```

If the last round ends too late, the script is `failed` as well, even if all rounds were done.

```ayaz
repeat push_count.turn within long
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
4.0  door.push()
5.0  late: Example, wait short: the time is over, and I cannot leave this block. I am trying to.
6.0  [Example failed]
     repeat push_count.turn within long: all 3 turns, but not within 5 seconds
```

### repeat.9

If the block waits for something that never comes, the time limit does not free the script. The host is informed, and the script stays where it is.

```ayaz
repeat push_count.turn within long
   await door.push()
end repeat
```

```
0.0  > door.knocked
0.0  door.push()
1.0  > door.push() takes for ever
5.0  late: Example, await door.push(): the time is over, and I cannot leave this block. I am trying to.
```

Whoever wants to be sure gives the command inside a time limit of its own, or the whole script one in [ensure](ensure.md).

```ayaz
repeat push_count.turn within long
   await door.push() within short
end repeat
```

```
0.0  > door.knocked
0.0  door.push()
1.0  > door.push() takes for ever
2.0  [Example failed]
     await door.push() within short: not done within 2 seconds
```

### repeat.10

Behind `until` the limit may also be a number of turns. If the condition is not true after so many rounds, the script is `failed`. Then nothing below `end repeat` is done, so whoever reads the lines below knows that the condition was true.

```ayaz
repeat until door.is_open() within push_count.turn
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
4.0  door.push()
6.0  [Example failed]
     repeat until door.is_open() within push_count.turn: not so within 3 turns
```

The last round counts. Here the door opens in the third one.

```ayaz
repeat until door.is_open() within push_count.turn
   door.push()
   wait short
end repeat
bell.ring()
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
4.0  door.push()
5.0  > door.is_open()
6.0  bell.ring()
6.0  [Example flawless]
```

### repeat.11

A time and a number of turns may stand together, joined with `and`, in any order. The `repeat` must be over within both of them, so whichever is over first ends it.

Three rounds would take 6 seconds, but the time is over after 5.

```ayaz
repeat until door.is_open() within long and push_count.turn
   door.push()
   wait short
end repeat
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
4.0  door.push()
5.0  late: Example, wait short: the time is over, and I cannot leave this block. I am trying to.
6.0  [Example failed]
     repeat until door.is_open() within long and push_count.turn: not so within 5 seconds
```

```ayaz
repeat until door.is_open() within long or push_count.turn
   door.push()
   wait short
end repeat
```

```
error: Join them with 'and': it has to be over within both, so whichever is over first ends it.
```

## What is not allowed

### repeat.12

In the block there must be a `wait` or an `await`.

Without one, no time passes between two rounds. The script pushes and asks, pushes and asks, all in the same moment. The door has no time to open, and no other script gets its turn.

```ayaz
repeat until door.is_open()
   door.push()
end repeat
```

```
error: This would go round without a rest, and nobody else would ever get his turn. In 'repeat' stands a 'wait' or an 'await', on every way through it.
```

With an `if` there is more than one way through the block, and there must be a rest on each of them. Here the script rests when the door is heavy, but not when it is light.

```ayaz
repeat until door.is_open()
   if door.weight() > light then
      wait short
   end if
end repeat
```

```
error: This would go round without a rest, and nobody else would ever get his turn. In 'repeat' stands a 'wait' or an 'await', on every way through it.
```

Below `end if` the `wait` is on both ways.

```ayaz
repeat until door.is_open()
   if door.weight() > light then
      door.push()
   end if
   wait short
end repeat
```

```
0.0  > not door.is_open()
0.0  > door.weight() 5
0.0  > door.knocked
0.0  door.push()
2.0  door.push()
3.0  > door.is_open()
4.0  [Example flawless]
```

A `wait` inside an inner `repeat` is not enough. That block may be left out completely, see [repeat.1](#repeat1), and its `wait` with it.

```ayaz
repeat until door.is_open()
   repeat until door.weight() < light
      wait short
   end repeat
end repeat
```

```
error: This would go round without a rest, and nobody else would ever get his turn. In 'repeat' stands a 'wait' or an 'await', on every way through it.
```

### repeat.13

A `repeat` that goes on for ever or has an `until` must not do more than 1000 rounds in the same moment. Otherwise the script is `failed`. This happens when everything it waits for is over at once. As soon as time passes, it is counted anew, so a `repeat` with a real rest may go on for years.

A `repeat` with a number is not stopped. Whoever says how often gets as many. After 1000 rounds in the same moment it takes a breath, so that everybody else has a turn, and then it goes on where it was.

```ayaz
repeat until door.is_open()
   wait until not door.is_open()
end repeat
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  [Example failed]
     repeat until door.is_open(): it goes round and round without any time passing. Put a 'wait' with a time in it, or let the host do all of it with one command
```

### repeat.14

`repeat` must not stand in `finally`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   finally
      repeat push_count.turn
         door.push()
      end repeat
   end finally
end script
```

```
error: 'finally' does not wait, so nothing is repeated in it; it is done at once.
```

## For ever

### repeat.15

`repeat` alone goes on for ever. It ends only when its script ends: when the script that has started it as a [task](task.md) is over, when the time from [ensure](ensure.md) is over, or when something in it is `failed`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      task KeepRinging ringing
      wait long
      door.open()
   end work
end script

script KeepRinging
   work
      repeat
         bell.ring()
         wait short
      end repeat
   end work
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
2.0  bell.ring()
4.0  bell.ring()
5.0  door.open()
5.0  [KeepRinging flawless]
5.0  [Example flawless]
```

### repeat.16

Nothing may stand below a `repeat` that goes on for ever, because nobody ever comes there. What has to be done at the end stands in [finally](finally.md).

```ayaz
repeat
   bell.ring()
   wait short
end repeat
door.open()
```

```
error: Nobody ever comes here: the 'repeat' above goes on for ever. Say behind it how long, 'repeat until' and a question, or how often, repeat push_count.turn. What is done at the end stands in 'finally'.
```

### repeat.17

A `repeat` that goes on for ever must not have a `within`. How long the script may take stands in `ensure`. The rules about the rest, [repeat.12](#repeat12) and [repeat.13](#repeat13), hold here too.

```ayaz
repeat within long
   bell.ring()
   wait short
end repeat
```

```
error: A 'repeat' alone goes on for ever, so it cannot be over in time. How long the script may take stands in 'ensure'.
```

## Asked below

### repeat.18

The question may also stand below, behind `end repeat`. Then the block is done first, and the condition is asked after every round. The rule is simple: **it is asked where it stands.**

This is for a question about what the block itself has done. The dice still shows the six of the last game. Asked above, it is never rolled:

```ayaz
repeat until dice.shows() = lucky_side
   await dice.roll()
end repeat
bell.ring()
```

```
0.0  > dice.shows() 6
1.0  > door.knocked
1.0  bell.ring()
1.0  [Example flawless]
```

Asked below, it is rolled at least once:

```ayaz
repeat
   await dice.roll()
end repeat until dice.shows() = lucky_side
bell.ring()
```

```
0.0  > dice.shows() 6
1.0  > door.knocked
1.0  dice.roll()
2.0  > dice.shows() 3
2.0  > dice.roll() is done
2.0  dice.roll()
3.0  > dice.shows() 6
3.0  > dice.roll() is done
3.0  bell.ring()
3.0  [Example flawless]
```

### repeat.19

The limits from [repeat.8](#repeat8) to [repeat.11](#repeat11) hold below too, and they stand behind the condition.

```ayaz
repeat
   await dice.roll()
end repeat until dice.shows() = lucky_side within push_count.turn
bell.ring()
```

```
0.0  > dice.shows() 1
1.0  > door.knocked
1.0  dice.roll()
2.0  > dice.roll() is done
2.0  dice.roll()
3.0  > dice.roll() is done
3.0  dice.roll()
4.0  > dice.roll() is done
4.0  [Example failed]
     end repeat until dice.shows() = lucky_side within push_count.turn: not so within 3 turns
```

### repeat.20

A `repeat` is asked in one place only, above or below.

```ayaz
repeat until door.is_open()
   await dice.roll()
end repeat until dice.shows() = lucky_side
```

```
error: This 'repeat' asks above already. The question stands above, and is asked before the first round, or below, and is asked after it; not in both places.
```

```ayaz
repeat push_count.turn
   await dice.roll()
end repeat until dice.shows() = lucky_side
```

```
error: This 'repeat' says above already how often. Let 'repeat' stand alone there, and write here how often at most: within push_count.turn
```

## Why it is so

- `repeat 3.turn` is quicker to write, above all while one is only trying something out. But a script is written once and read often, and behind `3` nobody can read what is done three times. `push_count` says it. And whoever tries things out changes the number again and again: with a name it stands in one place, even when five scripts use it.
- There is no counter that a script could read. Which round it is, the host knows if it matters.
- There is no `break` and no `continue` today. What ends a `repeat` stands in its first line or in its last one, and never hidden in the middle. What a round leaves out stands in an `if`. And "ten times, and then give up" is a limit, so nobody can forget what happens when it was not enough. The whole story, and how to ask for them: [Why there is no `break`](../why-no-break.md).
- `repeat` alone is the shortest line for the simplest case: nothing is said about an end, so there is none.
- There is one word for all that goes round, and the place of the question says when it is asked. Other languages have a second word for it, and one has to learn which is which.
- A block that is left in the middle would leave things half done, and nobody could say which half.
- A round without a rest would stop the world: no other script would ever get its turn.
- Half a round does not exist. To make a whole one of it, somebody would have to guess in which direction.
