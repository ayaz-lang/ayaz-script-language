# `fun`, `many`

`fun` declares what one can say to a thing: a command that it carries out, or a question that it answers.

## Syntax

```
fun <name>()
fun <name>(<Type> <name>, ...)
fun <Type> <name>()
fun many <Type> <name>()
```

Between `fun` and the name stands what it gives back. A function that gives back nothing is a *command*. One that gives back something is a *question*.

## Where it is allowed

In a `type` or a `trait`.

## Declarations for the examples

```ayaz
type Guest
   fun Bool is_hungry()
end type

type Cook
   event called
   fun Bool is_busy()
   fun Number cups()
   fun Time tea_time()
   fun make_tea()
   fun make_cakes(Number how_many)
   fun serve(Guest whom)
end type

type Yard
   fun many Guest guest()
end type

def Guest anna
def Cook cook
def Yard yard

const Number for_everybody 4
const Number few 2

measure Number guest_count
   select x
   from yard.guest()
   do count(x)
end measure
```

## Commands

### fun.1

A command gives back nothing. The script gives it, and the host does the work.

```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      cook.make_tea()
   end work
end script
```

```
0.0  > cook.called
0.0  cook.make_tea()
0.0  [Example flawless]
```

### fun.2

What a command needs stands in its parentheses: first what it is, then a name for whoever reads it. When the command is given, only the values stand there, in the same order.

```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      cook.make_cakes(for_everybody)
      cook.serve(anna)
   end work
end script
```

```
0.0  > cook.called
0.0  cook.make_cakes(4)
0.0  cook.serve(anna)
0.0  [Example flawless]
```



```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      cook.make_cakes(anna)
   end work
end script
```

```
error: 'Cook.make_cakes' takes a Number here, and 'anna' is a Guest.
```

### fun.3

A command is no answer. It must not stand where something is asked.

```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      if cook.make_tea() then
         cook.serve(anna)
      end if
   end work
end script
```

```
error: 'Cook.make_tea' is a command; here stands a question or an event.
```

## Questions

### fun.4

A question gives back a `Bool`, a `Number`, a `Time` or things. The host tells the answer once at the beginning, and again whenever it changes. The script never asks the host; it looks at what was told last. More about this stands in [the notebook](../notebook.md).

```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      if not cook.is_busy() and cook.cups() > few then
         cook.make_tea()
      end if
   end work
end script
```

```
0.0  > not cook.is_busy()
0.0  > cook.cups() 6
1.0  > cook.called
1.0  cook.make_tea()
1.0  [Example flawless]
2.0  > cook.is_busy()
3.0  > cook.called
3.0  [Example flawless]
```

### fun.5

A question must not stand alone on a line, because nobody would hear the answer.

```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      cook.is_busy()
   end work
end script
```

```
error: 'Cook.is_busy' only answers, it does nothing. A question stands in a 'trigger', behind 'if' or behind 'until'.
```

### fun.6

What makes a function a question is what it gives back, never its name. `is_open`, `sleeps` and `has_arrived` are equally good.

```ayaz
type Door
   fun is_open()
end type

def Door door

script Example
   work
      door.is_open()
   end work
end script
```

```
No errors.
```

## Many things

### fun.7

With `many` a question gives back any number of things. They need no `def`; the host says who they are. Only a query may use them; see [select](select.md).

```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      if guest_count > few then
         cook.make_tea()
      end if
   end work
end script
```

```
0.0  > yard.guest() has anna, ben, carla
1.0  > cook.called
1.0  cook.make_tea()
1.0  [Example flawless]
2.0  > yard.guest() has anna
3.0  > cook.called
3.0  [Example flawless]
```

## Limits

### fun.8

Every line of `work` calls a function on one certain thing, never on a type.

```ayaz
script Example
   trigger
      cook.called
   end trigger
   work
      Cook.make_tea()
   end work
end script
```

```
error: A type does nothing by itself. Say which Cook, such as first_cook.make_tea().
```

## For all of them

### fun.9

The host may write one line for all things of a type. In front stands the type, and nothing in the parentheses. It counts for each thing that has no line of its own, also for one that comes later.

```ayaz
type Bell
   event rung
end type

type Kitchen
   fun lay_out(Number how_many)
end type

type Guest
   fun Bool is_hungry()
end type

type Yard
   fun many Guest guest()
end type

def Bell bell
def Kitchen kitchen
def Yard yard

measure Number hungry_guests
   select guest
   from yard.guest()
   where guest.is_hungry()
   do count(guest)
end measure

script Example
   trigger
      bell.rung
   end trigger
   work
      kitchen.lay_out(hungry_guests)
   end work
end script
```

```
0.0  > not Guest.is_hungry()
0.0  > yard.guest() has anna, ben, carla
0.0  > ben.is_hungry()
1.0  > bell.rung
1.0  kitchen.lay_out(1)
1.0  [Example flawless]
```

Without the first line nobody would know anything about Anna, and the script would be `failed`. That line is no guess of Ayaz: the host has written it.

It stands at the type in which the question is declared, as a command is done there too.

## Why it is so

- One sees at the declaration what a function is, and nobody has to guess it from a name.
- The host tells, and the script looks. So a script that waits costs nothing, and nobody is asked again and again.
- A script does no work itself. Whatever has to be done is a command for somebody who can do it.
