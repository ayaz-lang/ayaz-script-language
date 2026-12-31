# `on`

Says what is done when something comes back: how a script has ended, or what a command tells on its way.

## Syntax

```
await <Script> <name>
   on <result>
      ...
   end on
```

```
await <command>
   on <event>
      ...
   end on
```

A result is `flawless`, `flawed` or `failed`, or two of them joined with `or`.

## Where it is allowed

Below [await](await.md), one step further in, and in [finally](finally.md).

## Declarations for the examples

```ayaz
type Horse
   event thirsty
   fun drink()
      event bent
      event drank
   end fun
end type

type Rider
   fun wave()
   fun cheer()
   fun call_for_help()
end type

def Horse horse
def Rider rider
```

## What a command tells

### on.1

What a command may tell on its way stands inside its `fun`. Whoever awaits the command answers with `on`. The command goes on meanwhile.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await horse.drink()
         on bent
            rider.wave()
         end on
      rider.cheer()
   end work
end script
```

```
0.0  > horse.thirsty
0.0  horse.drink()
1.0  > horse.drink() tells bent
1.0  rider.wave()
4.0  > horse.drink() is done
4.0  rider.cheer()
4.0  [Example flawless]
```

### on.2

An event is not the end. The script continues below only when the command is done. The host may tell the same event several times.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await horse.drink()
         on drank
            rider.cheer()
         end on
      rider.wave()
   end work
end script
```

```
0.0  > horse.thirsty
0.0  horse.drink()
1.0  > horse.drink() tells drank
1.0  rider.cheer()
2.0  > horse.drink() tells drank
2.0  rider.cheer()
3.0  > horse.drink() is done
3.0  rider.wave()
3.0  [Example flawless]
```

### on.3

What nobody asks for passes by. That is no failure.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await horse.drink()
      rider.cheer()
   end work
end script
```

```
0.0  > horse.thirsty
0.0  horse.drink()
1.0  > horse.drink() tells bent
2.0  > horse.drink() is done
2.0  rider.cheer()
2.0  [Example flawless]
```

### on.4

Only what the command can tell may stand there.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await horse.drink()
         on slept
            rider.wave()
         end on
   end work
end script
```

```
error: Behind this 'on' stands what 'Horse.drink' tells of: bent, drank; not 'slept'.
```

## How a script has ended

### on.5

Below `await` with a script, `on` names a result. Only the block with the right result is done.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await GiveWater water
         on flawless
            rider.cheer()
         end on
         on failed
            rider.call_for_help()
         end on
   end work
end script

script GiveWater
   work
      await horse.drink()
   end work
end script
```

```
0.0  > horse.thirsty
0.0  horse.drink()
1.0  > horse.drink() is done
1.0  [GiveWater flawless]
1.0  rider.cheer()
1.0  [Example flawless]
2.0  > horse.thirsty
2.0  horse.drink()
3.0  > horse.drink() breaks off: the bucket is empty
3.0  [GiveWater failed]
     await horse.drink(): the bucket is empty
3.0  rider.call_for_help()
3.0  [Example flawless]
```

### on.6

A result that has an `on` is dealt with. The script goes on as if nothing had happened. Without the `on` it would be `failed` too.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await GiveWater water
      rider.wave()
   end work
end script

script GiveWater
   work
      await horse.drink()
   end work
end script
```

```
0.0  > horse.thirsty
0.0  horse.drink()
1.0  > horse.drink() breaks off: the bucket is empty
1.0  [GiveWater failed]
     await horse.drink(): the bucket is empty
1.0  [Example failed]
     await GiveWater water: failed
```

### on.7

`on flawless or flawed` is one block for two results. Every result may stand there only once.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await GiveWater water
         on flawless or flawed
            rider.wave()
         end on
         on flawed
            rider.call_for_help()
         end on
   end work
end script

script GiveWater
   work
      await horse.drink()
   end work
end script
```

```
error: 'flawed' stands here twice.
```

### on.8

There must be no `on` inside an `on`.

```ayaz
script Example
   trigger
      horse.thirsty
   end trigger
   work
      await GiveWater water
         on failed
            await horse.drink()
               on bent
                  rider.wave()
               end on
         end on
   end work
end script

script GiveWater
   work
      await horse.drink()
   end work
end script
```

```
error: No 'on' inside an 'on'; that part gets a script of its own.
```

## Why it is so

- `if` asks how things are now. `on` answers what comes back. So one sees at the first word which of the two it is.
- An `on` stands below the line that it belongs to. Nobody has to look for the place where an answer is dealt with.
