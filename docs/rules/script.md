# `script`, `work`, `end`

A script is a list of steps with a name. `work` holds the steps, and `end` closes every block.

## Syntax

```
script <Name>
   intent
      ...
   end intent
   trigger
      ...
   end trigger
   input
      ...
   end input
   work
      ...
   end work
   output
      ...
   end output
   finally
      ...
   end finally
   ensure
      ...
   end ensure
end script
```

Only `work` is needed. Each part has a page: [intent](intent.md), [trigger](trigger.md), [input](input.md), [output](output.md), [finally](finally.md), [ensure](ensure.md).

## Where it is allowed

At the edge of a file, outside of everything else.

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun open()
   fun close()
end type

type Bell
   fun ring()
end type

def Door door
def Bell bell

const Time short_break 2.second
```

## Steps

### script.1

The steps in `work` are done from top to bottom.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      bell.ring()
      wait short_break
      door.open()
   end work
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
2.0  door.open()
2.0  [Example flawless]
```

### script.2

A command alone on a line is given, and the script continues at once. It does not look whether the command is done. For that there is [await](await.md).

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
0.0  bell.ring()
3.0  > door.open() is done
3.0  [Example flawless]
```

### script.3

A script must have a `work`, and something must stand in it.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
end script
```

```
error: 'Example' needs a 'work' here. The order is intent, trigger, input, work, output, finally, ensure.
```



```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
   end work
end script
```

```
error: 'work' is empty. Below it stands what is done or said, one step to the right.
```

### script.4

The parts must stand in the order that the syntax above shows.

```ayaz
script Example
   work
      door.open()
   end work
   trigger
      door.knocked
   end trigger
end script
```

```
error: 'trigger' does not stand here. The order is intent, trigger, input, work, output, finally, ensure.
```

### script.5

A script without a `trigger` does not wake up by itself. Another script starts it, with [await](await.md) or [task](task.md).

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await LetThemIn guests
      bell.ring()
   end work
end script

script LetThemIn
   work
      door.open()
      wait short_break
      door.close()
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
2.0  door.close()
2.0  [LetThemIn flawless]
2.0  bell.ring()
2.0  [Example flawless]
```

## Blocks

### script.6

Every block is closed with `end` and the word that opened it.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end
end script
```

```
error: Say what ends here: end work.
```

### script.7

What belongs to a block stands three spaces further in, no more and no less.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
         door.close()
   end work
end script
```

```
error: This line stands too far to the right: here are 9 spaces in front, and it needs 6.
```

### script.8

One line says one thing.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open() bell.ring()
   end work
end script
```

```
error: The line ends here; 'bell' is too much.
```

## Why it is so

- `work` says what the part is, as `trigger`, `input` and `output` do. The first versions said `do` here. That only says that something is done, not what this part is, and in many languages `do` begins a loop.
- Every script looks alike, so one knows where to look: what wakes it stands at the top, what it promises at the bottom.
- `end work` says what is over. In a long script nobody has to count spaces.
