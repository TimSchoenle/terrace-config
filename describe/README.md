# terrace-describe

The stable interface a library describes its configuration through, for
[`terrace-config`](../rust/README.md).

A library that publishes a configuration struct depends on this crate alone. `terrace-config` can
then release without changing the identity of the types that library implements.

<!-- x-release-please-start-version -->
```toml
[dependencies]
terrace-describe = { git = "https://github.com/TimSchoenle/terrace-config", tag = "terrace-describe-v1.0.1" }
```
<!-- x-release-please-end -->

An application keeps depending on `terrace-config`. The first release that depends on this crate
re-exports what an application needs from `terrace_config::schema`. A release before that has a
`Describe` of its own, which a type implementing this one does not implement.

Cargo does not unify git dependencies on different tags. Every crate in one build must name the
**same** tag, patch releases included, so this crate is released rarely and holds no logic that
interprets a description.
