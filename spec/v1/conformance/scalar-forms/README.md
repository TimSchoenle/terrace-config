# `scalar-forms`

Keys whose wire form the type token cannot say. A session's lifetime is a `Duration` read through a
`with` module from text like `900s`, and its slot count is an integer whatever Rust type holds it.
The library owning the module publishes each form once, as a `Scalar`, and the field points at it.

## What it pins

| Key | Pins |
|---|---|
| `ttl` | A string form: `type: string`, the form's `pattern`, and its `examples`, all version 2 vocabulary. `ty` is the form's name, `duration`. `text_form: unknown`, because a deserialiser that parses a string can refuse it, so the text is not "anything". The default `900s` was written by the module's own serialiser and satisfies the pattern, so it survives. |
| `slots` | An integer form with a range: `type: integer` with `minimum: 1` and `maximum: 16`, and none of the `0..=255` the `u8` spelling would have published, because a form wins over the spelling. `ty` is `slots`; `text_form: integer`, read as any integer spelling is. |

**In `rendered/`.**

- `markdown*.md`: the type cell shows the form's name, and `matches \`…\`` for `ttl`'s pattern.
- `config.toml`: `# Type: duration` and `# Type: slots` above the observed defaults.
- `schema.json`: `pattern` and `examples` at `ttl`'s position, the bounds at `slots`'.

**Consistency rules a producer is held to here.**

- A form never publishes a keyword stricter than the deserialiser. Its pattern is the library's
  statement of that, and the producer checks what it can: the pattern lies in the portable subset,
  every example satisfies the form, and the observed default does.
- A range bounds an integer or number form only. A producer refuses one on a string form.

## Source

Reference implementation: `tests/spec.rs`.

```rust
#[derive(Deserialize, Serialize, Describe)]
struct Session {
    /// How long a session lives.
    #[serde(with = "seconds", default = "Session::quarter_hour")]
    #[config(scalar_from = "seconds::Text")]
    ttl: Duration,
    /// Concurrent sessions per user.
    #[serde(default = "Session::three")]
    #[config(scalar_from = "Slots", range(min = 1, max = 16))]
    slots: u8,
}

impl Scalar for seconds::Text {
    const FORM: Form = Form::string("duration")
        .pattern("^[0-9]+s$")
        .examples(&["900s", "30s"]);
}

impl Scalar for Slots {
    const FORM: Form = Form::integer("slots");
}

Terrace::new("SESSION_")
    .schema::<Session>()
    .with_defaults_from(&Session::default())?
    .into_contract(App::new("session").version("1.0.0"))
    .build()?
```

`seconds` serialises a `Duration` as its whole seconds followed by `s`; the defaults are 15 minutes
and 3.

`terrace-config-java` has no producer for this case yet: its annotations have no equivalent of a
library-supplied form. The document round-trips through both Jackson codecs like every other case.
