# `if`, `then`, `else`

Asks a question once, and does one block or another.

## Syntax

```
if <condition> then
   ...
else if <condition> then
   ...
else
   ...
end if
```

`else if` may stand there as often as needed, or not at all. `else` may stand there once, as the last one. All of it is one block with one `end if`.

## Where it is allowed

In `work` and `finally`, and inside `if`, `repeat` and `on`.

## Declarations for the examples

```ayaz
type Door
   event knocked
   event slammed
   fun Bool is_open()
   fun Bool is_locked()
   fun Number weight()
   fun Number guests()
   fun open()
   fun close()
   fun unlock()
end type

type Bell
   event rang
   fun ring()
end type

def Door door
def Bell bell

const Number light 2
const Number all_apples 12
const Number enough 2
const Time short 2.second

measure Number guest_count from door.guests()
measure Number share from all_apples / guest_count
```

## Which block is done

### if.1

If the condition is true, the block below it is done. If not, it is left out. The script continues below `end if`.

Here the door is locked:

```ayaz
if door.is_locked() then
   door.unlock()
end if
door.open()
```

```
0.0  > door.is_locked()
0.0  > door.knocked
0.0  door.unlock()
0.0  door.open()
0.0  [Example flawless]
```

The same script, and the door is not locked:

```ayaz
if door.is_locked() then
   door.unlock()
end if
door.open()
```

```
0.0  > not door.is_locked()
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

### if.2

If the condition is not true, the block below `else` is done.

```ayaz
if door.is_open() then
   door.close()
else
   door.open()
end if
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

### if.3

With `else if` the conditions are asked from top to bottom. The first one that is true decides, and the others are not asked any more. One block is done at most.

```ayaz
if door.is_open() then
   bell.ring()
else if door.is_locked() then
   door.unlock()
else
   door.open()
end if
```

```
0.0  > door.is_open()
0.0  > door.is_locked()
0.0  > door.knocked
0.0  bell.ring()
0.0  [Example flawless]
```

### if.4

The condition is asked once, when the script reaches the line. What changes later has no effect: a block that was begun is finished, and one that was left out is not made up for.

```ayaz
if door.is_open() then
   wait short
   door.close()
end if
bell.ring()
```

```
0.0  > door.is_open()
0.0  > door.knocked
1.0  > not door.is_open()
2.0  door.close()
2.0  bell.ring()
2.0  [Example flawless]
```

To wait until something becomes true, use [wait until](wait.md).

A result that was worked out inside the block cannot be read below `end if`; see [output.6](output.md#output6).

## The condition

### if.5

The condition must be a question or a comparison, or several of them joined with `and`, `or`, `xor` and `not`. An event or the result of a script must not stand there.

```ayaz
if door.slammed then
   bell.ring()
end if
```

```
error: An event is over in a moment; 'if' asks a question.
```

```ayaz
if door.weight() > light and not door.is_locked() then
   door.open()
end if
```

```
0.0  > not door.is_locked()
0.0  > door.weight() 5
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

### if.6

If the condition needs a number that the host has never told, the script is `failed`. Neither block is done, not even the one below `else`.

```ayaz
if door.weight() > light then
   bell.ring()
else
   door.open()
end if
```

```
0.0  > door.knocked
0.0  [Example failed]
     if door.weight() > light then: door.weight() is not in the notebook. The host has to write it: a number.
```

Here `if` differs from [wait until](wait.md#wait7). That one can go on waiting; `if` has to decide now, and nobody knows in which direction.

### if.7

It is the same with yes and no. As long as the host has said neither, there is no answer, and nobody makes one up.

```ayaz
if not door.is_open() then
   door.open()
end if
```

```
0.0  > door.knocked
0.0  [Example failed]
     if not door.is_open() then: door.is_open() is not in the notebook. The host has to write it: yes or no.
```

When the host has said that it is not so, everybody knows:

```ayaz
if not door.is_open() then
   door.open()
end if
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

For many things of one type the host can say it in one line; see [fun.9](fun.md#fun9).

### if.8

`and` stops at the first no, `or` at the first yes. What stands behind it is not asked any more, so it does no harm that its answer was never told.

```ayaz
if door.is_locked() and door.weight() > light then
   bell.ring()
else
   door.open()
end if
```

```
0.0  > not door.is_locked()
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

### if.9

If the condition divides by something that may be zero, it must ask for that first.

The division may stand in a measure. At the top of this page stands `measure Number share from all_apples / guest_count`: how many apples each guest gets. Without a guest there is no answer.

```ayaz
if share > enough then
   bell.ring()
end if
```

```
error: Here is divided by 'guest_count', and it can be zero. Ask that first, in this line: guest_count <> 0 and ...
```

Now the script asks first whether there are any guests. There are none, so `and` stops there, and nothing is divided.

```ayaz
if guest_count > 0 and share > enough then
   bell.ring()
else
   door.open()
end if
```

```
0.0  > door.guests() 0
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

With three guests each of them gets four apples.

```ayaz
if guest_count > 0 and share > enough then
   bell.ring()
else
   door.open()
end if
```

```
0.0  > door.guests() 3
0.0  > door.knocked
0.0  bell.ring()
0.0  [Example flawless]
```

## How it is written

### if.10

Behind every condition there must be `then`, on the same line. Behind `else` alone there must be none.

```ayaz
if door.is_open()
   door.close()
end if
```

```
error: Behind the question stands 'then', not the end of the line.
```

```ayaz
if door.is_open() then
   door.close()
else then
   door.open()
end if
```

```
error: Behind 'else' stands no 'then'; it asks nothing.
```

### if.11

A block must not be empty. Here the script would do nothing when the door is open.

```ayaz
if door.is_open() then
else
   door.open()
end if
```

```
error: Nothing is done here when it is so. Write: if not door.is_open() then, without 'else'.
```

With `not` it does the same, and one block is enough.

```ayaz
if not door.is_open() then
   door.open()
end if
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

### if.12

`if` may stand in `finally`. As everywhere in `finally`, there is no `wait` and no `await` in it.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   finally
      if door.is_open() then
         door.close()
      end if
   end finally
end script
```

```
0.0  > door.is_open()
0.0  > door.knocked
0.0  door.open()
0.0  door.close()
0.0  [Example flawless]
```

## Why it is so

- `then` shows where a long question ends, and with it a line reads like a sentence.
- A number that was never told is not zero. If `if` took it for one, a door of unknown weight would be a light door, and nobody would ever find out why.
- To take silence for a no would be the same mistake. Whoever forgot to tell it would always get a no, and would believe that he had told it.
- Two blocks below one question are enough. Whoever needs to choose between many writes `else if`, and sees in which order it is asked.
