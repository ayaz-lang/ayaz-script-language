# `const`

Gives a name to a value that never changes.

## Syntax

```
const <Type> <name> <value>
```

The type is `Number`, `Time` or `Text`. A time is written with its unit: `.millisecond`, `.second`, `.minute`, `.hour` or `.day`. A text stands in quotes.

## Where it is allowed

At the edge of a file, outside of everything else.

## Declarations for the examples

```ayaz
type Kettle
   event switched_on
   fun Number degrees()
   fun boil()
   fun stop()
end type

type Cook
   fun say(Text what)
end type

def Kettle kettle
def Cook cook

const Number hot_enough 90
const Time brewing 3.minute
const Text tea_is_ready "The tea is ready."
```

## Values

### const.1

A `const` is known before anything runs, and it never changes. Wherever its name stands, its value is meant.

```ayaz
script Example
   trigger
      kettle.switched_on
   end trigger
   work
      await kettle.boil()
      wait brewing
      cook.say(tea_is_ready)
   end work
end script
```

```
0.0  > kettle.switched_on
0.0  kettle.boil()
60.0  > kettle.boil() is done
240.0  cook.say("The tea is ready.")
240.0  [Example flawless]
```

### const.2

In a script a value must have a name. A bare number says how much, but not what it is for.

```ayaz
script Example
   trigger
      kettle.switched_on
   end trigger
   work
      if kettle.degrees() > 90 then
         kettle.stop()
      end if
   end work
end script
```

```
error: No bare number here. Give it a name with a constant (const).
```



```ayaz
script Example
   trigger
      kettle.switched_on
   end trigger
   work
      if kettle.degrees() > hot_enough then
         kettle.stop()
      end if
   end work
end script
```

```
0.0  > kettle.degrees() 95
0.0  > kettle.switched_on
0.0  kettle.stop()
0.0  [Example flawless]
```

### const.3

Only zero needs no name.

```ayaz
script Example
   trigger
      kettle.switched_on
   end trigger
   work
      if kettle.degrees() > 0 then
         kettle.stop()
      end if
   end work
end script
```

```
0.0  > kettle.degrees() 95
0.0  > kettle.switched_on
0.0  kettle.stop()
0.0  [Example flawless]
```

### const.4

The value must be what the line says that it is. A time needs its unit.

```ayaz
const Time brewing 3
```

```
error: A time is written with its unit, such as 5.second.
```



```ayaz
const Number brewing 3.minute
```

```
error: 3.minute is a time: const Time brewing 3.minute
```

How often is no time. The number stands alone, and gets its `turn` where it is used; see [repeat.5](repeat.md#repeat5).

```ayaz
const Time stir_count 3.turn
```

```
error: A turn is no time, it says how often: const Number stir_count 3, and where it is used: repeat stir_count.turn
```

A time has one unit. Two times are added in a [measure](measure.md).

```ayaz
const Time baking 1.hour 30.minute
```

```
error: One time has one unit. Give each its own constant (const), and add them: measure Time all_of_it from one + other
```

```ayaz
const Number hot_enough "ninety"
```

```
error: A number stands here, not a text.
```

### const.5

Between the name and the value there is no sign. Nothing is assigned here.

```ayaz
const Number hot_enough = 90
```

```
error: Nothing stands in between: const Number hot_enough and then the value.
```

### const.6

A `const` that nobody uses is an error.

```ayaz
const Number hot_enough 90
```

```
error: 'hot_enough' is never used. Use it, or take this line away.
```

## Text

### const.7

A text ends at the next quote, also many lines later. A quote inside a text is written twice.

```ayaz
type Cook
   event asked
   fun say(Text what)
end type

def Cook cook

const Text answer "He said ""soon"" and went on."

script Example
   trigger
      cook.asked
   end trigger
   work
      cook.say(answer)
   end work
end script
```

```
0.0  > cook.asked
0.0  cook.say("He said "soon" and went on.")
0.0  [Example flawless]
```

## Why it is so

- `const Number hot_enough 90` is read as "`hot_enough` is 90". The name is the value, so nothing stands between them.
- A value that is worked out, or that the host tells, is a [measure](measure.md). There a `from` stands in between.
- When the number has a name, it is changed in one place, and everybody can read why it is there.
