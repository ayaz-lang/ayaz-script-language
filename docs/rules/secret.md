# `secret`

Says that only the page on which it stands may use something.

> **This is a thought, and not the last word.** We have made it very simple: one word, one page, no rank. It may be that this is too simple. The word may change, it may mean something else one day, or it may go away altogether. Whoever has a better thought, please bring it; the questions that are open stand in [next](../next.md#a-secret).

## Syntax

```
secret <declaration>
```

## Where it is allowed

At the edge of a file, in front of `type`, `trait`, `def`, `const`, `measure` and `script`.

## Who sees it

### secret.1

On its own page a secret is used as everything else.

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
```

```
0.0  > captain.sat_down
0.0  letter.read()
0.0  [ReadTheMail flawless]
```

### secret.2

Nobody else sees it. It makes no difference whether the other page lies above, below or beside it.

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

### secret.3

Another page of the same package does not see it either. What all of them need is no secret.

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

package @sea.@ship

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
error: I do not know 'letter'. 'letter' is a secret of its page in @sea.@ship. Only that page may use it.
```

### secret.4

What a script does with its own secret, everybody may see. Here the mate hears that the captain has read his letter, and not what stands in it.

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

use @sea.@ship.ReadTheMail

type Mate
   fun knock()
end type

def Mate mate

script AskTheCaptain
   trigger
      ReadTheMail flawless
   end trigger
   work
      mate.knock()
   end work
end script
```

```
0.0  > captain.sat_down
0.0  letter.read()
0.0  [ReadTheMail flawless]
0.0  mate.knock()
0.0  [AskTheCaptain flawless]
```

## Limits

### secret.5

Behind `secret` there must be a declaration that has a name.

```ayaz
package @sea.@ship

secret use @sea.@harbour.Boat
```

```
error: Behind 'secret' stands what is kept: type, trait, def, const, measure or script.
```

### secret.6

A secret that its own page does not use is an error, also when it is a `type`, a `trait` or a `script`. Nobody else could ever use it.

```ayaz
package @sea.@ship

type Rudder
   fun turn()
end type

def Rudder rudder

secret script TurnRound
   work
      rudder.turn()
   end work
end script
```

```
error: 'TurnRound' is never used. Use it, or take this line away.
```

### secret.7

A secret `script` with a `trigger` wakes up by itself, as every other one. Only nobody can listen for its end.

```ayaz
package @sea.@ship

type Rudder
   event stuck
   fun turn()
end type

def Rudder rudder

secret script TurnRound
   trigger
      rudder.stuck
   end trigger
   work
      rudder.turn()
   end work
end script
```

```
0.0  > rudder.stuck
0.0  rudder.turn()
0.0  [TurnRound flawless]
```

## Why it is so

- Everybody sees everything, as long as nobody says otherwise. So the word stands only where it matters, and whoever reads it knows: somebody means it.
- There is no rank that opens a secret. If the one above could look in, there would be a ladder of those who may, and each step would be one more place where it gets out.
- It keeps away accidents, and no thieves. It is a sign on the door: "This is mine, leave it alone." The file lies open, and the host sees everything too. A password never stands in a script.
- Whoever changes a secret has to look only at one page, because nobody else can hang on it.
