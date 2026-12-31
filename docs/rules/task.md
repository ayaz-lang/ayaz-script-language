# `task`

Starts another script and continues at once. From then on both run at the same time.

## Syntax

```
task <Script> <name>
task <Script> <name>(...)
```

The script comes first and then the name it has here, as behind `def`. In the parentheses stands what its `input` asks for.

## Where it is allowed

In `work`, and inside `if` within `work`. Not in `finally`, and not where it would start again and again; see [task.6](#task6).

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Bool is_dark()
   fun open()
end type

type Lamp
   fun light()
   fun put_out()
end type

def Door door
def Lamp lamp

const Number watch_count 2
const Time short 2.second
const Time long 5.second
```

## The task and its script

### task.1

The task starts at the line where it stands. The script does not wait for it.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
      wait short
      task KeepWatch watch
      door.open()
      await watch
   end work
end script

script KeepWatch
   work
      lamp.light()
      wait short
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
2.0  lamp.light()
2.0  door.open()
4.0  [KeepWatch flawless]
4.0  [Example flawless]
```

### task.2

The task belongs to the script that has started it. When that script comes to the end of `work`, a task that still runs is stopped. The rest of its `work` is left out, and its `finally` is done.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      task KeepWatch watch
      door.open()
      wait short
   end work
end script

script KeepWatch
   work
      lamp.light()
      wait long
      lamp.light()
   end work
   finally
      lamp.put_out()
   end finally
end script
```

```
0.0  > door.knocked
0.0  lamp.light()
0.0  door.open()
2.0  lamp.put_out()
3.0  > lamp.put_out() is done
3.0  [KeepWatch flawless]
3.0  [Example flawless]
```

To let it finish, write `await` and its name; see [await.9](await.md#await9).

### task.3

To be stopped is no failure. The result of the task is what it was up to then.

If a command was still open when the task was stopped, the task is `flawed`, and says which one. The result of the script that stopped it does not change.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      task KeepWatch watch
      door.open()
      wait short
   end work
end script

script KeepWatch
   work
      await lamp.light()
      lamp.put_out()
   end work
end script
```

```
0.0  > door.knocked
0.0  lamp.light()
0.0  door.open()
0.5  > lamp.light() takes for ever
2.0  [KeepWatch flawed]
     stopped, and still open: await lamp.light()
2.0  [Example flawless]
```

### task.4

If a task that nobody awaits has ended by itself and was `flawed` or `failed`, the script is `flawed`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      task KeepWatch watch
      wait long
   end work
end script

script KeepWatch
   work
      await lamp.light()
   end work
end script
```

```
0.0  > door.knocked
0.0  lamp.light()
1.0  > lamp.light() is not done
1.0  [KeepWatch failed]
     await lamp.light(): not done
5.0  [Example flawed]
     watch: failed
```

### task.5

A script that has a `trigger` wakes up by itself and must not be started by another one.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      task KeepWatch watch
   end work
end script

script KeepWatch
   trigger
      door.is_dark()
   end trigger
   work
      lamp.light()
   end work
end script
```

```
error: 'KeepWatch' wakes up by itself, because it has a 'trigger'. Take that away to start it here, or wait until it has ended: wait until KeepWatch flawless
```

## Limits

### task.6

`task` must not stand in `repeat`, nor below an `on` of an event. There it would start once more each time, one beside the other, and nobody would hold them. What comes of that stands in [Why there is no `run`](../why-no-run.md).

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      repeat watch_count.turn
         task KeepWatch watch
         wait short
      end repeat
   end work
end script

script KeepWatch
   work
      lamp.light()
      wait long
   end work
end script
```

```
error: Here it would start again and again, one beside the other. A task starts once: above the 'repeat', or not under an 'on' of an event.
```

### task.7

`task` must not stand in `finally`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   finally
      task KeepWatch watch
   end finally
end script

script KeepWatch
   work
      lamp.light()
      wait long
   end work
end script
```

```
error: 'finally' clears away, and starts nothing.
```

### task.8

A task may be awaited only where it is sure that it has been started.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      if door.is_dark() then
         task KeepWatch watch
      end if
      await watch
   end work
end script

script KeepWatch
   work
      lamp.light()
      wait long
   end work
end script
```

```
error: It is not sure that 'watch' was started here. Start it where every way comes by.
```

## Why it is so

- A script has its own work, and beside it the tools that it borrows from others. A task is such a tool: the script takes it by name, uses it, and puts it away at the end. If it has to be over in a certain time, `within` in [ensure](ensure.md) says so. When the time is over, the script is `failed`, and whoever started it hears of it.
- Whoever starts something owns it. So the line that starts it also says whose it is, and where it begins.
- When the owner is gone, nobody would know of the task any more, and with every new start there would be one more. So a task never outlives its script.
- Some scripts have no end of their own, such as a camera that films as long as the scene goes on. When somebody says "cut", it stops. It is not broken.
- What shall go on without the scene is no task. It is a script of its own, with its own `trigger`.
