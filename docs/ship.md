# The ship: who gives orders to whom

This is about folders, and about orders. It takes five minutes.

Think of a ship. There is a captain. Below him is the mate, who has the deck. Below the mate is a sailor, high up in the mast. Each folder lies inside the one above it:

```
ship/                  the captain
   deck/               the mate
      mast/            the sailor
```

On a ship everybody has to know who gives the orders. Here are the six rules.

## 1. The bell is there for all

The bell belongs to the ship. It gives no orders, it only hangs there. So everybody may use it, the sailor too. He says at the top what he wants: `use @sea.@ship.bell`.

```ayaz
package @sea.@ship

type Bell
   fun ring()
end type

def Bell bell

package @sea.@ship.deck.mast

use @sea.@ship.bell

type Sky
   event land_seen
end type

def Sky sky

script CallLand
   trigger
      sky.land_seen
   end trigger
   work
      bell.ring()
   end work
end script
```

```
0.0  > sky.land_seen
0.0  bell.ring()
0.0  [CallLand flawless]
```

It is the same with a `type`, a `trait`, a `const` and a `measure`. None of them works, so everybody may use them.

## 2. Orders go down

The captain says "Set the sails", and waits until it is done.

```ayaz
package @sea.@ship.deck

type Sail
   fun hoist()
end type

def Sail sail

script SetTheSails
   work
      sail.hoist()
   end work
end script

package @sea.@ship

use @sea.@ship.deck.SetTheSails

type Harbour
   event gate_opened
end type

def Harbour harbour

script LeaveTheHarbour
   trigger
      harbour.gate_opened
   end trigger
   work
      await SetTheSails sailing
   end work
end script
```

```
0.0  > harbour.gate_opened
0.0  sail.hoist()
0.0  [SetTheSails flawless]
0.0  [LeaveTheHarbour flawless]
```

## 3. No order goes up

The sailor sees a storm. He cannot say to the captain "Turn back".

```ayaz
package @sea.@ship

type Wheel
   fun turn()
end type

def Wheel wheel

script TurnBack
   work
      wheel.turn()
   end work
end script

package @sea.@ship.deck.mast

use @sea.@ship.TurnBack

type Sky
   event storm_seen
end type

def Sky sky

script LookOut
   trigger
      sky.storm_seen
   end trigger
   work
      await TurnBack turning
   end work
end script
```

```
error: 'TurnBack' stands in @sea.@ship, and that does not lie inside @sea.@ship.deck.mast. Work goes only downwards: a script starts what lies in its own package or below it. Give 'TurnBack' a module of its own, and both can start it. Or let it wake up by itself, with a 'trigger'.
```

## 4. But he may report

The sailor says what he sees, and the captain decides. What a script reports stands in its `output`.

```ayaz
package @sea.@ship.deck.mast

type Sky
   fun Number wind()
end type

def Sky sky

measure Number wind_now from sky.wind()

script LookOut
   work
      wait one_look
   end work
   output
      Number wind from wind_now
   end output
end script

const Time one_look 2.second

package @sea.@ship

use @sea.@ship.deck.mast.LookOut

type Wheel
   event let_go
   fun turn()
end type

def Wheel wheel

const Number too_much 8

script KeepWatch
   trigger
      wheel.let_go
   end trigger
   work
      await LookOut looking
      if looking.wind > too_much then
         wheel.turn()
      end if
   end work
end script
```

```
0.0  > sky.wind() 9
1.0  > wheel.let_go
3.0  [LookOut flawless]
3.0  wheel.turn()
3.0  [KeepWatch flawless]
```

The sailor has told the wind, and not what to do about it.

## 5. When the captain falls out, the mate takes over

Everybody may hear how a script has ended. So the mate can listen for the moment in which the captain cannot go on.

```ayaz
package @sea.@ship

type Wheel
   event let_go
   fun turn()
   fun hold()
end type

def Wheel wheel

script Steer
   trigger
      wheel.let_go
   end trigger
   work
      await wheel.turn()
   end work
end script

package @sea.@ship.deck

use @sea.@ship.Steer
use @sea.@ship.wheel

script TakeOver
   trigger
      Steer failed
   end trigger
   work
      wheel.hold()
   end work
end script
```

```
0.0  > wheel.let_go
0.0  wheel.turn()
1.0  > wheel.turn() is not done
1.0  [Steer failed]
     await wheel.turn(): not done
1.0  wheel.hold()
1.0  [TakeOver flawless]
```

