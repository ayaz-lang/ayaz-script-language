# Rules

One page for each keyword. A page says exactly what the language does, and nothing else. For a first look, read [Start](../start.md); for the words used here, the [glossary](../glossary.md).

**Is something wrong or missing here?** Please tell us, above all if you know how languages are made. Open an issue with the number of the rule and the shortest script that shows it.

## How to read a page

Every rule has a number, such as `wait.3`. One can point to it. As long as the language is alpha, a rule and its number may still change.

- **must** and **must not**: the language enforces it. A file that breaks it gives an error, and nothing starts.
- **may**: allowed.

Below each rule stands an example, and below the example what happens:

```
0.0  > door.knocked
2.0  door.open()
2.0  [Example flawless]
```

- The number is the time in seconds since the start.
- `>` is what the host tells. All other lines are what the scripts do.
- A command is done at once, unless the example says when. Then the host says one of these: `door.open() is done`, `door.open() is not done`, `door.open() breaks off: the hinge is gone`, or, on the way, `door.open() tells creaked`.
- `[Example flawless]` is the result of the script `Example`.
- `error:` means that the file is refused, and why. `No errors.` means that it is accepted, and that nothing happens in it.
- `refused:` means that the host has said something that it may not say.
- `not door.is_open()` is a no, and `door.is_open()` a yes. `not Guest.is_hungry()`, with a type in front, says it for all guests; see [fun.9](fun.md#fun9).
- `yard.guest() has anna, ben` is how the host says which things somebody has.

An example shows only the inside of `work`. Around it stands this:

```
script Example
   trigger
      door.knocked
   end trigger
   work
      ...
   end work
end script
```

An example that begins with `script` or `measure` stands as it is, below the declarations of its page. One that begins with a declaration, such as `type` or `const`, is a whole file, and one with several lines of `package` is several files. For them the declarations at the top do not count. The declarations that the examples use stand at the top of each page.

## Every example is checked

The checks of the language read these pages, run every example and compare the outcome with what stands below it. `cargo test` in the folder [rust](../../rust/README.md) does it. A rule without an example fails the check. So a page cannot say one thing while the language does another.

## The pages

| Keyword | Page |
|---|---|
| `and`, `or`, `xor`, `not` | [and](and.md) |
| `await` | [await](await.md) |
| `const` | [const](const.md) |
| `def` | [def](def.md) |
| `each` | [each](each.md) |
| `ensure`, `promise`, `within` | [ensure](ensure.md) |
| `event`, `when` | [event](event.md) |
| `finally` | [finally](finally.md) |
| `flawless`, `flawed`, `failed` | [flawless](flawless.md) |
| `fun`, `many` | [fun](fun.md) |
| `if`, `then`, `else` | [if](if.md) |
| `input` | [input](input.md) |
| `intent` | [intent](intent.md) |
| `measure` | [measure](measure.md) |
| `on` | [on](on.md) |
| `output` | [output](output.md) |
| `package`, `use` | [package](package.md) |
| `repeat` | [repeat](repeat.md) |
| `script`, `work`, `end` | [script](script.md) |
| `secret` | [secret](secret.md) |
| `select`, `from`, `to`, `step`, `where`, `order`, `descend`, `limit`, `do` | [select](select.md) |
| `task` | [task](task.md) |
| `trigger`, `pass` | [trigger](trigger.md) |
| `type`, `extend`, `trait` | [type](type.md) |
| `wait`, `until` | [wait](wait.md) |

- `within` also stands behind [repeat](repeat.md) and [await](await.md), and `until` behind [repeat](repeat.md).
- `from` also stands in [measure](measure.md), [output](output.md), [each](each.md) and [trigger](trigger.md), `when` in [trigger](trigger.md), and `many` in [select](select.md), and `else` in [input](input.md).
- `inject` is kept for later. It means nothing yet, so whoever writes it gets an error.
