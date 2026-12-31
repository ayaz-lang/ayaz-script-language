# Evening

One evening, and everything the language can do. The horse comes home at night, somebody opens the gate, and it drinks and eats.

| File | What stands in it |
|---|---|
| [World.ayaz](src/evening/world/World.ayaz) | what there is: types, a trait, commands, questions, events, and both kinds of `when` |
| [Evening.ayaz](src/evening/home/Evening.ayaz) | who is there, what is counted, and ten scripts |
| [ayaz_evening.rs](ayaz_evening.rs) | the host around it, in Rust: it opens the gate and lets the horse walk and drink |

Open `Evening.ayaz` in VS Code and press F5, or:

```
cargo run --manifest-path samples/evening/Cargo.toml
```

## What to try

| Say | What happens |
|---|---|
| `sky.is_night()`, then `gate.knocked` | the whole evening, about ten seconds |
| `gate.is_open()`, then `gate.knocked` | nothing: the trigger wants a closed gate |
| `gate.is_frozen()` before you knock | the gate gets stuck, `ComeHome` is `failed`, and `FreeTheGate` hears of it |
| `horse.hunger() 90` | nobody tells that the horse is hungry; it follows, and `HearTheHorse` wakes up |
| `horse.hunger() 120`, then the evening | it eats all there is and is hungry still, so `BringMore` calls, and the horse goes `repeat` until it is full |
| `young_guard.is_awake()` at night | he says that he keeps watch, and in the end nobody snores |
| End, in the middle | the gate is closed all the same |

Every keyword of the language stands in here, and the checks see to that. What it does not show: a second solution in the same `src`, and `main.ayaz`. The page [Language](../../docs/language.md) has them.
