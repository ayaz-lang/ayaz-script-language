# `def`

Gives a name to one certain thing.

## Syntax

```
def <Type> <name>
```

## Where it is allowed

At the edge of a file, outside of everything else.

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun open()
   fun close()
end type

def Door door
def Door back_door
```

## A thing and its name

### def.1

`def` says that there is a thing, and what it is. From then on scripts can speak with it by its name.

```ayaz
door.open()
```

```
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

### def.2

There may be any number of things of one type. What happens to one of them does not happen to the others.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
end script

script OpenTheBack
   trigger
      back_door.knocked
   end trigger
   work
      back_door.open()
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
1.0  > back_door.knocked
1.0  back_door.open()
1.0  [OpenTheBack flawless]
```

### def.3

A name stands for one thing. It must not be declared twice.

```ayaz
type Door
   fun open()
end type

def Door door
def Door door

script Example
   work
      door.open()
   end work
end script
```

```
error: 'door' is declared already. One name is one thing, so give one of them another name.
```

### def.4

A thing that nobody uses is an error.

```ayaz
type Door
   fun open()
end type

def Door door
```

```
error: 'door' is never used. Use it, or take this line away.
```

### def.5

A type is written with a capital letter at the beginning of every word, a thing in small letters with `_` between the words. The letters of every alphabet are welcome. Where an alphabet has no big letters, the place of the word is enough.

```ayaz
type Door
   fun open()
end type

def Door FrontDoor

script Example
   work
      FrontDoor.open()
   end work
end script
```

```
error: A name is written small; only a type or a script starts with a big letter.
```

### def.6

A name that nobody has declared is an error. If it looks like another one, the error says which.

```ayaz
dor.open()
```

```
error: I do not know 'dor'. Did you mean 'door'?
```

## Why it is so

- The host knows the thing by the same name, so a wrong name would speak to nobody. Every name is checked before anything starts.
- `def` does not make the thing. The door stands in the host; here it only gets the name by which one calls it.
- Things that come and go need no `def`. The host brings them, and a query looks at them; see [fun.7](fun.md#fun7).
