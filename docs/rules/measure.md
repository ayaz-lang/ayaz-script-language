# `measure`

Gives a name to a value that is always up to date.

## Syntax

```
measure <Type> <name> from <question>
measure <Type> <name> from <calculation>
```

The type is `Number`, `Time` or `Bool`.
What needs more than one line is a query; see [select](select.md). A query may also give [the things themselves](select.md#select11): `measure many Wolf strongest_wolf`.

A calculation knows `+`, `-`, `*`, `/`, `min(a, b)`, `max(a, b)` and `mod(a, b)`.

## Where it is allowed

At the edge of a file, outside of everything else.

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Number guests()
   fun open()
   fun close()
end type

type Kitchen
   event opened
   fun Number cakes()
   fun Number price()
   fun lay_out(Number how_many)
end type

def Door door
def Kitchen kitchen

const Number seats 6
const Number for_the_cook 1
const Number enough 2

measure Number guest_count from door.guests()
measure Number free_seats from seats - guest_count
measure Number for_guests from kitchen.cakes() - for_the_cook
measure Number cakes_each from kitchen.cakes() / guest_count

measure Number cake_count from kitchen.cakes()
measure Number cakes_left from mod(cake_count, guest_count)
measure Number even_share from (cake_count - cakes_left) / guest_count
```

## Where the value comes from

### measure.1

Behind `from` stands a question of the host that is answered with a number or a time. When the host tells a new number, the measure has it at once.

```ayaz
script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(guest_count)
   end work
end script
```

```
0.0  > door.guests() 4
1.0  > kitchen.opened
1.0  kitchen.lay_out(4)
1.0  [Example flawless]
2.0  > door.guests() 5
3.0  > kitchen.opened
3.0  kitchen.lay_out(5)
3.0  [Example flawless]
```

### measure.2

Behind `from` may also stand a calculation, with other measures, a `const` or questions in it. It is always worked out anew.

```ayaz
script Example
   trigger
      door.knocked and free_seats > 0
   end trigger
   work
      door.open()
   end work
end script
```

```
0.0  > door.guests() 5
1.0  > door.knocked
1.0  door.open()
1.0  [Example flawless]
2.0  > door.guests() 6
3.0  > door.knocked
```

### measure.3

Without `from` it is an error, because a measure has no value of its own.

```ayaz
type Door
   fun Number guests()
end type

type Kitchen
   event opened
   fun lay_out(Number how_many)
end type

def Door door
def Kitchen kitchen

measure Number guest_count door.guests()

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(guest_count)
   end work
end script
```

```
error: Behind the name stands 'from': measure Number guest_count from door.guests()
```

### measure.4

As long as the host has not told a number, the measure has none either. It is not zero. A script that needs it is `failed`.

```ayaz
script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(guest_count)
   end work
end script
```

```
0.0  > kitchen.opened
0.0  [Example failed]
     kitchen.lay_out(guest_count): door.guests() is not in the notebook. The host has to write it: a number.
```

### measure.5

A measure that nobody uses is an error.

```ayaz
const Number seats 6
const Number for_the_cook 1

measure Number for_guests from seats - for_the_cook
```

```
error: 'for_guests' is never used. Use it, or take this line away.
```

## Calculating

### measure.6

Two different signs must not stand side by side without parentheses. So nobody has to know which one goes first.

```ayaz
const Number seats 6
const Number tables 3
const Number for_the_cook 1

measure Number all_seats from seats * tables - for_the_cook
```

```
error: '*' and '-' stand here together. Which one goes first? Say it with parentheses.
```

### measure.7

A calculation must stand in a measure, not in a script. There it has a name that says what comes out.

```ayaz
script Example
   trigger
      kitchen.opened
   end trigger
   work
      if kitchen.cakes() - for_the_cook > enough then
         door.open()
      end if
   end work
end script
```

```
error: No calculation here. Give it a name with 'measure'.
```



```ayaz
script Example
   trigger
      kitchen.opened
   end trigger
   work
      if for_guests > enough then
         door.open()
      end if
   end work
end script
```

```
0.0  > kitchen.cakes() 5
0.0  > kitchen.opened
0.0  door.open()
0.0  [Example flawless]
```

### measure.8

Dividing by zero has no answer. In a condition one must ask for it first, as in [if.9](if.md#if9). In a command it makes the script `failed`.

```ayaz
script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(cakes_each)
   end work
end script
```

```
0.0  > kitchen.cakes() 12
0.0  > door.guests() 4
1.0  > kitchen.opened
1.0  kitchen.lay_out(3)
1.0  [Example flawless]
2.0  > door.guests() 0
3.0  > kitchen.opened
3.0  [Example failed]
     kitchen.lay_out(cakes_each): divided by 'guest_count', which is zero
```

## What it is

### measure.9

A measure says what it is, as a `const`, a `def` and a `fun` do. If something else comes out, it is an error. A `Bool` comes only from a query with `exist`; see [select](select.md).

```ayaz
const Number seats 6
const Number tables 3

measure all_seats from seats * tables
```

```
error: Say first what it is, a Number, a Time or a Bool: measure Number all_seats
```

```ayaz
const Number seats 6
const Number tables 3

measure Bool all_seats from seats * tables
```

```
error: This gives a Number, not a Bool: measure Number all_seats
```

## What is left over

### measure.10

`mod(a, b)` says what is left over when `b` is taken out of `a` as often as it fits. So one can share something without losing a piece. Ten cakes for three guests: three for each, and one is left.

```ayaz
script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(even_share)
      kitchen.lay_out(cakes_left)
   end work
end script
```

```
0.0  > kitchen.cakes() 10
0.0  > door.guests() 3
1.0  > kitchen.opened
1.0  kitchen.lay_out(3)
1.0  kitchen.lay_out(1)
1.0  [Example flawless]
2.0  > kitchen.cakes() 12
3.0  > kitchen.opened
3.0  kitchen.lay_out(4)
3.0  kitchen.lay_out(0)
3.0  [Example flawless]
```

Nothing is rounded here. First the one cake is taken away, and nine cakes can be shared by three. Whoever counts finds all ten again.

### measure.11

What `mod` gives lies between zero and `b`, also when `a` is below zero. Think of a clock: one hour before 0 it is 23, and not -1.

```ayaz
type Clock
   event struck
   fun Number hour()
   fun show(Number hour)
end type

def Clock clock

const Number one_hour 1
const Number whole_day 24

measure Number before from clock.hour() - one_hour
measure Number hour_before from mod(before, whole_day)

script Example
   trigger
      clock.struck
   end trigger
   work
      clock.show(hour_before)
   end work
end script
```

```
0.0  > clock.hour() 8
1.0  > clock.struck
1.0  clock.show(7)
1.0  [Example flawless]
2.0  > clock.hour() 0
3.0  > clock.struck
3.0  clock.show(23)
3.0  [Example flawless]
```

If `b` is zero, there is no answer, as in [measure.8](#measure8).

## Why it is so

- One sees at the first look what comes out, and the reader need not work it out in his head.
- To round would throw a piece away in silence, or make one out of nothing. `mod` keeps it in sight, and whoever writes the script says who gets it.
- A measure is like a mirror: it shows what is there now. Nobody can write into it, so nobody has to ask who changed it.
- `from` says that the value comes from somewhere else, again and again. A [const](const.md) has no `from`, because its value stands right there.
