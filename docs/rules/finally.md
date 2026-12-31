# `finally`

What a script does at its end, however it went.

## Syntax

```
finally
   ...
end finally
```

```
finally
   on <result>
      ...
   end on
end finally
```

## Where it is allowed

In a script, below `work` and `output`, above `ensure`.

## Declarations for the examples

```ayaz
type Oven
   event filled
   fun bake()
   fun switch_off()
end type

type Cook
   fun serve()
   fun say_sorry()
end type

def Oven oven
def Cook cook

const Time too_long 60.minute
const Time cooling 5.minute
```

## At the end

### finally.1

When `work` is over, `finally` is done.

```ayaz
script Example
   trigger
      oven.filled
   end trigger
   work
      await oven.bake()
      cook.serve()
   end work
   finally
      oven.switch_off()
   end finally
end script
```

```
0.0  > oven.filled
0.0  oven.bake()
30.0  > oven.bake() is done
30.0  cook.serve()
30.0  oven.switch_off()
30.0  [Example flawless]
```

### finally.2

If the script is `failed`, the rest of `work` is left out, but not `finally`. So the oven is never left on.

```ayaz
script Example
   trigger
      oven.filled
   end trigger
   work
      await oven.bake()
      cook.serve()
   end work
   finally
      oven.switch_off()
   end finally
end script
```

```
0.0  > oven.filled
0.0  oven.bake()
30.0  > oven.bake() breaks off: no gas
30.0  oven.switch_off()
30.0  [Example failed]
     await oven.bake(): no gas
```

### finally.3

The same holds when the time from `ensure` is over, and when a [task](task.md) is stopped because its owner has ended.

```ayaz
script Example
   trigger
      oven.filled
   end trigger
   work
      await oven.bake()
   end work
   finally
      oven.switch_off()
   end finally
   ensure
      within too_long
   end ensure
end script
```

```
0.0  > oven.filled
0.0  oven.bake()
0.0  > oven.bake() takes for ever
3600.0  oven.switch_off()
3600.0  [Example failed]
     within too_long: not over after 3600 seconds. Still open: await oven.bake()
```

### finally.4

With `on` something is done only for one result. Here it is the result of the script itself.

```ayaz
script Example
   trigger
      oven.filled
   end trigger
   work
      await oven.bake()
      cook.serve()
   end work
   finally
      oven.switch_off()
      on failed
         cook.say_sorry()
      end on
   end finally
end script
```

```
0.0  > oven.filled
0.0  oven.bake()
30.0  > oven.bake() is done
30.0  cook.serve()
30.0  oven.switch_off()
30.0  [Example flawless]
40.0  > oven.filled
40.0  oven.bake()
50.0  > oven.bake() breaks off: no gas
50.0  oven.switch_off()
50.0  cook.say_sorry()
50.0  [Example failed]
     await oven.bake(): no gas
```

### finally.5

In `finally` nothing may be waited for: no `wait` and no `await`.

```ayaz
script Example
   trigger
      oven.filled
   end trigger
   work
      await oven.bake()
   end work
   finally
      wait cooling
      oven.switch_off()
   end finally
end script
```

```
error: 'finally' does not wait; it is done at once.
```

### finally.6

The script is over only when the commands of `finally` are done.

```ayaz
script Example
   trigger
      oven.filled
   end trigger
   work
      await oven.bake()
   end work
   finally
      oven.switch_off()
   end finally
end script
```

```
0.0  > oven.filled
0.0  oven.bake()
30.0  > oven.bake() is done
30.0  oven.switch_off()
32.0  > oven.switch_off() is done
32.0  [Example flawless]
```

## Why it is so

- Whoever begins something has to be sure that it is ended, also when something goes wrong in between. There is one place for it, and nobody can forget one of the ways out.
- Somebody whose time is over must not wait any longer. That is why `finally` does not wait.
