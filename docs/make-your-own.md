# Make your own

Ayaz is a logic. Our engine is only one example of it.

So write your own interpreter, in the language that you like. Take the words of your own language. Change what you think is wrong. You need not ask us: the [licence](../LICENSE) is MIT. Only leave the name in it.

## Where the logic stands

| Page | It says |
|---|---|
| [Law](law.md) | why it is so |
| [Rules](rules/README.md) | what exactly happens |
| [Keyword Schema](../keywords/README.md) | every word, and its one job |

There is nothing about our own code in them.

## Does yours speak Ayaz?

The rules can tell you. Below each rule stands a script, and below the script what happens, second by second:

```
0.0  > door.knocked
2.0  door.open()
2.0  [Example flawless]
```

Lines with `>` are what the host tells. All other lines are what your interpreter should do. How to read them stands on the [first page of the rules](rules/README.md#how-to-read-a-page), and how we run them in [ayaz-docs](../rust/ayaz-docs/src/ayaz_docs.rs).

**If every example ends as it stands there, yours speaks Ayaz.** It does not matter how it is built.

The errors are our sentences. Yours may say them in its own way, and in any language. But where ours refuses a file, yours refuses it too.

## A dialect

Maybe you want something else. Then you have a dialect, and that is good. C has them as well: `c11` is the standard, and `gnu11` is the same with more in it.

Say somebody puts Ayaz into the kernel of an operating system. There he needs things that nobody needs in a game. He calls it `gnuayaz`, and whoever reads the name knows both: it comes from Ayaz, and it is not quite the same.

We ask for three things. Nobody has to do them, but they help everybody who comes after you:

1. **Give it a name of its own.** Then nobody looks for a mistake in the wrong place.
2. **Say from which version it comes**, such as Ayaz 0.28.
3. **Say what is different.** Name the rule: "`repeat.14`: here `repeat` may stand in `finally`."

What you do not name is as in the standard.

## What becomes of it

One breaks a thing, and another one mends it. In the end the stronger thought stays.

Maybe yours is better than ours. Then tell us, and bring a script that shows it. Our first answer is neither yes nor no.

Maybe you try everything and find that the standard was right. Then it stands firmer than before, because somebody has tested it.

For both, there must be something that one can start from and come back to. That is what the standard is for.
