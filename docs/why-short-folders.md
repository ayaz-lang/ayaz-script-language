# Why a module has one word

Whoever comes from .NET, or from Java, gives his folders long names. This page tells why a module in Ayaz has only one word, and a solution may have more. Alper asked it himself on 30 December 2026, with a project of his own in mind, and this is what came out.

## The two ways

A castle has a town. In .NET the folders would look like this:

```
castle.server/
   castle.server.module.town/
      Gate.ayaz
```

In Ayaz they look like this:

```
castle.server/
   town/
      Gate.ayaz
```

## Why .NET writes it all

There every project becomes a file, and all of these files are thrown into one drawer. A file with the name `Town.dll` would not say whose town it is, and the next `Town.dll` would lie on top of it. So a name has to carry its whole origin with it.

## Why Ayaz need not

Here nothing is thrown into a drawer. The address goes with every page, and each part of it says one thing:

| Of `castle.server.module.town` | In `@castle.server.@town` it is said by |
|---|---|
| `castle.server` | the solution, in front of the second `@` |
| `module` | the second `@` itself: what stands behind it is a module |
| `town` | the module |

Only `town` is news. With the long name the address would say the same thing twice: `@castle.server.@castle.server.module.town`.

## Why no dots in a module

A solution may have dots, because the second `@` shows where it ends. Behind it, a dot goes into the next folder. With dots in a module, nobody could say what this is:

```
use @castle.server.@town.market.Lamp
```

Is it the folder `market` in the module `town`, or a module with the name `town.market`? One would have to look at the folders to know. And it matters, because [work goes only downwards](ship.md) inside of a module, and not between two of them.

Whoever wants to group his modules does it with the solution, for that one may have dots:

```
castle.town/
   market/
   gate/
```

## Why the address is always whole

Until 30 December one left out the own solution: `use @town.Lamp` was enough inside of the castle. Alper asked for the whole address everywhere, and now it is a rule:

```
use @castle.server.@town.Lamp
```

- There is one way only to write it, and it is the same as in the first line of a page.
- A page that moves to another solution takes its addresses along. With the short one it would have found the `town` of its new home, in silence.
- The editor can lead one through the house: behind the first `@` it shows the solutions, behind the second one the modules, and behind each dot what lies there.

The lines get longer, and whoever gives his solution another name has to change them all.

## What is not so good about it

- A folder alone does not say whose it is. With two solutions, each with a `town`, the editor shows two folders of the same name. The first line of every page says it whole: `package @castle.server.@town`.
- For two words there are two folders. A night market is `market/night`, and then it is a corner of the market and no module of its own.

This door is not shut. What is forbidden today can be allowed later, and no page breaks. The other way round it would break them all.
