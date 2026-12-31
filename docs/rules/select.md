# `select`, `from`, `to`, `step`, `where`, `order`, `descend`, `limit`, `do`

Looks at many things or numbers, and works out one value from them. This is called a query.

## Syntax

```
measure <Type> <name>
   select <each>
   from <many>
   where <condition>
   order <each> descend
   limit <number>
   do <result>
end measure
```

| Line | Meaning |
|---|---|
| `select guest` | a name for each one that is looked at |
| `from yard.guest()` | all that this question gives |
| `from 1 to 10 step 3` | the numbers 1, 4, 7 and 10 |
| `where guest.is_hungry()` | only those for which this is true |
| `order age` | from small to big; with `descend` from big to small |
| `limit 3` | only the first three |
| `do count(guest)` | what comes out |

Behind `do` stands `count`, `exist`, `sum`, `min`, `max` or `average`.

Whoever wants the things themselves writes `many` and no `do`. Then `order` says by which number of theirs:

```
measure many <Type> <name>
   select <each>
   from <many>
   where <condition>
   order <each>.<number> descend
   limit <number>
end measure
```

## Where it is allowed

In a [measure](measure.md) with more than one line.

## Declarations for the examples

```ayaz
type Guest
   fun Bool is_hungry()
   fun Number age()
   fun eat()
end type

type Yard
   fun many Guest guest()
end type

type Kitchen
   event opened
   fun lay_out(Number how_many)
end type

def Yard yard
def Kitchen kitchen

const Number one_cake 1
```

## Many things

### select.1

`select`, `from` and `do` are needed. `do count` says how many there are.

```ayaz
measure Number guest_count
   select guest
   from yard.guest()
   do count(guest)
end measure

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
0.0  > yard.guest() has anna, ben, carla
1.0  > kitchen.opened
1.0  kitchen.lay_out(3)
1.0  [Example flawless]
```

### select.2

`where` keeps only those for which the condition is true. The value follows at once when an answer changes.

```ayaz
measure Number hungry_guests
   select guest
   from yard.guest()
   where guest.is_hungry()
   do count(guest)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(hungry_guests)
   end work
end script
```

```
0.0  > not Guest.is_hungry()
0.0  > yard.guest() has anna, ben, carla
0.0  > anna.is_hungry()
0.0  > carla.is_hungry()
1.0  > kitchen.opened
1.0  kitchen.lay_out(2)
1.0  [Example flawless]
2.0  > not anna.is_hungry()
3.0  > kitchen.opened
3.0  kitchen.lay_out(1)
3.0  [Example flawless]
```

### select.3

`do exist` answers yes or no: whether there is at least one.

```ayaz
measure Bool somebody_is_hungry
   select guest
   from yard.guest()
   where guest.is_hungry()
   do exist(guest)
end measure

script Example
   trigger
      somebody_is_hungry
   end trigger
   work
      kitchen.lay_out(one_cake)
   end work
end script
```

```
0.0  > not Guest.is_hungry()
0.0  > yard.guest() has anna, ben
1.0  > ben.is_hungry()
1.0  kitchen.lay_out(1)
1.0  [Example flawless]
```

### select.4

With things only `count` and `exist` are possible. The others want numbers.

```ayaz
measure Number all_guests
   select guest
   from yard.guest()
   do sum(guest)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(all_guests)
   end work
end script
```

```
error: A Guest is not a number; only count and exist work here.
```

### select.5

When the host has not brought anybody, there is nobody: `count` is 0 and `exist` is no.

```ayaz
measure Number guest_count
   select guest
   from yard.guest()
   do count(guest)
end measure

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
1.0  > kitchen.opened
1.0  kitchen.lay_out(0)
1.0  [Example flawless]
```

## Numbers

### select.6

`from ... to` gives all numbers from the first to the last, and both belong to it. `step` says how far it is from one to the next; without it, it is 1.

```ayaz
measure Number cakes_in_the_tower
   select layer
   from 1 to 4
   do sum(layer)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(cakes_in_the_tower)
   end work
end script
```

```
0.0  > kitchen.opened
0.0  kitchen.lay_out(10)
0.0  [Example flawless]
```

### select.7

`limit` takes only the first ones, in the order that `order` has made. Here these are the three biggest layers of the tower.

```ayaz
measure Number cakes_below
   select layer
   from 1 to 6
   order layer descend
   limit 3
   do sum(layer)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(cakes_below)
   end work
end script
```

```
0.0  > kitchen.opened
0.0  kitchen.lay_out(15)
0.0  [Example flawless]
```

