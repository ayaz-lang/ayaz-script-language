# `output`

Says what a script hands on to the script that has started it.

## Syntax

```
output
   <Type> <name> from <value>
   ...
end output
```

One line for each thing that is handed on: what it is, the name under which others read it, and behind `from` where its value comes from.

## Where it is allowed

In a script, below `work` and above `finally`.

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Bool is_open()
   fun Number guests()
   fun open()
   fun close()
end type

type Bell
   fun ring()
end type

def Door door
def Bell bell

const Number enough 2
const Time short 2.second

measure Number guest_count from door.guests()

script CallTheGuests
   work
      bell.ring()
      wait short
   end work
   output
      Number came from guest_count
   end output
end script
```

`door.guests()` is a number that the host tells: how many guests there are. `guest_count` is its name.

`CallTheGuests` rings the bell, gives the guests time to come in, and hands on how many there are.

## Handing on

### output.1

Whoever awaits the script reads what it has handed on: first the name that the script has here, then a dot, then the name from `output`.

```ayaz
await CallTheGuests calling
if calling.came > enough then
   door.close()
end if
```

```
0.0  > door.guests() 3
0.0  > door.knocked
0.0  bell.ring()
2.0  [CallTheGuests flawless]
2.0  door.close()
2.0  [Example flawless]
```

### output.2

The value is taken when `work` is over, before `finally`. It does not change any more. A measure goes on changing.

Here a fourth guest comes later. `calling.came` is still 3, and `guest_count` is 4.

```ayaz
await CallTheGuests calling
wait short
if guest_count > calling.came then
   bell.ring()
end if
```

```
0.0  > door.guests() 3
0.0  > door.knocked
0.0  bell.ring()
2.0  [CallTheGuests flawless]
3.0  > door.guests() 4
4.0  bell.ring()
4.0  [Example flawless]
```

### output.3

Behind `from` there must be a name: a `const`, a `measure`, an `input`, a thing, or what another script has handed on. No number, no question and no calculation may stand there.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await CallThemAll calling
      if calling.came > enough then
         door.close()
      end if
   end work
end script

script CallThemAll
   work
      bell.ring()
      wait short
   end work
   output
      Number came from 3
   end output
end script
```

```
error: No bare number here. Give it a name with a constant (const), and write that name behind 'from'.
```

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await CallThemAll calling
      if calling.came > enough then
         door.close()
      end if
   end work
end script

script CallThemAll
   work
      bell.ring()
      wait short
   end work
   output
      Number came from door.guests()
   end output
end script
```

```
error: No function (fun) here. Give it a name with 'measure'.
```

### output.4

The value must be what the line says that it is.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await CallThemAll calling
      if calling.came > enough then
         door.close()
      end if
   end work
end script

script CallThemAll
   work
      bell.ring()
      wait short
   end work
   output
      Number came from short
   end output
end script
```

```
error: 'came' is a Number, and 'short' is a Time.
```

### output.5

A thing may be handed on too. One can do with it whatever one can do with the thing itself.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await FindTheDoor finding
      finding.way_in.open()
   end work
end script

script FindTheDoor
   work
      wait short
   end work
   output
      Door way_in from door
   end output
end script
```

```
0.0  > door.knocked
2.0  [FindTheDoor flawless]
2.0  door.open()
2.0  [Example flawless]
```

## When there is nothing to read

### output.6

What a script hands on may be read only where it is sure that it has been awaited. Above `await` it is not there yet.

```ayaz
task CallTheGuests calling
if calling.came > enough then
   door.close()
end if
await calling
```

```
error: It is not sure that 'calling' has given anything here. Its output is there after 'await calling', and not when it failed.
```

Below `end if` and `end repeat` it is not sure, because maybe the block was not done. If the door is not open, nobody calls the guests here, so nobody can say how many came.

```ayaz
if door.is_open() then
   await CallTheGuests calling
end if
if calling.came > enough then
   door.close()
end if
```

```
error: It is not sure that 'calling' has given anything here. Its output is there after 'await calling', and not when it failed.
```

Inside the block it is sure.

```ayaz
if door.is_open() then
   await CallTheGuests calling
   if calling.came > enough then
      door.close()
   end if
end if
```

```
0.0  > door.is_open()
0.0  > door.guests() 3
0.0  > door.knocked
0.0  bell.ring()
2.0  [CallTheGuests flawless]
2.0  door.close()
2.0  [Example flawless]
```

### output.7

A script that is `failed` hands on nothing. Below an `on failed` the script goes on, so there it is not sure either.

```ayaz
await CallTheGuests calling
   on failed
      door.open()
   end on
if calling.came > enough then
   door.close()
end if
```

```
error: It is not sure that 'calling' has given anything here. Its output is there after 'await calling', and not when it failed.
```

A script that is `flawed` hands on everything.

```ayaz
await CallTheGuests calling
if calling.came > enough then
   door.close()
end if
```

```
0.0  > door.guests() 3
0.0  > door.knocked
0.0  bell.ring()
1.0  > bell.ring() is not done
2.0  [CallTheGuests flawed]
     bell.ring(): not done
2.0  door.close()
2.0  [Example flawed]
     await CallTheGuests calling: flawed
```

### output.8

If the value is a number that the host has never told, the script is `failed`.

```ayaz
await CallTheGuests calling
if calling.came > enough then
   door.close()
end if
```

```
0.0  > door.knocked
0.0  bell.ring()
2.0  [CallTheGuests failed]
     output: door.guests() is not in the notebook. The host has to write it: a number.
2.0  [Example failed]
     await CallTheGuests calling: failed
```

## Why it is so

- A `const` is known before anything runs, so its value stands right behind its name: `const Number enough 2`. A `measure` and what a script hands on are known only while everything runs, so the line says `from`.
- A script has no memory that others could look into. What it hands on stands in one place, and everything else is its own business.
- Two may start the same script. Each of them gives it a name, so each of them knows whose result it reads.
- In most languages one can ask for a result that was never worked out, and gets something empty. It goes well until the day on which the door is closed. Here the file says so before anything starts.
