// Ties a page to the scripts of Ayaz. 'ayaz serve <folder>' gives it to the browser and runs the scripts; the page does what they say.
//
//    const world = new Ayaz('@castle.@town');
//    world.on('Drum.strike', async (drum, strength, length) => { ... });
//    world.open().then(() => world.fire('curtain.opened'));
//
// The page says where it stands. A short name means whoever lies there, and nobody else; somebody else's things are reached with 'world.at', or with the whole address: fire('@castle.@forest.bow.drawn').
//

/** A page speaks from here to the scripts. */
class AyazHome {
  #world; #at;
  constructor(world, at) { this.#world = world; this.#at = at; }
  on(name, work) { this.#world.does(this.#at, name, work); return this; }
  fire(happened) { this.#world.says({ at: this.#at, fire: happened }); }
  set(question, to = true) { this.#world.says({ at: this.#at, set: question, to }); }
}

class Ayaz {
  #work = new Map(); #line = null; #ready = null; #home;
  // The first page of the notebook: what was said before the scripts began.
  #notes = []; #begins = false;
  /** Told of every step of every script: { step, script, line, result, now }. */
  stepped = () => {};
  /** Told of the pages of Ayaz before anything begins: [{ file, text }]. */
  opened = () => {};
  /** Told of everything that comes, before it is done. Whoever keeps a clock of his own sets it here, by 'now'. */
  heard = () => {};
  /** Told once for each answer that a script waits for and that nobody has ever said, such as 'gate.is_open() is not in the notebook. The host has to write it: yes or no.'. */
  missed = what => console.warn(`Nobody knows: ${what}`);
  /** Told once that it is over; with the reason, when something is wrong. */
  closed = () => {};

  constructor(at = '') { this.#home = this.at(at); }
  /** Stands in another package: at('@castle.@forest').on('Bow.draw', ...). It has 'on', 'fire' and 'set', as this one has. */
  at(home) { return new AyazHome(this, home); }

  /**
   * Gives a function its work. The names come as text, numbers as numbers and a time in seconds; behind them comes { now, script, line, tell }.
   * The script goes on when the work is done. If it gives back false the script is flawed, and an error makes it failed. 'tell' tells of an event on the way.
   */
  on(name, work) { this.#home.on(name, work); return this; }
  /** Something happened: fire('gate.knocked'). */
  fire(happened) { this.#home.fire(happened); }
  /**
   * The answer to a question from now on: set('gate.is_open()'), set('gate.is_open()', false), set('wolf.level()', 12). What nobody has said has no answer, and a script that needs it fails.
   * With a type in front it counts for all of them: set('Gate.is_open()', false). What is said before 'open' is known before the scripts begin.
   */
  set(question, to = true) { this.#home.set(question, to); }
  /** What a home has to say. */
  does(at, on, work) { this.#work.set(`${at} ${on}`, { at, on, work }); }
  says(message) { if (this.#begins) this.#say(message); else if ('set' in message) this.#notes.push(message); }

  /** Calls the scripts. They have begun when this is through. */
  open() {
    return new Promise(ready => {
      this.#ready = ready;
      const line = this.#line = new WebSocket(`ws://${location.host}/`);
      line.onopen = () => { this.#begins = true; this.#say({ does: [...this.#work.values()].map(({ at, on }) => ({ at, on })), notes: this.#notes }); };
      line.onmessage = e => this.hear(JSON.parse(e.data));
      line.onclose = () => { if (this.#line === line) { this.#line = null; this.closed(null); } };
    });
  }
  close() { const line = this.#line; this.#line = null; line?.close(); }
  get isOpen() { return this.#line !== null; }

  /** One message, from the scripts or from a file that 'ayaz serve <folder> --record <file>' has written. */
  hear(message) {
    this.heard(message);
    if (message.pages) this.opened(message.pages);
    else if (message.begun) this.#ready?.();
    else if (message.mistake) { this.close(); this.closed(message.mistake); }
    else if (message.missed) this.missed(message.missed);
    else if (message.step) this.stepped(message);
    else if (message.call) this.#do(message);
  }
  async #do({ at, call, id, given, now, script, line }) {
    let is = false, why;
    try { is = await this.#work.get(`${at} ${call}`).work(...given, { now, script, line, tell: event => this.#say({ tell: event, id }) }) !== false; }
    catch (error) { why = String(error?.message ?? error); console.error(error); }
    this.#say({ done: id, is, why });
  }
  #say(message) { if (this.#line?.readyState === 1) this.#line.send(JSON.stringify(message)); }
}
