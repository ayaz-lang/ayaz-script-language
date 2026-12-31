# `await`

Gives a command, or starts another script, and stops the script at this line until it is over. It must succeed: if it does not, the script stops.

## Syntax

```
await <thing>.<command>(...)
await <thing>.<command>(...) within <time>
await <Script> <name>
await <Script> <name>(...)
await <task>
```

A command or a script may be followed by `on` blocks, one step to the right.

`await` is no block and has no `end`. Each `on` below it has one.

## Where it is allowed

In `work`, and inside `if`, `repeat` and `on` within `work`. Not in `finally`; see [await.13](#await13).

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Bool is_open()
   fun open()
      event creaked
      event stuck
   end fun
   fun close()
end type

type Bell
   event rang
   fun ring()
   fun rest()
end type

def Door door
def Bell bell

const Time short 2.second
const Time long 5.second
```

## Waiting for a command

### await.1

Behind `await` there must be a command, a script that starts here, or the name of a [task](task.md). A question or an event must not stand there.

```ayaz
await door.is_open()
```

```
error: 'Door.is_open' only answers, it does nothing. A question stands in a 'trigger', behind 'if' or behind 'until'.
```

```ayaz
await door.knocked
```

```
error: 'Door.knocked' is an event, it only happens. It stands in a 'trigger' or behind 'wait until'.
```

### await.2

The script continues when the host says that the command is done. Other scripts may run while it waits.

```ayaz
await door.open()
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() is done
3.0  bell.ring()
3.0  [Example flawless]
```

Without `await` the script gives the command and continues at once. It waits for it behind the last line of `work`: a script does not end before its commands are over.

```ayaz
door.open()
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
0.0  bell.ring()
3.0  > door.open() is done
3.0  [Example flawless]
```

### await.3

If the host says that the command was not done, the script is `failed`. The rest of `work` is left out. `finally` is still done.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await door.open()
      bell.ring()
   end work
   finally
      door.close()
   end finally
end script
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() is not done
3.0  door.close()
3.0  [Example failed]
     await door.open(): not done
```

The same happens if the host breaks off. Then the script also says why.

```ayaz
await door.open()
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() breaks off: the hinge is gone
3.0  [Example failed]
     await door.open(): the hinge is gone
```

Without `await` the script continues, and is `flawed`.

```ayaz
door.open()
wait long
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
3.0  > door.open() is not done
5.0  bell.ring()
5.0  [Example flawed]
     door.open(): not done
```

### await.4

Behind a command there may be `within` and the name of a time. If the command is not done in this time, the script is `failed` in that moment.

```ayaz
await door.open() within short
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
2.0  [Example failed]
     await door.open() within short: not done within 2 seconds
4.0  > door.open() is done
```

If it is done in time, `within` has no effect.

```ayaz
await door.open() within short
bell.ring()
```

```
0.0  > door.knocked
0.0  door.open()
1.5  > door.open() is done
1.5  bell.ring()
1.5  [Example flawless]
```

`within` must not stand behind a command without `await`.

```ayaz
door.open() within short
```

```
error: Without 'await' nobody looks whether it is done in time. Write 'await' in front.
```

## Answering what a command tells

### await.5

A command may tell of events while it is carried out. They are declared inside its `fun`. An `on` block below `await` is done each time its event is told. The script continues below the `on` blocks only when the command is done.

```ayaz
await door.open()
   on creaked
      bell.ring()
   end on
bell.rest()
```

```
0.0  > door.knocked
0.0  door.open()
1.0  > door.open() tells creaked
1.0  bell.ring()
2.0  > door.open() tells creaked
2.0  bell.ring()
3.0  > door.open() is done
3.0  bell.rest()
3.0  [Example flawless]
```

### await.6

An event without an `on` block has no effect.

```ayaz
await door.open()
   on creaked
      bell.ring()
   end on
bell.rest()
```

```
0.0  > door.knocked
0.0  door.open()
1.0  > door.open() tells stuck
3.0  > door.open() is done
3.0  bell.rest()
3.0  [Example flawless]
```

### await.7

Behind `on` there must be an event that this command can tell.

```ayaz
await door.open()
   on knocked
      bell.ring()
   end on
```

```
error: Behind this 'on' stands what 'Door.open' tells of: creaked, stuck; not 'knocked'.
```

```ayaz
await door.close()
   on creaked
      bell.ring()
   end on
```

```
error: 'Door.close' tells of nothing on its way. What it may tell of stands in its 'fun', such as 'event opened', and below it 'end fun'.
```

## Waiting for a script

### await.8

Behind `await` there may be the name of a script and the name it has here, as behind `def`. The script starts at this line. The script that waits continues when it has ended.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
      await RingTwice ringing
      door.close()
   end work
end script

script RingTwice
   work
      bell.ring()
      wait short
      bell.ring()
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
0.0  bell.ring()
2.0  bell.ring()
2.0  [RingTwice flawless]
2.0  door.close()
2.0  [Example flawless]
```

Each name stands for one start. To run the same script once more, give the next one a name of its own.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await RingAndRest first
      await RingAndRest second
   end work
end script

script RingAndRest
   work
      bell.ring()
      wait short
   end work
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
2.0  [RingAndRest flawless]
2.0  bell.ring()
4.0  [RingAndRest flawless]
4.0  [Example flawless]
```

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await RingAndRest first
      await first
   end work
end script

script RingAndRest
   work
      bell.ring()
      wait short
   end work
end script
```

```
error: 'first' has been awaited already. To run it once more, start another one: await RingAndRest other_first.
```

### await.9

A task has started already, and only its name stands behind `await`. `await` waits for its end. If it has already ended, the script continues at once.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      task RingAndRest ringing
      door.open()
      wait long
      await ringing
      door.close()
   end work
end script

script RingAndRest
   work
      bell.ring()
      wait short
      bell.rest()
   end work
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
0.0  door.open()
2.0  bell.rest()
2.0  [RingAndRest flawless]
5.0  door.close()
5.0  [Example flawless]
```

### await.10

The result of the script that is awaited counts. If it is `failed`, the script is `failed` and stops here.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await Ring ringing
      door.open()
   end work
end script

script Ring
   work
      await bell.ring()
   end work
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
0.0  > bell.ring() is not done
0.0  [Ring failed]
     await bell.ring(): not done
0.0  [Example failed]
     await Ring ringing: failed
```

If it is `flawed`, the script continues, and is `flawed` as well.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await Ring ringing
      door.close()
   end work
end script

script Ring
   work
      bell.ring()
      wait short
   end work
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
1.0  > bell.ring() is not done
2.0  [Ring flawed]
     bell.ring(): not done
2.0  door.close()
2.0  [Example flawed]
     await Ring ringing: flawed
```

### await.11

An `on` block may name one or more results. If the script ended with a result that is named there, the block is done, and the result does not count for the script that waited.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await Ring ringing
         on flawed or failed
            door.open()
         end on
      door.close()
   end work
end script

script Ring
   work
      await bell.ring()
   end work
end script
```

```
0.0  > door.knocked
0.0  bell.ring()
0.0  > bell.ring() is not done
0.0  [Ring failed]
     await bell.ring(): not done
0.0  door.open()
0.0  door.close()
0.0  [Example flawless]
```

## Limits

### await.12

`within` must not stand behind a script. How long it may take stands in its own [ensure](ensure.md).

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      await Ring ringing within short
   end work
end script

script Ring
   work
      bell.ring()
   end work
end script
```

```
error: A script has no 'within' behind it. How long it may take stands in the 'ensure' of 'Ring'.
```

### await.13

`await` must not stand in `finally`.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
   finally
      await door.close()
   end finally
end script
```

```
error: 'finally' does not wait; it is done at once.
```

## Why it is so

- Whoever writes `await` needs what comes of it. The next line would build on something that is not there, so the script stops.
- Whoever does not need it leaves `await` out. Then nothing stops, and the result still says that something was not done.
- No command is forgotten. A script that ends while the engine is still trying to start could not say that all went well.
- The time of `within` belongs to the one who gives the command, because only he knows how long he can wait.
