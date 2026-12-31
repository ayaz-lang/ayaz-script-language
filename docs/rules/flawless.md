# `flawless`, `flawed`, `failed`

How a script has ended. Every script ends with exactly one of these results.

## Syntax

```
<Script> <result>
<Script> <result> or <result>
on <result>
```

| Result | Meaning |
|---|---|
| `flawless` | everything was done, and every promise is kept |
| `flawed` | the script came to its end, but something was not done |
| `failed` | the script broke off |

## Where it is allowed

In a [trigger](trigger.md) and behind [wait until](wait.md), with the name of a script in front. Behind [on](on.md). In a type behind `when`, with a command in front; see [event.5](event.md#event5).

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Bool is_open()
   fun open()
   fun close()
end type

type Bell
   fun ring()
end type

def Door door
def Bell bell

const Time short_break 2.second
const Time long 10.second
```

## The three results

### flawless.1

A script is `flawless` when all its commands were done and all its promises are kept.

```ayaz
await door.open()
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
1.0  > door.open() is done
1.0  bell.ring()
1.0  [Example flawless]
```

### flawless.2

If the host says that a command was *not done*, and nobody awaited it, the script goes on and is `flawed` at the end.

```ayaz
door.open()
wait short_break
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
1.0  > door.open() is not done
2.0  bell.ring()
2.0  [Example flawed]
     door.open(): not done
```

### flawless.3

If a command was not done that is awaited, the script is `failed`. The rest of `work` is left out.

```ayaz
await door.open()
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
1.0  > door.open() is not done
1.0  [Example failed]
     await door.open(): not done
```

### flawless.4

If a command *breaks off*, the script is `failed`, whether it was awaited or not. When nobody awaited it, the script notices it before its next step.

```ayaz
door.open()
wait short_break
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
1.0  > door.open() breaks off: the hinge is gone
2.0  [Example failed]
     door.open(): the hinge is gone
```

### flawless.5

A script is also `failed` when a time limit is over, or when it needs an answer that was never told.

```ayaz
await door.open() within long
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
0.0  > door.open() takes for ever
10.0  [Example failed]
     await door.open() within long: not done within 10 seconds
```

### flawless.6

A promise in [ensure](ensure.md) that is not kept makes the script `flawed`. Here the host has opened the door, but it has forgotten to write so into the [notebook](../notebook.md). There still stands that the door is not open.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
      wait short_break
      if door.is_open() then
         door.close()
      end if
   end work
   ensure
      promise door.close()
   end ensure
end script
```

```
0.0  > not door.is_open()
0.0  > door.knocked
0.0  door.open()
2.0  [Example flawed]
     promise door.close(): not kept
```

## Asking for a result

### flawless.7

A script may wake up when another one has ended in a certain way.

```ayaz
script LetThemIn
   trigger
      door.knocked
   end trigger
   work
      await door.open()
   end work
end script

script CallForHelp
   trigger
      LetThemIn failed
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
1.0  > door.open() is not done
1.0  [LetThemIn failed]
     await door.open(): not done
1.0  bell.ring()
1.0  [CallForHelp flawless]
```

### flawless.8

`if` must not ask for a result. A result is news, and news is answered with [on](on.md) or with a `trigger`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      if LetThemIn failed then
         bell.ring()
      end if
   end work
end script

script LetThemIn
   work
      door.open()
   end work
end script
```

```
error: An event is over in a moment; 'if' asks a question.
```

## Why it is so

- There are three results and not two, because "it came to its end, but one lamp stayed dark" is neither good nor broken. Whoever starts the script decides what it means to him.
- The host sees for every result why it is so, with the line in the script. Nothing goes wrong in silence.