### select.8

`order` without `limit` is an error, because it would change nothing: the sum is the same in every order.

```ayaz
measure Number cakes_in_the_tower
   select layer
   from 1 to 6
   order layer
   do sum(layer)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(cakes_in_the_tower)
   end work
end script
```

```
error: Without 'limit' the order changes nothing. Say how many with 'limit', or leave 'order' out.
```

## Form

### select.9

The lines must stand in the order that the table above shows.

```ayaz
measure Number hungry_guests
   select guest
   where guest.is_hungry()
   from yard.guest()
   do count(guest)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(hungry_guests)
   end work
end script
```

```
error: The query needs a 'from' here. The order is select, from, where, order, limit, do.
```

### select.10

Inside a query a number needs no name. The line itself says what it is for.

```ayaz
measure Number grown_ups
   select guest
   from yard.guest()
   where guest.age() >= 18
   do count(guest)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(grown_ups)
   end work
end script
```

```
0.0  > yard.guest() has anna, ben
0.0  > anna.age() 41
0.0  > ben.age() 9
1.0  > kitchen.opened
1.0  kitchen.lay_out(1)
1.0  [Example flawless]
```

## The things themselves

### select.11

`measure many`, with a type behind it, gives the things themselves. It has no `do`. Whoever needs them goes through them with [each](each.md).

```ayaz
measure many Guest hungry_ones
   select guest
   from yard.guest()
   where guest.is_hungry()
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      each guest from hungry_ones
         guest.eat()
      end each
   end work
end script
```

```
0.0  > not Guest.is_hungry()
0.0  > yard.guest() has anna, ben, carla
0.0  > anna.is_hungry()
0.0  > carla.is_hungry()
1.0  > kitchen.opened
1.0  anna.eat()
1.0  carla.eat()
1.0  [Example flawless]
2.0  > not anna.is_hungry()
3.0  > kitchen.opened
3.0  carla.eat()
3.0  [Example flawless]
```

Nothing is kept of it. It is worked out when the `each` begins, so it is always as things are in that moment.

### select.12

`order` puts them in order by a number or a time that each of them has, and `limit` takes the first ones. So one finds the oldest one, or the three nearest.

```ayaz
measure many Guest oldest_guest
   select guest
   from yard.guest()
   order guest.age() descend
   limit 1
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      each guest from oldest_guest
         guest.eat()
      end each
   end work
end script
```

```
0.0  > yard.guest() has anna, ben, carla
0.0  > anna.age() 41
0.0  > ben.age() 9
0.0  > carla.age() 77
1.0  > kitchen.opened
1.0  carla.eat()
1.0  [Example flawless]
```

Of two with the same number, the one goes first whom the host has named first. The number has to be known of everybody who is put in order. Otherwise the script has `failed`, because nobody makes one up.

```ayaz
measure many Guest oldest_guest
   select guest
   from yard.guest()
   order guest.age() descend
   limit 1
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      each guest from oldest_guest
         guest.eat()
      end each
   end work
end script
```

```
0.0  > yard.guest() has anna, ben
0.0  > anna.age() 41
1.0  > kitchen.opened
1.0  [Example failed]
     each guest from oldest_guest: ben.age() is not in the notebook. The host has to write it: a number.
```

### select.13

Many things are no value. Such a measure stands behind the `from` of an `each`, or of a [pass](trigger.md#trigger10), and nowhere else.

```ayaz
measure many Guest hungry_ones
   select guest
   from yard.guest()
   where guest.is_hungry()
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      kitchen.lay_out(hungry_ones)
   end work
end script
```

```
error: 'hungry_ones' gives many things, not one. Go through them: each x from hungry_ones
```

### select.14

It has no `do`, because nothing is worked out of them.

```ayaz
measure many Guest hungry_ones
   select guest
   from yard.guest()
   where guest.is_hungry()
   do count(guest)
end measure

script Example
   trigger
      kitchen.opened
   end trigger
   work
      each guest from hungry_ones
         guest.eat()
      end each
   end work
end script
```

```
error: This gives the things themselves, so there is no 'do'. Leave it out, or leave out 'many' above and say which number it is.
```

## Why it is so

- A script asks for one value that has a name, `hungry_guests`, and reads like a sentence. How the guests are counted stands elsewhere.
- Which ones are meant says the measure, and what is done with them says the script. Without the first, every script would choose anew, and each in its own way.
- One order of the lines means one way to write it, so every query reads alike.
