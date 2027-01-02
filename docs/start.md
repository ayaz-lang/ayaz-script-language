# Start

> **Alpha.** Good for trying out, not for a real project yet.

Ten minutes, from an empty folder to a door that opens in the browser. Every step stands on the one before it, and every script here runs as it stands.

You need [Rust](https://rust-lang.org/tools/install) and this repository. On Windows the page of Rust also says how to get the C++ tools of Visual Studio, which it needs. Whoever has had Rust for a while writes `rustup update` first, because Ayaz needs a new one:

```
git clone https://github.com/ayaz-lang/ayaz-script-language
cd ayaz-script-language
```

Stay in this folder, and put the command `ayaz` on your computer. This is done once:

```
cargo install --path rust/ayaz-command
```

In VS Code it is more comfortable: install [the extension](https://github.com/ayaz-lang/ayaz-lang-vscode), open the file and press F5.

## 1. A door that opens

Make a new file `first/src/first/home/Home.ayaz`, with all its folders. The first `first` is the folder of your project, and in `src` lies everything that Ayaz reads.

```
package @first.@home

type Door
   event knocked
   fun open()
end type

def Door door

script LetIn
   trigger
      door.knocked
   end trigger
   work
      door.open()
   end work
end script
```

Read it aloud. There is a kind of thing that is called `Door`. One can hear a knock on it, and one can tell it to open. This is the one door we have, `door`. And when somebody knocks, let him in.

| Line | It says |
|---|---|
| `package @first.@home` | the address of the file, the same as its folders |
| `event knocked` | something that happens; it has no parentheses |
| `fun open()` | a command, something one can tell the door to do; it has them |
| `def Door door` | one thing of this type, with a name |
| `trigger` | what the script waits for |
| `work` | what it does then |

Now run it:

```
ayaz run first
```

It waits. You are the world: write `door.knocked`, press Enter, and it answers.

```
   0.0  door.open()
   0.0  [LetIn flawless]
```

`flawless` means that everything was done. The number in front says how many seconds it has been playing, so yours is another one. An empty line ends it.

**There is no real door yet,** and Ayaz does not mind. It says what shall happen; somebody else does it. We come to that at the end.

## 2. Make an error

Write `door.opne()` in place of `door.open()` in the script, and play it again:

```
first/home/Home.ayaz, line 15: AYAZ2036: 'Door' has no 'opne'. Did you mean 'open'?

         door.opne()
              ^
```

Nothing was started. A file is read as a whole first, and one error anywhere means that nothing begins. So a script never stops halfway because of a letter.

## 3. Wait, and ask first

From here on each step is the whole file. Put it in the place of what stood there.

```
package @first.@home

type Door
   event knocked
   fun Bool is_open()
   fun open()
   fun close()
end type

def Door door

const Time one_moment 3.second

script LetIn
   trigger
      door.knocked and not door.is_open()
   end trigger
   work
      door.open()
      wait one_moment
      door.close()
   end work
end script
```

- `fun Bool is_open()` is a question: `Bool` says that the answer is yes or no. **The script does not call your program for it.** Your program has written the answer down before, and the script reads it; see [the notebook](notebook.md). The name is up to you, `sleeps()` would be a question too. Now a knock on an open door does nothing: write `door.is_open()` to say that it is open, then `door.knocked`.
- **You are the program now, so you write the answer down.** Knock at once, and Ayaz says that `door.is_open()` `is not in the notebook`, and that the host has to write it. It does not guess. The host is you, so write `not door.is_open()` first, and then `door.knocked`.
- `wait one_moment` waits three seconds, and nobody else has to stand still meanwhile.
- `3.second` has its unit with it, and a name. A bare number in a script would tell nobody what it is for.

```
not door.is_open()
door.knocked
   0.0  door.open()
   3.0  door.close()
   3.0  [LetIn flawless]
```

## 4. Two at the same time, and a promise

A bell shall ring three times while the door is open. And whatever happens, the door is closed at the end.

```
package @first.@home

type Door
   event knocked
   fun Bool is_open()
   fun open()
   fun close()
end type

type Bell
   fun ring()
end type

def Door door
def Bell bell

const Number ring_count 3
const Time short_rest 1.second
const Time one_moment 5.second

script RingTheBell
   work
      repeat ring_count.turn
         bell.ring()
         wait short_rest
      end repeat
   end work
end script

script LetIn
   trigger
      door.knocked and not door.is_open()
   end trigger
   work
      task RingTheBell ringing
      await door.open()
      wait one_moment
      await ringing
   end work
   finally
      door.close()
   end finally
   ensure
      promise door.close()
   end ensure
end script
```

- `RingTheBell` has no trigger, so another script has to start it. `task RingTheBell ringing` does: from this line on it runs beside, and here its name is `ringing`.
- `await door.open()` goes on only when the door is really open. `await ringing` waits for the bell.
- `finally` is done however the script went, also when it broke off.
- `promise door.close()` looks back at the end: was it done? If not, the script is `flawed`, and says so.

```
   0.0  bell.ring()
   0.0  door.open()
   1.0  bell.ring()
   2.0  bell.ring()
   3.0  [RingTheBell flawless]
   5.0  door.close()
   5.0  [LetIn flawless]
```

Before you knock, write `not door.is_open()` again. Bell and door in the same moment, and you wrote it from top to bottom.

## 5. A real door

Now somebody does the work. Put this into `first/page/index.html`, beside `src`:

```html
<!DOCTYPE html>
<meta charset="utf-8">
<title>The first door</title>
<style>
  body { display: grid; place-items: center; height: 100vh; margin: 0; background: #14161a; color: #eee; font: 20px system-ui; }
  #frame { width: 160px; height: 280px; background: #ffd98a; perspective: 700px; }
  #door { height: 100%; background: #8a4f2a; transform-origin: left; transition: transform 1s; }
  #door.open { transform: rotateY(-75deg); }
  button { font: inherit; padding: 10px 24px; }
</style>
<div id="frame"><div id="door"></div></div>
<p id="bell">&nbsp;</p>
<button id="knock">Knock</button>
<script src="ayaz.js"></script>
<script>
const door = document.getElementById('door'), bell = document.getElementById('bell');
const swing = () => new Promise(done => setTimeout(done, 1000));
const world = new Ayaz('@first.@home');
world.on('Door.open', async () => { door.className = 'open'; await swing(); world.set('door.is_open()'); });
world.on('Door.close', async () => { door.className = ''; await swing(); world.set('door.is_open()', false); });
world.on('Bell.ring', () => { bell.textContent = 'Ding!'; setTimeout(() => bell.textContent = '\u00a0', 400); });
// The first line in the notebook: the door is closed.
world.set('door.is_open()', false);
world.closed = why => { if (why) bell.textContent = why; };
world.open();
document.getElementById('knock').onclick = () => world.fire('door.knocked');
</script>
```

And let Ayaz bring it to the browser:

```
ayaz serve first
```

The browser opens by itself. If it does not, go to `http://localhost:1206/`.

Press the button. The script is the same as before, not a letter is different; only now somebody does what it says. Knock again while the door is open: nothing happens, because the script asks first.

That is all there is to it. **The script tells the story, and your program does the work.** Here it is a page in JavaScript; [in a program of your own](host.md) it looks the same.

## Where to go now

- [The notebook](notebook.md): how a script knows things. Read this one next, it takes two minutes.
- [Words](words.md): all of them, one line each.
- [Evening](../samples/evening/README.md): one story in which every word stands once.
- [İsmail el-Cezerî](https://github.com/ayaz-lang/ayaz-lang-project-cezeri): a concert in the browser, played by fourteen scripts.
- [With closed eyes](../samples/blind/README.md): a player who never sees the level, and learns it by stumbling.
- [Language](language.md): everything, exactly.
