# `ensure`

Says what must be true of the script as a whole: how long it may take, and what must have been done when it ends.

## Syntax

```
ensure
   within <time>
   promise <thing>.<command>(...)
end ensure
```

`within` may be left out. There may be any number of `promise` lines, or none if there is a `within`.

## Where it is allowed

As the last part of a script, behind `finally`.

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun open()
   fun close()
end type

type Bell
   event rang
   fun ring()
   fun rest()
end type

type Engine
   fun start()
   fun stop()
end type

def Door door
def Bell bell
def Engine engine

const Time short 2.second
const Time long 5.second
```

## `promise`

### ensure.1

At the end the script looks back at each `promise`. If the host has done the command, the promise is kept.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   finally
      door.close()
   end finally
   ensure
      promise door.close()
   end ensure
end script
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() is done
3.0  door.close()
4.0  > door.close() is done
4.0  [Example flawless]
```

### ensure.2

If the command was not done, the promise is not kept, and the script is `flawed`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   ensure
      promise door.open()
   end ensure
end script
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() is not done
3.0  [Example flawed]
     door.open(): not done
     promise door.open(): not kept
```

### ensure.3

Behind `promise` there must be a command that stands in `work` or in `finally` of the same script.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   ensure
      promise door.close()
   end ensure
end script
```

```
error: This script never does that, so it cannot promise it. A promise names a command that stands in 'work' or in 'finally'.
```

## `within`

### ensure.4

`within` and the name of a time say how long the script may take, from its start to its end, `finally` included. If it is over in time, `within` has no effect.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      engine.start()
      bell.ring()
   end work
   ensure
      within long
   end ensure
end script
```

```
0.0  > door.knocked
0.0  engine.start()
0.0  bell.ring()
3.0  > engine.start() is done
3.0  [Example flawless]
```

### ensure.5

If the script is not over when the time ends, it is `failed` in that moment, wherever it stands. The rest of `work` is left out, and `finally` is done.

The host is not stopped by this. Whoever wants the engine to give up says so in `finally`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      engine.start()
      bell.ring()
   end work
   finally
      on failed
         engine.stop()
      end on
   end finally
   ensure
      within long
   end ensure
end script
```

```
0.0  > door.knocked
0.0  engine.start()
0.0  bell.ring()
0.5  > engine.start() takes for ever
5.0  engine.stop()
5.0  [Example failed]
     within long: not over after 5 seconds. Still open: engine.start()
```

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      wait until bell.rang
   end work
   ensure
      within long
   end ensure
end script
```

```
0.0  > door.knocked
5.0  [Example failed]
     within long: not over after 5 seconds. Still open: wait until bell.rang
```

### ensure.6

When the time is over, the script gives the commands in `finally`, but does not wait for them. So it never runs longer than it said.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   finally
      door.close()
   end finally
   ensure
      within long
      promise door.close()
   end ensure
end script
```

```
0.0  > door.knocked
0.0  door.open()
5.0  door.close()
5.0  [Example failed]
     within long: not over after 5 seconds. Still open: door.open()
     promise door.close(): not kept
9.0  > door.open() is done
9.0  > door.close() is done
```

The same holds if the time ends while `finally` is being done.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      bell.ring()
   end work
   finally
      door.close()
   end finally
   ensure
      within long
   end ensure
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
0.0  door.close()
5.0  [Example failed]
     within long: not over after 5 seconds. Still open: door.close()
9.0  > door.close() is done
```

### ensure.7

`within` must stand once at most, and above every `promise`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   ensure
      promise door.open()
      within long
   end ensure
end script
```

```
error: 'within' stands above every 'promise'.
```

### ensure.8

Without `within` the script has no time limit. If a command is never over, neither is the script, and `finally` is not done.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      engine.start()
   end work
   finally
      engine.stop()
   end finally
end script
```

```
0.0  > door.knocked
0.0  engine.start()
0.5  > engine.start() takes for ever
```

## Why it is so

- A script does not end before its commands are over. So it needs a way to say how long that may take.
- The limit belongs to the script and not to a single line, because no single line knows how long the rest has taken.
- `finally` cannot be the place for the limit: it is done only when the limit has been reached or everything is over.
