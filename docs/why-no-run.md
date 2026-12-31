# Why there is no `run`

On 29 December 2026 we nearly gave the language a new word. This page tells why we did not. It is for everybody who asks for it again, and somebody will.

It is about a word inside a script. The command `ayaz run` is something else: it is what one types to start a project, as with many other languages.

## What it was to do

"Let one wolf loose in every round." A `task` cannot do that, because it must not stand in a `repeat`. So the idea was a word that makes a new script each time and starts it. This is not Ayaz:

```
repeat
   run Wolf
   wait short_break
end repeat
```

It reads well, and it is short. That is why it is dangerous.

## What is wrong with it

A `task` has a name and an owner. The script that started it can wait for it, stops it at its end, and hears when it goes wrong. A wolf that was started with `run` has neither name nor owner:

| Question | `task Camera camera` | `run Wolf` |
|---|---|---|
| Who waits for it? | `await camera` | nobody can, it has no name |
| Who stops it? | the end of its owner | nobody |
| Who hears that it failed? | its owner, who is `flawed` then | nobody |
| How many are there? | as many as there are lines | as many as there were rounds |

Give it a name, and nothing is better: ten wolves would have the same name, and `await wolf` could mean any of them.

## What happens then

It goes well at first. That is the worst of it.

1. **On the desk of whoever writes it** ten wolves run. Everything works.
2. **On the first evening** some of them wait for something that never comes. Nobody sees it, because nobody holds them.
3. **After a day** one wolf in every second has become 86,400. With a hundred gates that do the same, it is more than eight million. Each keeps its place in the memory, and whatever it has opened stays open: a door, a file, a connection.
4. **Everything grows slower,** a little every hour. No line is wrong, so there is no error to look for.
5. **One night the program stops,** and everything in it with it, also what never had to do with a wolf. The message says that there is no memory left. It does not say who took it.

Whoever writes programs knows this under many names: a leak, an orphan, *fire and forget*. Every programming language has a way to start something and never look at it again. It is hard to find even for people who do nothing else, and Ayaz is also for those who have never heard of it.

## What the language does instead

**A task is a borrowed tool** (L42 in the [law](law.md)). A script takes it by name, uses it, and puts it away at the end. Nobody has to remember that, because it cannot be forgotten:

- **It has an owner,** the script that started it.
- **It ends with its owner,** and still does its `finally`. See [task](rules/task.md).
- **There are only as many as one can count in the script,** because it must not stand in a `repeat`. See [task.6](rules/task.md#task6).
- **It can have a time.** `within` in [ensure](rules/ensure.md) says how long a script may take. When that is over, it is `failed`, its tasks are stopped, and it says what was still open.

## And the wolves?

They belong to the host. It has a list of them, it knows which are alive, and it can take them away. So the script gives an order, and the host does it:

```ayaz
type Gate
   fun send_wolf()
end type

def Gate gate

const Number wolf_count 10
const Time short_break 2.second

script SendTheWolves
   work
      repeat wolf_count.turn
         gate.send_wolf()
         wait short_break
      end repeat
   end work
end script
```

This is what Ayaz is: a script language, and not a programming language. A script says what shall happen. What lives on afterwards belongs to somebody who can hold it.

## Whoever needs it has his programming language

Threads, pools, and a million things that run at once are real work, and there are good tools for it. They are in the language of the host, whichever that is. Ayaz stands beside it, not against it. Write it there, where you can hold it, count it, stop it and look into it. Then give the script one command for it, such as `gate.send_wolf()`.

A script cannot control such a thing, so it does not pretend that it can. This will not come into Ayaz.
