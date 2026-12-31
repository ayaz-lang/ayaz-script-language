# `package`, `use`

`package` says where a file belongs. `use` brings something from another place.

## Syntax

```
package @<solution>.@<module>.<package>
use @<solution>.@<module>.<package>.<Name>
```

| Folder | It is called | Written |
|---|---|---|
| directly inside `src` | a solution | with `@` |
| directly inside a solution | a module | with `@` |
| every one below | a package | without `@` |

So a file in `src/house/garden/pond/` begins with `package @house.@garden.pond`.

## Where it is allowed

`package` stands in the first line of every file. The lines with `use` stand below it, above everything else.

## An address

### package.1

Every file must say its package, and it must be the same as its folders. The examples of this page have no folders, so here one sees only a file that is right.

```ayaz
package @house.@garden

type Pond
   fun fill()
end type
```

```
No errors.
```

### package.2

All files of one package see each other. They need no `use`.

```ayaz
package @house.@garden

type Bell
   event rang
   fun ring()
end type

def Bell bell

package @house.@garden

type Door
   fun open()
end type

def Door door

script Example
   trigger
      bell.rang
   end trigger
   work
      door.open()
   end work
end script
```

```
0.0  > bell.rang
0.0  door.open()
0.0  [Example flawless]
```

## From somewhere else

### package.3

What belongs to another module is brought with `use`, one name in each line. The address is always whole, also at home.

```ayaz
package @house.@bells

type Bell
   event rang
   fun ring()
end type

def Bell bell

package @house.@garden

use @house.@bells.bell

type Door
   fun open()
end type

def Door door

script Example
   trigger
      bell.rang
   end trigger
   work
      door.open()
   end work
end script
```

```
0.0  > bell.rang
0.0  door.open()
0.0  [Example flawless]
```

Without the solution it is no address.

```ayaz
package @house.@garden

use @bells.bell
```

```
error: An address is whole, and here the solution is missing: @house.@bells.bell.
```

### package.4

Without the `use` nobody knows the name.

```ayaz
package @house.@bells

type Bell
   event rang
   fun ring()
end type

def Bell bell

package @house.@garden

type Door
   fun open()
end type

def Door door

script Example
   trigger
      bell.rang
   end trigger
   work
      door.open()
   end work
end script
```

```
error: I do not know 'bell'. Write 'use @house.@bells.bell' at the top.
```

### package.5

What belongs to another solution is brought in the same way.

```ayaz
package @tools.@bells

type Bell
   event rang
   fun ring()
end type

def Bell bell

package @house.@garden

use @tools.@bells.bell

type Door
   fun open()
end type

def Door door

script Example
   trigger
      bell.rang
   end trigger
   work
      door.open()
   end work
end script
```

```
0.0  > bell.rang
0.0  door.open()
0.0  [Example flawless]
```

### package.6

A `use` that is not used is an error.

```ayaz
package @house.@bells

type Bell
   fun ring()
end type

package @house.@garden

use @house.@bells.Bell

type Door
   fun open()
end type
```

```
error: 'Bell' is not used here.
```

### package.7

Two modules must not need each other.

```ayaz
package @house.@bells

use @house.@garden.Door

type Bell
   fun ring_for(Door which)
end type

package @house.@garden

use @house.@bells.Bell

type Door
   fun hang_up(Bell which)
end type
```

```
error: @bells and @garden need each other. One of the two has to stand without the other.
```

### package.8

Inside a module everything may be brought with `use`: from above, from beside and from below. A thing, a type, a trait, a `const` and a `measure` do no work, so everybody may use them.

Here the closet uses the lamp of the room in which it stands.

```ayaz
package @house.@room

type Lamp
   fun shine()
end type

def Lamp lamp

package @house.@room.closet

use @house.@room.lamp

type Closet
   event opened
end type

def Closet closet

script LightUp
   trigger
      closet.opened
   end trigger
   work
      lamp.shine()
   end work
end script
```

```
0.0  > closet.opened
0.0  lamp.shine()
0.0  [LightUp flawless]
```

### package.9

Work goes only downwards; see [the ship](../ship.md). A script may start those of its own package, of the packages below it and of another module. It must not start one that lies above it or beside it.

```ayaz
package @house.@room

type Broom
   fun sweep()
end type

def Broom broom

script CleanTheRoom
   work
      broom.sweep()
   end work
end script

package @house.@room.closet

use @house.@room.CleanTheRoom

type Closet
   event opened
end type

def Closet closet

script Tidy
   trigger
      closet.opened
   end trigger
   work
      await CleanTheRoom cleaning
   end work
end script
```

```
error: 'CleanTheRoom' stands in @house.@room, and that does not lie inside @house.@room.closet. Work goes only downwards: a script starts what lies in its own package or below it. Give 'CleanTheRoom' a module of its own, and both can start it. Or let it wake up by itself, with a 'trigger'.
```

The other way round the room may start what lies in its closet:

```ayaz
package @house.@room.closet

type Closet
   fun shut()
end type

def Closet closet

script ShutIt
   work
      closet.shut()
   end work
end script

package @house.@room

use @house.@room.closet.ShutIt

type Room
   event left
end type

def Room room

script GoOut
   trigger
      room.left
   end trigger
   work
      await ShutIt shutting
   end work
end script
```

```
0.0  > room.left
0.0  closet.shut()
0.0  [ShutIt flawless]
0.0  [GoOut flawless]
```

### package.10

How a script has ended everybody may hear. To hear is no work.

```ayaz
package @house.@room

type Broom
   event taken
   fun sweep()
end type

def Broom broom

script CleanTheRoom
   trigger
      broom.taken
   end trigger
   work
      broom.sweep()
   end work
end script

package @house.@room.closet

use @house.@room.CleanTheRoom

type Closet
   fun shut()
end type

def Closet closet

script ShutIt
   trigger
      CleanTheRoom flawless
   end trigger
   work
      closet.shut()
   end work
end script
```

```
0.0  > broom.taken
0.0  broom.sweep()
0.0  [CleanTheRoom flawless]
0.0  closet.shut()
0.0  [ShutIt flawless]
```

## Why it is so

- The first line is the identity card of a file. One knows where it belongs even when one sees it alone, in a mail or on a page.
- One name in each line shows at once what a file needs from others. When the list gets long, the file does too much.
- If two modules need each other, they are really one. The rule says so before it hurts.
- Whoever starts something owns it. If a leaf could give work to the trunk, and the trunk to the leaf, nobody could say any more who begins. To look at a lamp makes no such ring, so it is free.