Nobody has given him an order. He has heard it, and he knows his duty.

## 6. The captain's letters

Everybody sees everything on the ship, but for one case. In front of what is only his, the captain writes `secret`:

```ayaz
package @sea.@ship

type Letter
   fun read()
end type

secret def Letter letter

type Captain
   event sat_down
end type

def Captain captain

script ReadTheMail
   trigger
      captain.sat_down
   end trigger
   work
      letter.read()
   end work
end script

package @sea.@ship.deck

use @sea.@ship.letter

type Mate
   event got_curious
end type

def Mate mate

script Peek
   trigger
      mate.got_curious
   end trigger
   work
      letter.read()
   end work
end script
```

```
error: 'letter' is a secret of its page in @sea.@ship. Only that page may use it.
```

Not even an admiral may look in. There is no rank for a secret: it stays on the page on which it stands.

It is a sign on the door, and no lock. Whoever opens the file reads it. So a password never stands in a script.

(This rule is still a thought that we try out. It [may change](next.md#a-secret).)

## Three ways to give an order

The captain leaves the harbour. He may give his orders in three ways, and each time something else happens.

| The captain says | In Ayaz |
|---|---|
| "Set the sail!", and goes on at once | `sail.hoist()` |
| "Set the sail, and I wait until it is up" | `await sail.hoist()` |
| "You keep the lookout, while I steer" | `task LookOut looking` |

**Say it, and go on.** The sail goes up slowly, and the bell rings at once:

```ayaz
package @sea.@ship

type Harbour
   event gate_opened
end type

type Sail
   fun hoist()
end type

type Bell
   fun ring()
end type

def Harbour harbour
def Sail sail
def Bell bell

script LeaveTheHarbour
   trigger
      harbour.gate_opened
   end trigger
   work
      sail.hoist()
      bell.ring()
   end work
end script
```

```
0.0  > harbour.gate_opened
0.0  sail.hoist()
0.0  bell.ring()
4.0  > sail.hoist() is done
4.0  [LeaveTheHarbour flawless]
```

The script is over only when the sail is up. No order is forgotten.

**Say it, and wait.** Now the bell rings when the sail is up:

```ayaz
package @sea.@ship

type Harbour
   event gate_opened
end type

type Sail
   fun hoist()
end type

type Bell
   fun ring()
end type

def Harbour harbour
def Sail sail
def Bell bell

script LeaveTheHarbour
   trigger
      harbour.gate_opened
   end trigger
   work
      await sail.hoist()
      bell.ring()
   end work
end script
```

```
0.0  > harbour.gate_opened
0.0  sail.hoist()
4.0  > sail.hoist() is done
4.0  bell.ring()
4.0  [LeaveTheHarbour flawless]
```

Whoever waits needs what comes of it. If the sail cannot be set, he stops here, and the script is `failed`.

**Let somebody do it beside you.** The lookout goes on as long as the captain needs him. When the captain has ended, the lookout comes down too, and rings the bell:

```ayaz
package @sea.@ship

type Harbour
   event gate_opened
end type

type Bell
   fun ring()
end type

def Harbour harbour
def Bell bell

type Sky
   fun look_at()
end type

def Sky sky

const Time a_while 2.second
const Time long_way 5.second

script LookOut
   work
      repeat
         sky.look_at()
         wait a_while
      end repeat
   end work
   finally
      bell.ring()
   end finally
end script

script LeaveTheHarbour
   trigger
      harbour.gate_opened
   end trigger
   work
      task LookOut looking
      wait long_way
   end work
end script
```

```
0.0  > harbour.gate_opened
0.0  sky.look_at()
2.0  sky.look_at()
4.0  sky.look_at()
5.0  bell.ring()
5.0  [LookOut flawless]
5.0  [LeaveTheHarbour flawless]
```

How to choose:

- Do I need it for my next line? `await`.
- Shall it go on beside me? `task`.
- Neither? Then only say it.

## Why it is so

In the evening something is only half done. Somebody asks: "Who gave this order?" If orders go only down, one goes up step by step and finds him.

If the captain gives orders to the sailor, and the sailor to the captain, one goes round and round, and there is no answer. No ship comes home like that.

## In one line

**Everybody sees, everybody hears, everybody reports. But an order goes only down, and a secret goes nowhere.**

Exactly: [package](rules/package.md), [secret](rules/secret.md), [output](rules/output.md), [await](rules/await.md), [task](rules/task.md), and in the law [L27](law.md#l27-work-goes-downwards).
