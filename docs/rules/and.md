# `and`, `or`, `xor`, `not`

Join several conditions, or turn one round.

## Syntax

```
<condition> and <condition>
<condition> or <condition>
<condition> xor <condition>
not <condition>
```

| Written | True when |
|---|---|
| `a and b` | both are true |
| `a or b` | at least one is true |
| `a xor b` | exactly one is true |
| `not a` | `a` is not true |

Comparisons are written with `=`, `<>`, `>`, `<`, `>=` and `<=`. The sign `<>` means "not equal".

## Where it is allowed

Wherever a condition stands: in [trigger](trigger.md), behind [if](if.md), `until`, `when` and `where`.

## Declarations for the examples

```ayaz
type Door
   event knocked
   fun Bool is_open()
   fun Bool is_locked()
   fun Number guests()
   fun open()
   fun close()
end type

type Window
   fun Bool is_open()
end type

type Bell
   event rang
   fun ring()
end type

def Door door
def Window window
def Bell bell

const Number seats 6
```

## Joining

### and.1

With `and` both must be true.

```ayaz
if door.is_open() and window.is_open() then
   bell.ring()
end if
```

```
0.0  > not window.is_open()
0.0  > door.is_open()
1.0  > door.knocked
1.0  [Example flawless]
2.0  > window.is_open()
3.0  > door.knocked
3.0  bell.ring()
3.0  [Example flawless]
```

### and.2

With `or` one is enough. Both may be true as well.

```ayaz
if door.is_open() or window.is_open() then
   bell.ring()
end if
```

```
0.0  > not window.is_open()
0.0  > not door.is_open()
1.0  > door.knocked
1.0  [Example flawless]
2.0  > window.is_open()
3.0  > door.knocked
3.0  bell.ring()
3.0  [Example flawless]
4.0  > door.is_open()
5.0  > door.knocked
5.0  bell.ring()
5.0  [Example flawless]
```

### and.3

With `xor` exactly one must be true. If both are true, it is a no.

```ayaz
if door.is_open() xor window.is_open() then
   bell.ring()
end if
```

```
0.0  > not door.is_open()
0.0  > window.is_open()
1.0  > door.knocked
1.0  bell.ring()
1.0  [Example flawless]
2.0  > door.is_open()
3.0  > door.knocked
3.0  [Example flawless]
```

### and.4

`not` belongs only to what stands right behind it. With parentheses it belongs to all that is inside.

In both examples the door is open and the window is closed. The first one asks: is the door closed, and the window open? The second one asks: is it so that not both are open?

```ayaz
if not door.is_open() and window.is_open() then
   bell.ring()
end if
```

```
0.0  > door.is_open()
1.0  > door.knocked
1.0  [Example flawless]
```



```ayaz
if not (door.is_open() and window.is_open()) then
   bell.ring()
end if
```

```
0.0  > not window.is_open()
0.0  > door.is_open()
1.0  > door.knocked
1.0  bell.ring()
1.0  [Example flawless]
```

## Limits

### and.5

Two different words must not stand side by side without parentheses. So nobody has to know which one goes first.

```ayaz
if door.is_open() and window.is_open() or door.is_locked() then
   bell.ring()
end if
```

```
error: 'and' and 'or' stand here together. Which one goes first? Say it with parentheses: a and (b or c).
```



```ayaz
if door.is_open() and (window.is_open() or door.is_locked()) then
   bell.ring()
end if
```

```
0.0  > not window.is_open()
0.0  > door.is_open()
0.0  > door.is_locked()
1.0  > door.knocked
1.0  bell.ring()
1.0  [Example flawless]
```

### and.6

`xor` stands between two conditions only.

```ayaz
if door.is_open() xor window.is_open() xor door.is_locked() then
   bell.ring()
end if
```

```
error: 'xor' stands between two: one of them, and not both. For more of them count with 'measure', and compare it with one.
```

### and.7

`not` must not stand in front of a comparison. There is a sign for each of them.

```ayaz
if not door.guests() < seats then
   door.close()
end if
```

```
error: Turn the sign round instead: <> for =, <= for >, >= for <.
```



```ayaz
if door.guests() >= seats then
   door.close()
end if
```

```
0.0  > door.guests() 6
0.0  > door.knocked
0.0  door.close()
0.0  [Example flawless]
```

### and.8

Two events must not be joined with `and`, because events come in one by one.

```ayaz
script Example
   trigger
      door.knocked and bell.rang
   end trigger
   work
      door.open()
   end work
end script
```

```
error: Events come in one by one, so two of them are never there together. If both have to happen, wait for the second one in a line of its own in 'work': wait until bell.rang. If one of them is enough, write 'or'.
```

### and.9

`=` compares. It changes nothing, so one sign is enough.

```ayaz
if door.guests() = 0 then
   door.close()
end if
```

```
0.0  > door.guests() 0
0.0  > door.knocked
0.0  door.close()
0.0  [Example flawless]
```

## Why it is so

- Every programmer has learned by heart at some time that `and` goes before `or`, and has got it wrong at some time. Here one sees it.
- `a >= b` is shorter than `not a < b`, and nobody has to turn it round in the head.
