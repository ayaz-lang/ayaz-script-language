# `event`, `when`

`event` names something that can happen to a thing. `when` says when it happens, or when a command may be given.

## Syntax

```
event <name>
event <name> when <condition>
event <name> when <command>() <result>
fun <command>() when <condition>
```

## Where it is allowed

`event` stands in a `type` or a `trait`, and inside a `fun`; see [on](on.md). `when` stands behind an `event` or a command, in a `type` or a `trait`.

## Declarations for the examples

```ayaz
const Number soft_touch 1

type Door
   fun Number knock_force()
   fun Bool is_open()
   event slammed
   event knocked when knock_force() > soft_touch
   event stuck when open() flawed
   fun open() when not is_open()
end type

type Bell
   fun ring()
end type

def Door door
def Bell bell
```

## An event of the host

### event.1

An event without `when` is told by the host. It is over in the moment in which it happens.

```ayaz
script Example
   trigger
      door.slammed
   end trigger
   work
      bell.ring()
   end work
end script
```

```
1.0  > door.slammed
1.0  bell.ring()
1.0  [Example flawless]
```

> **Take care.** Ayaz believes the host and checks nothing. What has to be true at the same time, a script asks behind `and`; see [trigger.3](trigger.md#trigger3).

### event.2

An event has no parentheses, and it brings nothing with it. It only says that it happened.

```ayaz
type Door
   event slammed()
end type
```

```
error: An event has no parentheses. It takes nothing, it only says that it happened: slammed
```

## An event that follows by itself

### event.3

An event with `when` happens in the moment in which its condition *becomes* true. While it stays true, nothing happens.

Here the door counts as knocked only when somebody knocks hard enough. At 1.0 it was too soft. At 3.0 the hand is still on the door, so that is no new knock.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  > door.knock_force() 0
1.0  > door.knock_force() 1
2.0  > door.knock_force() 5
2.0  bell.ring()
2.0  [Example flawless]
3.0  > door.knock_force() 7
4.0  > door.knock_force() 0
5.0  > door.knock_force() 5
5.0  bell.ring()
5.0  [Example flawless]
```

### event.4

The host must not tell an event that has a `when`. Otherwise two would decide, and they could disagree.

```ayaz
script Example
   trigger
      door.knocked
   end trigger
   work
      bell.ring()
   end work
end script
```

```
1.0  > door.knocked
1.0  refused: Nobody tells of 'door.knocked'. It follows by itself, when knock_force() > soft_touch.
```

### event.5

Behind `when` may stand how a command of the same type has ended: `flawless`, `flawed` or `failed`.

```ayaz
script Example
   trigger
      door.slammed
   end trigger
   work
      door.open()
   end work
end script

script CallForHelp
   trigger
      door.stuck
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  > not door.is_open()
0.0  > door.slammed
0.0  door.open()
1.0  > door.open() is not done
1.0  [Example flawed]
     door.open(): not done
1.0  bell.ring()
1.0  [CallForHelp flawless]
```

### event.6

Behind `when` a type speaks only of itself. Its own questions stand there without a name in front. Beside them only a `const` may stand there.

```ayaz
type Bell
   fun Bool is_loud()
end type

type Door
   event disturbed when bell.is_loud()
end type

def Bell bell
```

```
error: A type knows only itself. Behind 'when' stand its own questions, such as is_open(), and a constant (const); not 'bell'.
```

## When a command may be given

### event.7

A command with `when` may be given only while the condition is true. If it is not, the host never hears of the command, and the script is `failed`.

```ayaz
script Example
   trigger
      door.slammed
   end trigger
   work
      door.open()
      bell.ring()
   end work
end script
```

```
0.0  > door.is_open()
0.0  > door.slammed
0.0  [Example failed]
     door.open(): door.open() can only be given when not is_open()
```

### event.8

A question must not have a `when`. One may ask at any time.

```ayaz
type Door
   fun Bool is_open()
   fun Bool is_locked() when not is_open()
end type
```

```
error: One may ask at any time. 'when' stands behind a command, which can be given only then, or behind an event, which happens then.
```

## Why it is so

- When a knock counts is a matter of the door. So it is said once, at the door, and ten scripts that listen to it need not repeat it.
- An event is over when it has happened. Whoever wants to ask later needs a question; see [trigger](trigger.md).
- A command that cannot be given now is a mistake in the script. To leave it out in silence would hide it.
