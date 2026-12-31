# `type`, `extend`, `trait`

`type` says what a kind of thing can do and what can happen to it. `extend` makes one kind out of another. `trait` is something that several kinds can do.

## Syntax

```
type <Name>
   ...
end type

type <Name> extend <Type>
   trait <Trait>
   ...
end type

trait <Name>
   ...
end trait
```

Inside stand lines with [fun](fun.md) and [event](event.md).

## Where it is allowed

At the edge of a file, outside of everything else. `trait <Trait>` also stands inside a `type`.

## Declarations for the examples

```ayaz
type Animal
   event called
   fun come()
end type

trait MouseHunter
   fun hunt()
end trait

type Cat extend Animal
   trait MouseHunter
   fun purr()
end type

type Dog extend Animal
   fun bark()
end type

def Cat tom
def Dog rex
```

## Types

### type.1

A type is a list of functions and events. Every thing of this type has them. The type itself does nothing: the host does the work.

```ayaz
script Example
   trigger
      rex.called
   end trigger
   work
      rex.bark()
   end work
end script
```

```
0.0  > rex.called
0.0  rex.bark()
0.0  [Example flawless]
```

### type.2

One can say to a thing only what its type knows.

```ayaz
script Example
   trigger
      rex.called
   end trigger
   work
      rex.purr()
   end work
end script
```

```
error: 'Dog' has no 'purr'.
```

### type.3

A type that nobody uses is no error. It is an offer, as a trait and a script are.

```ayaz
type Bird
   fun fly()
end type
```

```
No errors.
```

## One out of another

### type.4

`Cat extend Animal` means that a cat *is* an animal. It knows everything that an animal knows, and its own functions besides.

```ayaz
script Example
   trigger
      tom.called
   end trigger
   work
      tom.come()
      tom.purr()
   end work
end script
```

```
0.0  > tom.called
0.0  tom.come()
0.0  tom.purr()
0.0  [Example flawless]
```

### type.5

Where an `Animal` is asked for, a cat and a dog are both welcome.

```ayaz
script Example
   trigger
      rex.called
   end trigger
   work
      await CallHome first(who: rex)
      await CallHome second(who: tom)
   end work
end script

script CallHome
   input
      Animal who
   end input
   work
      who.come()
   end work
end script
```

```
0.0  > rex.called
0.0  rex.come()
0.0  [CallHome flawless]
0.0  tom.come()
0.0  [CallHome flawless]
0.0  [Example flawless]
```

### type.6

Whoever has an `Animal` can say only what every animal knows, even if it is a cat this time.

```ayaz
script Example
   trigger
      tom.called
   end trigger
   work
      await CallHome first(who: tom)
   end work
end script

script CallHome
   input
      Animal who
   end input
   work
      who.purr()
   end work
end script
```

```
error: 'Animal' has no 'purr'.
```

### type.7

A type extends one other type at most. A type must not have a function that it has already from there.

```ayaz
type Animal
   fun come()
end type

type Cat extend Animal
   fun come()
end type
```

```
error: 'Cat' has 'come' already, from 'Animal'.
```

## Traits

### type.8

A trait says what something *can* do, whatever it is. A type may have any number of them.

```ayaz
script Example
   trigger
      tom.called
   end trigger
   work
      await ClearTheHouse clearing(who: tom)
   end work
end script

script ClearTheHouse
   input
      MouseHunter who
   end input
   work
      who.hunt()
   end work
end script
```

```
0.0  > tom.called
0.0  tom.hunt()
0.0  [ClearTheHouse flawless]
0.0  [Example flawless]
```



```ayaz
script Example
   trigger
      rex.called
   end trigger
   work
      await ClearTheHouse clearing(who: rex)
   end work
end script

script ClearTheHouse
   input
      MouseHunter who
   end input
   work
      who.hunt()
   end work
end script
```

```
error: 'who' is a MouseHunter, and 'rex' is a Dog.
```

### type.9

A trait is no thing, so nothing can be declared as one.

```ayaz
trait MouseHunter
   fun hunt()
end trait

def MouseHunter tom
```

```
error: 'MouseHunter' is a trait; it says what something can do, not what it is. A type stands here.
```

## Why it is so

- `extend` is for what something is, and `trait` for what it can do. An owl is no cat, but both hunt mice.
- Only the words are handed down. How a cat comes and how a dog comes, the host knows. So there is never a question which of two ways is meant.
