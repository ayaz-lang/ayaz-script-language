# Ayaz Standard Keyword Schema

[`standard.json`](standard.json) lists every word that comes with Ayaz, and the one job that it has: 52 keywords, and 18 names of types, units and calculations.

The words of the standard are English. **That is a meeting place, and not a duty.** People from two countries need one common form to read each other's scripts. Nobody has to write in it. The words of your own language are worth just as much.

> **Today** Ayaz reads only the words of the standard. The lists that are made here are the first step. The engine and the editor come after them.

## Make the words of your language

1. Make a file with the short name of your language, such as `ja.json` or `pt-BR.json`.
2. Write your word beside each word of the standard:

```json
{
   "language": "the name of your language, in your language",
   "words": {
      "script": "your word",
      "work": "your word"
   }
}
```

3. Send it to us. The people who speak the language decide, as it stands below.

**Translate the job, and not the English word.** `work` is not "a job in an office". It is "what the script does, one line after the other". The job stands beside every word in `standard.json`.

## How a community decides

1. Each language gets an issue of its own on GitHub. Everybody who speaks the language may talk there.
2. A list stays open for at least 30 days.
3. It is accepted when at least 3 people who speak the language say yes. Until then it is a draft, and a draft may wait as long as it needs.
4. If they do not agree on a word, it stays as it is in the standard until they do.

We only look whether the checks pass. We do not choose the words, not even for the language that we speak ourselves.

## What a list must keep

The checks look at every list:

- Every word of the standard is in it, and no other.
- One job, one word: no word stands there twice.
- A word is written in one piece, with letters of any alphabet. `_` may stand between two parts.
- A word may stay as it is in the standard. But it must not be a word that has another job there.

## Which words are good

This is advice, and no check looks at it.

- Short words that a child knows.
- The base form: "open", and not "opens" or "opened".
- Read a whole script aloud with your words. If it sounds like a story, they are right.

## If you know a better word for the standard

There is a thought behind each of our words. But somebody may have a better thought, and with it a better word.

So the standard is a thesis. Others will bring an antithesis, and out of both a synthesis may come. **Our first answer is neither yes nor no.** Water finds its own way.

Open an issue and tell us three things:

- which word, and which one you would take,
- why yours says the job better,
- a short script, written with both.

The issue stays open, and others say what they think. It has happened before: the steps of a script stood in `do` at first. Then somebody asked whether this word says what the part is. Since 0.24.0 it is `work`.

### What happens to old scripts

Ayaz is alpha, and maybe there will never be a 1.0. So a word of the standard may still change.

- The old word gives an error, and the error says the new one. So it was with `do` and `work`.
- Nobody has to come along. Every older version stays in the repository, and a script that ran with it still runs with it.
- Whoever likes the old word better may keep it, in a [dialect](../docs/make-your-own.md) of his own.
