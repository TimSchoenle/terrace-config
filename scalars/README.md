# terrace-scalars

Configuration scalars shared by libraries that describe their configuration for
[`terrace-config`](../rust/README.md): one duration grammar and one URL form, so every library
reads `1h 30m` the same way and publishes the same schema for it.

<!-- x-release-please-start-version -->
```toml
[dependencies]
terrace-scalars = { git = "https://github.com/TimSchoenle/terrace-config", tag = "terrace-scalars-v0.1.0" }
```
<!-- x-release-please-end -->

It depends on `terrace-describe` at the tag every crate in a build must name
(`terrace-describe-v1.1.0`); see [its README](../describe/README.md).

## Durations

`duration::parse` reads one or more terms, each a whole number and a unit (`ns`, `us`, `ms`, `s`,
`m`, `h`, `d`), optionally separated by ASCII white space, and adds them up. There is no sign and
no fraction; a day is 86 400 seconds. `duration::format` writes the largest unit that holds the
value exactly, which reads back to the same value.

```rust
use std::time::Duration;

#[derive(serde::Deserialize, terrace_describe::Describe)]
struct Settings {
    /// How long an idle connection stays open.
    #[serde(with = "terrace_scalars::duration")]
    #[config(scalar_from = "terrace_scalars::DurationText")]
    idle: Duration,
}
```

`DurationText` publishes a pattern held to the parser by a sweep test: it accepts every string
`parse` accepts and refuses everything else except a total too long to hold.

| Feature | Default | Adds |
|---|---|---|
| `serde` | yes | `#[serde(with = "terrace_scalars::duration")]` for `std::time::Duration` |
| `time` | no | `#[serde(with = "terrace_scalars::duration::time")]` for `time::Duration`; refuses to write a negative one |

## URLs

`UrlText` is the form of a URL field whose own type parses it, such as `url::Url`:
`#[config(scalar_from = "terrace_scalars::UrlText")]`. It carries no pattern.

## Stability

A form's pattern and examples are part of the published schema of every library that uses it, so
changing one is a breaking change for this crate. Pre-1.0, a minor version is breaking.
