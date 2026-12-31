# `intent`

Says what a script is there for, in words for people.

## Syntax

```
intent
   "<a wish>"
   "<another wish>"
end intent
```

## Where it is allowed

In a script, as its first part.

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun open()
   fun close()
end type

def Door door

const Time short_break 2.second
```

## Rules

### intent.1

An `intent` never runs. It changes nothing in what the script does.

```ayaz
script Example
   intent
      "Nobody has to stand in the rain."
      "The door does not stay open."
   end intent
   trigger
      door.knocked
   end trigger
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
2.0  [Example flawless]
```

### intent.2

It may be written in any language.

```ayaz
script Example
   intent
      "Kimse yağmurda beklemesin."
   end intent
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
end script
```

```
0.0  > door.knocked
0.0  door.open()
0.0  [Example flawless]
```

### intent.3

Every wish must stand in quotes.

```ayaz
script Example
   intent
      Nobody has to stand in the rain.
   end intent
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
end script
```

```
error: A text in quotes stands here, not 'Nobody'.
```

### intent.4

It must stand above all the other parts.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   intent
      "Nobody has to stand in the rain."
   end intent
   work
      door.open()
   end work
end script
```

```
error: 'intent' does not stand here. The order is intent, trigger, input, work, output, finally, ensure.
```

## Why it is so

- `work` says what happens. Nobody can read from it *why*. Whoever opens the script a year later, a person or an AI, finds the reason here.
- The `intent` belongs to the person. If it and `work` do not agree, `work` is wrong.
