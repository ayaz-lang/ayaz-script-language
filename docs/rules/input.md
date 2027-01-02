# `input`

Says what a script needs from the script that starts it. So one script can be used for many things.

## Syntax

```
input
   <Type> <name>
   <Type> <name> else <value>
   ...
end input
```

One line for each thing: what it is, and the name that it has inside this script. Behind `else` stands what it is when nothing is given.

## Where it is allowed

In a script, above `work`. A script with a `trigger` has no `input`; see [input.8](#input8).

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Time patience()
   fun open()
   fun close()
end type

type Bell
   fun ring()
end type

def Door door
def Door back_door
def Bell bell

const Number two_guests 2
const Time short 2.second
const Time long 5.second

measure Time waiting_time from door.patience()

script LetThemIn
   input
      Door way_in
      Time how_long else short
   end input
   work
      way_in.open()
      wait how_long
      way_in.close()
   end work
end script
```

`LetThemIn` opens a door, waits, and closes it again. Which door, and how long, says whoever starts it.

## Giving

### input.1

What is given stands in parentheses behind the name of the script. Each one is said by its name from `input`, then `:` and what it is this time.

```ayaz
await LetThemIn front(way_in: door, how_long: long)
await LetThemIn back(way_in: back_door, how_long: short)
```

```
0.0  > door.knocked
0.0  door.open()
5.0  door.close()
5.0  [LetThemIn flawless]
5.0  back_door.open()
7.0  back_door.close()
7.0  [LetThemIn flawless]
7.0  [Example flawless]
```

The order does not matter. The name does, and it is always written, also when there is only one. Only a command, such as `door.strike(loud)`, takes what it is given without names.

```ayaz
await LetThemIn front(how_long: long, way_in: door)
```

```
0.0  > door.knocked
0.0  door.open()
5.0  door.close()
5.0  [LetThemIn flawless]
5.0  [Example flawless]
```

```ayaz
await LetThemIn front(door)
```

```
error: Say what it is, by the name from the 'input' of 'LetThemIn': way_in: door
```

### input.2

What has no `else` must be given.

```ayaz
await LetThemIn front
```

```
error: 'LetThemIn' needs 'way_in': front(way_in: ...).
```

### input.3

What has an `else` may be left out. Then it is what stands behind `else`.

```ayaz
await LetThemIn front(way_in: door)
```

```
0.0  > door.knocked
0.0  door.open()
2.0  door.close()
2.0  [LetThemIn flawless]
2.0  [Example flawless]
```

It does not matter where such a line stands in `input`, because everything is given by its name.

### input.4

What is given must be what the line in `input` says.

```ayaz
await LetThemIn front(way_in: bell)
```

```
error: 'way_in' is a Door, and 'bell' is a Bell.
```

```ayaz
await LetThemIn front(way_in: door, how_long: two_guests)
```

```
error: 'how_long' is a Time, and 'two_guests' is a Number.
```

### input.5

Only names are given: a `const`, a `measure`, a thing, an `input` of this script, or what another script has handed on. No number, no question and no calculation may stand in the parentheses.

```ayaz
await LetThemIn front(way_in: door, how_long: 5)
```

```
error: No bare number here. Give it a name with a constant (const), and write that name behind 'how_long:'.
```

```ayaz
await LetThemIn front(way_in: door, how_long: door.patience())
```

```
error: No function (fun) here. Give it a name with 'measure'.
```

## What the script sees

### input.6

A number or a time is taken when the script starts. It does not change any more, even if the measure that it came from goes on changing.

Here the host says 5 seconds at the start. That it says 60 later changes nothing.

```ayaz
await LetThemIn front(way_in: door, how_long: waiting_time)
```

```
0.0  > door.patience() 5
0.0  > door.knocked
0.0  door.open()
1.0  > door.patience() 60
5.0  door.close()
5.0  [LetThemIn flawless]
5.0  [Example flawless]
```

If the number was never told, the script that gives it is `failed`, and the other one does not start.

```ayaz
await LetThemIn front(way_in: door, how_long: waiting_time)
```

```
0.0  > door.knocked
0.0  [Example failed]
     await LetThemIn front(way_in: door, how_long: waiting_time): door.patience() is not in the notebook. The host has to write it: a time.
```

### input.7

A thing is not copied. The script speaks with the very thing that was given, so its questions are answered as they are now.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await WaitForPatience waiting(way_in: door)
   end work
end script

script WaitForPatience
   input
      Door way_in
   end input
   work
      wait until way_in.patience() > short
      way_in.close()
   end work
end script
```

```
0.0  > door.patience() 1
0.0  > door.knocked
3.0  > door.patience() 9
3.0  door.close()
3.0  [WaitForPatience flawless]
3.0  [Example flawless]
```

## Limits

### input.8

A script with a `trigger` must not have an `input`. It wakes up by itself, so nobody is there to give it anything.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   input
      Door way_in
   end input
   work
      way_in.open()
   end work
end script
```

```
error: A script that wakes up by itself has no 'input'; nobody is there to give it.
```

### input.9

The script must use what it asks for.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await LetSomeoneIn front(way_in: door, signal: bell)
   end work
end script

script LetSomeoneIn
   input
      Door way_in
      Bell signal
   end input
   work
      way_in.open()
   end work
end script
```

```
error: 'signal' is never used. Use it, or take this line away.
```

## Why it is so

- Whoever reads the line that starts a script sees what it gets. Whoever reads the script sees what it needs. Nothing comes in by a side door.
- `front(door, long)` would be shorter, and nobody could read what is long. With the names one reads it without looking up the script, and may leave out whatever has an `else`.
- `else` says the same as below an `if`: otherwise this. In many languages a value that was left out is simply empty. Here it always has a name.
- A number is a photograph, so nobody can move the goal while the script runs. A thing is no number: a door that is closed meanwhile is closed for everybody.
