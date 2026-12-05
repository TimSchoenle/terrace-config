//! The schema export: what the derive sees, and what the loader spells it as.
//!
//! These are the tests that keep generated documentation honest. A schema that lists a key the
//! loader cannot read, or omits one it can, is worse than no generated documentation at all: the
//! whole point is that the table cannot drift from the code.

#![cfg(feature = "schema")]
// Every struct here is a fixture that exists to be *described*. The derive reads each field at
// compile time and the assertions check what it produced, so no field is ever read at runtime,
// which is the whole point of the feature and not something to work around by adding uses.
#![expect(dead_code, reason = "fixtures are read by the derive, not at runtime")]

use figment::Figment;
use figment::providers::{Format, Toml};
use serde::{Deserialize, Serialize};
use serde_json::json;
use terrace_config::Terrace;
use terrace_config::schema::{
    Column, DRAFT_07, DRAFT_2020_12, Describe, Element, JsonSchema, Key, Leaf, SCHEMA_VERSION,
    Schema, Sink, TextForm, TomlExample,
};

#[derive(Deserialize, Serialize, Describe)]
struct Config {
    /// Bundle directory the readiness probe checks.
    #[serde(default = "default_dist")]
    dist_dir: String,
    #[config(nested)]
    csp: Csp,
    #[config(nested)]
    github: Github,
    /// Not part of the documented surface.
    #[config(skip)]
    #[serde(default)]
    internal: bool,
}

#[derive(Deserialize, Serialize, Default, Describe)]
struct Csp {
    /// Hash the document's inline scripts instead of
    /// allowing `'unsafe-inline'`.
    #[serde(default)]
    hash_inline_scripts: bool,
    #[config(nested)]
    cloudflare: Cloudflare,
}

#[derive(Deserialize, Serialize, Default, Describe)]
struct Cloudflare {
    /// Admit the Turnstile widget.
    #[serde(default)]
    turnstile: bool,
}

#[derive(Deserialize, Serialize, Default, Describe)]
struct Github {
    /// User whose repositories `update-repos` lists.
    username: String,
    /// Bearer token lifting the GitHub API rate limit.
    #[config(secret)]
    token: Option<String>,
    /// Revalidation interval in seconds.
    #[config(note = "permanent")]
    #[serde(default)]
    ttl_secs: u64,
}

fn default_dist() -> String {
    "public".to_owned()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            dist_dir: default_dist(),
            csp: Csp::default(),
            github: Github {
                username: "TimSchoenle".to_owned(),
                token: Some("hunter2".to_owned()),
                ttl_secs: 0,
            },
            internal: false,
        }
    }
}

fn schema() -> Schema {
    Terrace::new("PORTFOLIO_")
        .reserve("PORTFOLIO_PROFILE")
        .schema::<Config>()
}

fn key<'a>(schema: &'a Schema, path: &str) -> &'a Key {
    schema
        .keys
        .iter()
        .find(|k| k.path == path)
        .unwrap_or_else(|| panic!("no key `{path}` in {:?}", paths(schema)))
}

fn paths(schema: &Schema) -> Vec<&str> {
    schema.keys.iter().map(|k| k.path.as_str()).collect()
}

/// The `|` characters in one Markdown row that actually end a cell.
///
/// Counting every `|` would count the escaped ones too, which is exactly the difference between
/// a table that renders and one that does not.
fn cell_boundaries(row: &str) -> usize {
    let mut escaped = false;
    let mut boundaries = 0;
    for character in row.chars() {
        match character {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '|' => boundaries += 1,
            _ => {}
        }
    }
    boundaries
}

/// Declaration order, not alphabetical: it is the order a hand-written table would have used,
/// and it carries grouping that sorting destroys.
#[test]
fn nesting_produces_dotted_paths_in_declaration_order() {
    assert_eq!(
        paths(&schema()),
        [
            "dist_dir",
            "csp.hash_inline_scripts",
            "csp.cloudflare.turnstile",
            "github.username",
            "github.token",
            "github.ttl_secs",
        ]
    );
}

#[test]
fn every_spelling_the_loader_accepts_is_reported() {
    let schema = schema();
    let turnstile = key(&schema, "csp.cloudflare.turnstile");

    assert_eq!(
        turnstile.env.as_deref(),
        Some("PORTFOLIO_CSP__CLOUDFLARE__TURNSTILE")
    );
    assert_eq!(
        turnstile.env_file.as_deref(),
        Some("PORTFOLIO_CSP__CLOUDFLARE__TURNSTILE_FILE")
    );
    assert_eq!(
        turnstile.secrets_file.as_deref(),
        Some("csp__cloudflare__turnstile")
    );
}

/// The separator is a parameter, so every spelling has to be derived from it rather than from
/// the `__` that happens to be the default.
#[test]
fn a_custom_dialect_changes_every_spelling() {
    let schema = Terrace::new("APP_")
        .nesting_separator("_")
        .file_suffix("_PATH")
        .schema::<Config>();
    let turnstile = key(&schema, "csp.cloudflare.turnstile");

    assert_eq!(
        turnstile.env.as_deref(),
        Some("APP_CSP_CLOUDFLARE_TURNSTILE")
    );
    assert_eq!(
        turnstile.env_file.as_deref(),
        Some("APP_CSP_CLOUDFLARE_TURNSTILE_PATH")
    );
    assert_eq!(
        turnstile.secrets_file.as_deref(),
        Some("csp_cloudflare_turnstile")
    );
}

/// A separator containing a letter breaks a `Dialect::key_path` that folds the input to lower case
/// before looking for `_X_` in it. `key_path` matches the separator case-insensitively, and this
/// asserts that every key's advertised spelling reaches it.
#[test]
fn a_separator_containing_a_letter_reaches_every_key() {
    let schema = Terrace::new("APP_")
        .nesting_separator("_X_")
        .schema::<Config>();
    let turnstile = key(&schema, "csp.cloudflare.turnstile");

    assert_eq!(
        turnstile.env.as_deref(),
        Some("APP_CSP_X_CLOUDFLARE_X_TURNSTILE")
    );
    assert_eq!(
        turnstile.secrets_file.as_deref(),
        Some("csp_X_cloudflare_X_turnstile")
    );
}

#[test]
fn doc_comments_become_the_purpose_column() {
    let schema = schema();
    assert_eq!(
        key(&schema, "csp.hash_inline_scripts").docs,
        "Hash the document's inline scripts instead of\nallowing `'unsafe-inline'`."
    );
    // A field with no `///` reports an empty string rather than inventing prose.
    assert_eq!(
        key(&schema, "dist_dir").docs,
        "Bundle directory the readiness probe checks."
    );
}

#[test]
fn serde_decides_which_keys_are_required() {
    let schema = schema();
    // `#[serde(default = "…")]`.
    assert!(!key(&schema, "dist_dir").required);
    // Nothing at all.
    assert!(key(&schema, "github.username").required);
    // `Option<_>`.
    assert!(!key(&schema, "github.token").required);
}

/// A required field of a section serde fills in when it is missing, as `RateLimitConfig` fills
/// `global` with a whole default policy.
#[derive(Deserialize, Serialize, Describe)]
struct Policy {
    /// Sustained requests per minute.
    per_minute: u32,
    /// Most requests back-to-back.
    burst: u32,
}

impl Policy {
    fn generous() -> Self {
        Self {
            per_minute: 300,
            burst: 60,
        }
    }
}

/// Two ways a section can be left out, beside one that cannot. The third, a container-level
/// `#[serde(default)]`, is [`ByContainer`].
#[derive(Deserialize, Serialize, Describe)]
struct Sections {
    #[config(nested)]
    #[serde(default = "Policy::generous")]
    by_function: Policy,
    #[config(nested)]
    by_option: Option<Policy>,
    #[config(nested)]
    strict: Policy,
}

/// A section left out because the struct holding it is `#[serde(default)]`.
#[derive(Deserialize, Serialize, Describe)]
#[serde(default)]
struct ByContainer {
    #[config(nested)]
    inner: Policy,
}

impl Default for ByContainer {
    fn default() -> Self {
        Self {
            inner: Policy::generous(),
        }
    }
}

fn sections() -> Schema {
    Schema::describe::<Sections>(&Terrace::new("T_").dialect())
}

#[test]
fn a_section_serde_can_leave_out_requires_none_of_its_keys() {
    let schema = sections();
    // `#[serde(default = "…")]` on the section's own field.
    assert!(!key(&schema, "by_function.per_minute").required);
    assert!(!key(&schema, "by_function.burst").required);
    // `Option<_>`: the whole section may be absent.
    assert!(!key(&schema, "by_option.per_minute").required);
}

#[test]
fn a_section_serde_cannot_leave_out_keeps_its_keys_required() {
    let schema = sections();
    assert!(key(&schema, "strict.per_minute").required);
    assert!(key(&schema, "strict.burst").required);
}

/// What the flag claims, checked against the loader: a document carrying only the one section that
/// has no default loads, so no other key had to be supplied.
#[test]
fn the_keys_a_defaulted_section_holds_need_no_layer_to_load() {
    let loaded: Sections = Figment::from(Toml::string("[strict]\nper_minute = 1\nburst = 1\n"))
        .extract()
        .expect("every section but `strict` has a default");
    assert_eq!(loaded.by_function.per_minute, 300);
    assert!(loaded.by_option.is_none());

    let empty: ByContainer = Figment::new()
        .extract()
        .expect("the container default fills `inner`");
    assert_eq!(empty.inner.burst, 60);
    let schema = Schema::describe::<ByContainer>(&Terrace::new("T_").dialect());
    assert!(!key(&schema, "inner.per_minute").required);
    assert!(!key(&schema, "inner.burst").required);

    let schema = sections();
    let unsupplied: Vec<&str> = schema
        .keys
        .iter()
        .filter(|key| key.required && !key.path.starts_with("strict."))
        .map(|key| key.path.as_str())
        .collect();
    assert!(
        unsupplied.is_empty(),
        "required without being needed: {unsupplied:?}"
    );
}

/// A required key keeps no default, so the flag decided whether the section's default was
/// published at all. Now that the keys are optional, it is.
#[test]
fn a_defaulted_section_publishes_its_observed_default() {
    let defaults = Sections {
        by_function: Policy::generous(),
        by_option: None,
        strict: Policy {
            per_minute: 1,
            burst: 1,
        },
    };
    let schema = sections()
        .with_defaults_from(&defaults)
        .expect("the defaults serialise");
    assert_eq!(
        key(&schema, "by_function.per_minute").default.as_deref(),
        Some("300")
    );
    assert_eq!(
        key(&schema, "by_function.burst").default.as_deref(),
        Some("60")
    );
    // Required, so whatever the value happened to hold is not a default.
    assert_eq!(key(&schema, "strict.per_minute").default, None);
}

/// serde reads a flattened field's keys from the parent's own map and refuses a missing one even
/// when the field carries a `default`, so flattening opens no optional scope.
#[test]
fn a_flattened_section_keeps_its_own_required_keys() {
    #[derive(Deserialize, Describe)]
    struct Outer {
        #[config(nested)]
        #[serde(flatten, default = "Policy::generous")]
        policy: Policy,
    }

    assert!(Figment::new().extract::<Outer>().is_err());
    let schema = Schema::describe::<Outer>(&Terrace::new("T_").dialect());
    assert!(key(&schema, "per_minute").required);
}

/// A flattened `Option` is the exception: serde leaves it `None` when its keys are missing, so the
/// keys are not required.
#[test]
fn a_flattened_option_requires_none_of_its_keys() {
    #[derive(Deserialize, Describe)]
    struct Outer {
        #[config(nested)]
        #[serde(flatten)]
        policy: Option<Policy>,
    }

    let empty: Outer = Figment::new()
        .extract()
        .expect("a flattened `Option` with no keys is `None`");
    assert!(empty.policy.is_none());
    let schema = Schema::describe::<Outer>(&Terrace::new("T_").dialect());
    assert!(!key(&schema, "per_minute").required);
    assert!(!key(&schema, "burst").required);
}

/// The scope covers everything under it, including a section that has no default of its own.
#[test]
fn a_section_inside_a_defaulted_section_is_optional_too() {
    #[derive(Describe)]
    struct Outer {
        #[config(nested)]
        #[serde(default)]
        middle: Middle,
    }

    #[derive(Describe)]
    struct Middle {
        #[config(nested)]
        inner: Policy,
    }

    let schema = Schema::describe::<Outer>(&Terrace::new("T_").dialect());
    assert!(!key(&schema, "middle.inner.per_minute").required);
}

/// An element's fields are required of each element that is present, which a defaulted section
/// around the key holding them does not change.
#[test]
fn an_element_inside_a_defaulted_section_keeps_its_required_fields() {
    #[derive(Describe)]
    struct Outer {
        #[config(nested)]
        #[serde(default)]
        limits: Limits,
    }

    #[derive(Describe)]
    struct Limits {
        #[config(element)]
        #[serde(default)]
        routes: Vec<Policy>,
    }

    let schema = Schema::describe::<Outer>(&Terrace::new("T_").dialect());
    let routes = key(&schema, "limits.routes");
    assert!(!routes.required);
    let constraint = routes
        .constraint
        .as_ref()
        .expect("an array of described policies");
    assert_eq!(
        constraint["items"]["required"],
        json!(["per_minute", "burst"])
    );
}

#[test]
fn config_skip_omits_a_key_without_touching_deserialisation() {
    assert!(!paths(&schema()).contains(&"internal"));
    // The field still deserialises: this compiles only because it is a real field.
    let config: Config =
        figment::Figment::from(figment::providers::Serialized::defaults(Config::default()))
            .extract()
            .unwrap();
    assert!(!config.internal);
}

#[test]
fn a_secret_default_is_redacted_rather_than_documented() {
    let schema = schema().with_defaults_from(&Config::default()).unwrap();
    assert_eq!(
        key(&schema, "github.token").default.as_deref(),
        Some("<redacted>")
    );
    assert!(key(&schema, "github.token").secret);
    // And the real value is nowhere in the rendered output either.
    assert!(!schema.to_markdown().contains("hunter2"));
    assert!(!schema.to_json().unwrap().contains("hunter2"));
}

#[test]
fn defaults_come_from_the_supplied_value() {
    let schema = schema().with_defaults_from(&Config::default()).unwrap();
    assert_eq!(key(&schema, "dist_dir").default.as_deref(), Some("public"));
    assert_eq!(
        key(&schema, "csp.cloudflare.turnstile").default.as_deref(),
        Some("false")
    );
}

/// A required key has no default by definition: loading fails when nothing supplies it. Whatever
/// `Default` put in the field is an artefact of constructing the value, and printing it would
/// tell an operator they can leave the key out.
#[test]
fn a_required_key_reports_no_default_however_the_value_was_built() {
    let schema = schema().with_defaults_from(&Config::default()).unwrap();
    let username = key(&schema, "github.username");
    assert!(username.required);
    assert_eq!(username.default, None);
}

/// The `Option<_>` is `None`, so there is nothing to hide. `<redacted>` here would read as though
/// the service ships with a credential baked in.
#[test]
fn an_unset_secret_reports_unset_rather_than_redacted() {
    #[derive(Serialize, Default, Describe)]
    struct NoToken {
        /// Bearer token.
        #[config(secret)]
        token: Option<String>,
    }

    let schema = Schema::describe::<NoToken>(&Terrace::new("T_").dialect())
        .with_defaults_from(&NoToken::default())
        .unwrap();
    assert_eq!(key(&schema, "token").default, None);
    assert!(schema.to_markdown().contains("| unset |"));
}

/// The value and the prose answer different questions: `0` is what an operator compares against
/// what they set, and "permanent" is why they would leave it alone, so both are reported. A note
/// that *replaced* the value would throw the observed value away, and it would have to be
/// hand-copied into the prose to appear at all.
#[test]
fn a_note_accompanies_the_observed_default_rather_than_replacing_it() {
    let schema = schema().with_defaults_from(&Config::default()).unwrap();
    let ttl = key(&schema, "github.ttl_secs");

    assert_eq!(ttl.default.as_deref(), Some("0"));
    assert_eq!(ttl.note.as_deref(), Some("permanent"));
    assert!(
        schema.to_markdown().contains("| `0` (permanent) |"),
        "{}",
        schema.to_markdown()
    );
}

/// A note on a key whose value cannot be shown still carries: the prose is the only thing left
/// to say, and dropping it would leave the cell reading nothing but `<redacted>`.
#[test]
fn a_note_survives_redaction() {
    #[derive(Serialize, Describe)]
    struct Tokened {
        /// Bearer token.
        #[config(secret)]
        #[config(note = "issued by the operator")]
        token: Option<String>,
    }

    let schema = Schema::describe::<Tokened>(&Terrace::new("T_").dialect())
        .with_defaults_from(&Tokened {
            token: Some("hunter2".to_owned()),
        })
        .unwrap();
    let token = key(&schema, "token");

    assert_eq!(token.default.as_deref(), Some("<redacted>"));
    assert_eq!(token.note.as_deref(), Some("issued by the operator"));
    assert!(!schema.to_markdown().contains("hunter2"));
    assert!(
        schema
            .to_markdown()
            .contains("| `<redacted>` (issued by the operator) |")
    );
}

/// An unset default is written as prose, not as an empty code span, so the cell reads as one
/// phrase rather than as a missing value followed by an explanation.
#[test]
fn a_note_on_an_unset_default_reads_as_one_phrase() {
    #[derive(Serialize, Default, Describe)]
    struct Isr {
        /// Writable directory rendered pages are cached into.
        #[config(note = "ISR off; the image sets /tmp/isr")]
        cache_dir: Option<String>,
    }

    let markdown = Schema::describe::<Isr>(&Terrace::new("T_").dialect())
        .with_defaults_from(&Isr::default())
        .unwrap()
        .to_markdown();
    assert!(
        markdown.contains("| unset (ISR off; the image sets /tmp/isr) |"),
        "{markdown}"
    );
}

/// `Column::Note` keeps the two apart for a table that would rather have its own column.
#[test]
fn the_note_can_be_rendered_as_a_column_of_its_own() {
    let markdown = schema()
        .with_defaults_from(&Config::default())
        .unwrap()
        .to_markdown_with(&[Column::Path, Column::DefaultValue, Column::Note]);

    assert!(markdown.contains("| TOML | Default | Note |"));
    assert!(markdown.contains("| `github.ttl_secs` | `0` | permanent |"));
    // A key with no note reports an em dash rather than an empty cell.
    assert!(markdown.contains("| `dist_dir` | `public` | — |"));
}

#[test]
fn the_loader_variables_are_reported_alongside_the_keys() {
    let schema = schema();
    let names: Vec<&str> = schema.loader.iter().map(|v| v.env.as_str()).collect();
    assert_eq!(
        names,
        [
            "PORTFOLIO_CONFIG",
            "PORTFOLIO_SECRETS_DIR",
            "PORTFOLIO_PROFILE"
        ]
    );
    assert_eq!(schema.loader[0].default.as_deref(), Some("config.toml"));
}

#[test]
fn the_json_document_round_trips() {
    let schema = schema().with_defaults_from(&Config::default()).unwrap();
    let json = schema.to_json().unwrap();
    let parsed: Schema = serde_json::from_str(&json).unwrap();

    assert_eq!(parsed.schema_version, SCHEMA_VERSION);
    assert_eq!(parsed.dialect.prefix, "PORTFOLIO_");
    assert_eq!(parsed.dialect.nesting_separator, "__");
    assert_eq!(parsed.dialect.indirection_suffix, "_FILE");
    assert_eq!(paths(&parsed), paths(&schema));
}

#[test]
fn the_markdown_table_is_well_formed() {
    let markdown = schema()
        .with_defaults_from(&Config::default())
        .unwrap()
        .to_markdown();

    let key_table = markdown.split("\n\n").nth(1).expect("two tables");
    let widths: Vec<usize> = key_table
        .lines()
        .filter(|line| !line.is_empty())
        .map(cell_boundaries)
        .collect();
    // Header, separator, and one row per key, every one the same width.
    assert_eq!(widths.len(), 2 + schema().keys.len());
    assert!(widths.windows(2).all(|w| w[0] == w[1]), "{key_table}");
    assert!(key_table.contains("| `csp.cloudflare.turnstile` |"));
}

/// A doc comment is prose, and prose contains `|`. Unescaped, one such comment silently adds a
/// column to every table that renders it.
#[test]
fn table_structure_survives_prose() {
    /// Either `a` \| `b`.
    #[derive(Describe)]
    struct Pipes {
        /// Either `a` | `b`.
        choice: bool,
    }

    let markdown = Schema::describe::<Pipes>(&Terrace::new("T_").dialect()).to_markdown();
    let widths: Vec<usize> = markdown
        .lines()
        .filter(|line| !line.is_empty())
        .map(cell_boundaries)
        .collect();
    assert!(widths.windows(2).all(|w| w[0] == w[1]), "{markdown}");
    assert!(markdown.contains(r"`a` \| `b`"));
}

/// `rename_all` is read from the serde attribute rather than duplicated, because the key path
/// has to be the one serde will actually look for.
#[test]
fn serde_renaming_is_honoured() {
    #[derive(Describe)]
    #[serde(rename_all = "kebab-case")]
    struct Renamed {
        max_connections: u32,
        #[serde(rename = "url")]
        connection_string: String,
    }

    let schema = Schema::describe::<Renamed>(&Terrace::new("T_").dialect());
    assert_eq!(paths(&schema), ["max-connections", "url"]);
}

/// A camelCase key cannot be named in the environment at all: figment folds an environment key
/// to lower case on the way in, so `distDir` never comes back. Reporting a spelling nobody can
/// use would be worse than reporting none.
#[test]
fn a_key_the_environment_cannot_reach_reports_no_spelling() {
    #[derive(Describe)]
    #[serde(rename_all = "camelCase")]
    struct Camel {
        dist_dir: String,
    }

    let schema = Schema::describe::<Camel>(&Terrace::new("T_").dialect());
    assert_eq!(paths(&schema), ["distDir"]);
    assert_eq!(key(&schema, "distDir").env, None);
    assert_eq!(key(&schema, "distDir").env_file, None);
    assert_eq!(key(&schema, "distDir").secrets_file, None);
    assert!(schema.to_markdown().contains("| — |"));
}

/// A reserved key is read straight from the environment, so advertising a file spelling for it
/// would document a path that errors the moment anyone uses it.
#[test]
fn a_reserved_key_advertises_no_file_spelling() {
    #[derive(Describe)]
    struct WithProfile {
        profile: String,
    }

    let schema = Terrace::new("T_")
        .reserve("T_PROFILE")
        .schema::<WithProfile>();
    let profile = key(&schema, "profile");
    assert!(profile.reserved);
    assert_eq!(profile.env.as_deref(), Some("T_PROFILE"));
    assert_eq!(profile.env_file, None);
    assert_eq!(profile.secrets_file, None);
}

#[test]
fn flattening_merges_keys_at_the_current_level() {
    #[derive(Describe)]
    struct Outer {
        top: bool,
        #[serde(flatten)]
        #[config(nested)]
        inner: Inner,
    }

    #[derive(Describe)]
    struct Inner {
        /// Merged in without a segment of its own.
        buried: bool,
    }

    let schema = Schema::describe::<Outer>(&Terrace::new("T_").dialect());
    assert_eq!(paths(&schema), ["top", "buried"]);
}

/// A `#[config(nested)] Option<Inner>` describes `Inner`: the keys underneath exist either way.
#[test]
fn an_optional_subtree_is_described_through_the_option() {
    #[derive(Describe)]
    struct Outer {
        #[config(nested)]
        inner: Option<Inner>,
    }

    #[derive(Describe)]
    struct Inner {
        leaf: bool,
    }

    let schema = Schema::describe::<Outer>(&Terrace::new("T_").dialect());
    assert_eq!(paths(&schema), ["inner.leaf"]);
}

/// A configuration is not one file. Each subsystem derives `Describe` beside the code that consumes
/// it, and describing the root walks all of it: `#[config(nested)]` is a trait bound, so it follows
/// the type rather than the module.
#[test]
fn a_configuration_split_across_modules_is_described_as_one_tree() {
    mod csp {
        use terrace_config::schema::Describe;

        #[derive(Describe)]
        pub(crate) struct Csp {
            /// Documented next to the code that reads it.
            pub(crate) turnstile: bool,
        }
    }

    #[derive(Describe)]
    struct Root {
        #[config(nested)]
        csp: csp::Csp,
    }

    let schema = Schema::describe::<Root>(&Terrace::new("T_").dialect());
    assert_eq!(paths(&schema), ["csp.turnstile"]);
    assert_eq!(
        key(&schema, "csp.turnstile").docs,
        "Documented next to the code that reads it."
    );
}

/// Describing a subsystem's own type gives paths relative to it, which appear in no file
/// anywhere. `schema_at` roots them where the operator will actually have to spell them.
#[test]
fn a_subsystem_can_be_described_at_the_path_it_occupies() {
    #[derive(Describe)]
    struct Csp {
        turnstile: bool,
    }

    let bare = Schema::describe::<Csp>(&Terrace::new("T_").dialect());
    assert_eq!(paths(&bare), ["turnstile"]);

    let rooted = Terrace::new("T_").schema_at::<Csp>("csp.cloudflare");
    assert_eq!(paths(&rooted), ["csp.cloudflare.turnstile"]);
    assert_eq!(
        key(&rooted, "csp.cloudflare.turnstile").env.as_deref(),
        Some("T_CSP__CLOUDFLARE__TURNSTILE")
    );
}

#[test]
fn a_subset_keeps_one_subtree_and_its_real_spellings() {
    let sliced = schema().subset("csp");
    assert_eq!(
        paths(&sliced),
        ["csp.hash_inline_scripts", "csp.cloudflare.turnstile"]
    );
    // The loader variables are not part of any subtree, and a page showing only `csp` still has
    // to say where the configuration file comes from.
    assert_eq!(sliced.loader.len(), 3);
    assert_eq!(
        key(&sliced, "csp.cloudflare.turnstile").env.as_deref(),
        Some("PORTFOLIO_CSP__CLOUDFLARE__TURNSTILE")
    );
}

/// The separating `.` is what stops `csp` from taking `cspx` with it.
#[test]
fn a_subset_matches_whole_segments_only() {
    #[derive(Describe)]
    struct Siblings {
        #[config(nested)]
        csp: Leafy,
        #[config(nested)]
        cspx: Leafy,
    }

    #[derive(Describe)]
    struct Leafy {
        enabled: bool,
    }

    let sliced = Schema::describe::<Siblings>(&Terrace::new("T_").dialect()).subset("csp");
    assert_eq!(paths(&sliced), ["csp.enabled"]);
}

#[test]
fn an_empty_subset_prefix_keeps_everything() {
    assert_eq!(paths(&schema().subset("")), paths(&schema()));
}

#[test]
fn a_custom_column_set_is_rendered_in_order() {
    let markdown = schema().to_markdown_with(&[Column::Path, Column::SecretsFile]);
    assert!(markdown.contains("| TOML | Secrets file |"));
    assert!(markdown.contains("| `github.token` | `github__token` |"));
}

/// Two fields resolving to one key path is a bug in the annotations, and a table that lists a
/// key twice is worse than one that refuses to be generated.
#[test]
#[should_panic(expected = "`same` is described twice")]
fn a_colliding_rename_is_refused() {
    #[derive(Describe)]
    struct Collides {
        same: bool,
        #[serde(rename = "same")]
        other: bool,
    }

    let _ = Schema::describe::<Collides>(&Terrace::new("T_").dialect());
}

/// Every shape a default value can take, rendered the way an operator would have to type it back
/// into a TOML file. A `Dict` at a leaf means the field wanted `#[config(nested)]`, and is shown
/// as an inline table rather than dropped, so the output says what is actually there.
#[test]
fn every_kind_of_default_value_renders() {
    // `#[serde(default)]` so none of these is *required*: a required key reports no default at all,
    // which is a different property, tested above.
    #[derive(Serialize, Deserialize, Default, Describe)]
    #[serde(default)]
    struct Shapes {
        text: String,
        empty: String,
        flag: bool,
        letter: char,
        whole: u64,
        negative: i64,
        fraction: f64,
        list: Vec<String>,
        nested_list: Vec<Vec<u8>>,
        table: std::collections::BTreeMap<String, u8>,
        absent: Option<u8>,
    }

    let schema = Schema::describe::<Shapes>(&Terrace::new("T_").dialect())
        .with_defaults_from(&Shapes {
            text: "public".to_owned(),
            empty: String::new(),
            flag: true,
            letter: 'x',
            whole: 16,
            negative: -1,
            fraction: 1.5,
            list: vec!["Portfolio".to_owned(), "actions".to_owned()],
            nested_list: vec![vec![1, 2]],
            table: [("a".to_owned(), 1u8)].into_iter().collect(),
            absent: None,
        })
        .unwrap();

    let rendered = |path: &str| key(&schema, path).default.clone();
    assert_eq!(rendered("text").as_deref(), Some("public"));
    // Quoted, so an empty default is distinguishable from an absent one in a rendered cell.
    assert_eq!(rendered("empty").as_deref(), Some("\"\""));
    assert_eq!(rendered("flag").as_deref(), Some("true"));
    assert_eq!(rendered("letter").as_deref(), Some("x"));
    assert_eq!(rendered("whole").as_deref(), Some("16"));
    assert_eq!(rendered("negative").as_deref(), Some("-1"));
    assert_eq!(rendered("fraction").as_deref(), Some("1.5"));
    assert_eq!(rendered("list").as_deref(), Some("[Portfolio, actions]"));
    assert_eq!(rendered("nested_list").as_deref(), Some("[[1, 2]]"));
    assert_eq!(rendered("table").as_deref(), Some("{ a = 1 }"));
    // Absent and null render the same, because they mean the same to an operator.
    assert_eq!(rendered("absent"), None);
}

/// A configuration type that contains itself has no finite set of keys, so there is no correct
/// output, only a stack overflow or this.
#[test]
#[should_panic(expected = "nests more than 32 levels deep")]
fn a_type_that_contains_itself_is_refused_rather_than_overflowing_the_stack() {
    struct Cyclic;

    impl Describe for Cyclic {
        fn describe(sink: &mut terrace_config::schema::Sink) {
            sink.nested("down", Self::describe);
        }
    }

    let _ = Schema::describe::<Cyclic>(&Terrace::new("T_").dialect());
}

/// Nesting right up to the limit is legal: the guard is for a type with no bottom, not for a
/// configuration that happens to be deep.
#[test]
fn nesting_to_the_limit_is_allowed() {
    struct Deep;

    impl Describe for Deep {
        fn describe(sink: &mut terrace_config::schema::Sink) {
            fn down(sink: &mut terrace_config::schema::Sink, left: usize) {
                if left == 0 {
                    sink.leaf(terrace_config::schema::Leaf::new("bottom").required(true));
                } else {
                    sink.nested("d", move |sink| down(sink, left - 1));
                }
            }
            down(sink, 31);
        }
    }

    let schema = Schema::describe::<Deep>(&Terrace::new("T_").dialect());
    assert_eq!(schema.keys.len(), 1);
    assert!(schema.keys[0].path.ends_with(".bottom"));
}

/// Every column renders for every key, including the ones that have nothing to show. A column
/// that panicked or produced an empty cell on a `None` would break the table it is in.
#[test]
fn every_column_renders_for_every_key() {
    const ALL: &[Column] = &[
        Column::Path,
        Column::Env,
        Column::EnvFile,
        Column::SecretsFile,
        Column::Default,
        Column::DefaultValue,
        Column::Note,
        Column::Flags,
        Column::Required,
        Column::Secret,
        Column::Docs,
    ];

    let markdown = schema()
        .with_defaults_from(&Config::default())
        .unwrap()
        .to_markdown_with(ALL);

    for line in markdown.lines().filter(|line| !line.is_empty()) {
        assert!(line.starts_with('|') && line.ends_with('|'), "{line}");
    }
    let key_table = markdown.split("\n\n").nth(1).expect("two tables");
    for line in key_table.lines().filter(|line| !line.is_empty()) {
        assert_eq!(cell_boundaries(line), ALL.len() + 1, "{line}");
    }
}

/// A `Describe` with no keys at all is a real shape, an empty configuration section, and has to
/// render as a table with a header and no rows rather than as anything malformed.
#[test]
fn a_schema_with_no_keys_still_renders_and_round_trips() {
    struct Empty;

    impl Describe for Empty {
        fn describe(_sink: &mut terrace_config::schema::Sink) {}
    }

    let schema = Terrace::new("T_").schema::<Empty>();
    assert_eq!(schema.keys, Vec::new());

    let markdown = schema.to_markdown();
    assert!(markdown.contains("| TOML |"));

    let parsed: Schema = serde_json::from_str(&schema.to_json().unwrap()).unwrap();
    assert_eq!(parsed.keys, Vec::new());
    assert_eq!(parsed.loader.len(), 2);
}

/// The gap this closes: without a type, a required key shows an em dash for its default and the
/// reader has no way to tell whether to supply a string, a number or a list.
#[test]
fn every_key_reports_the_type_it_takes() {
    #[derive(Serialize, Describe)]
    struct Typed {
        name: String,
        port: u16,
        ratio: f64,
        repos: Vec<String>,
        path: std::path::PathBuf,
        table: std::collections::BTreeMap<String, u8>,
        nested_generic: Vec<Vec<u8>>,
    }

    let schema = Schema::describe::<Typed>(&Terrace::new("T_").dialect());
    let ty = |path: &str| {
        key(&schema, path)
            .ty
            .clone()
            .expect("every leaf has a type")
    };
    assert_eq!(ty("name"), "String");
    assert_eq!(ty("port"), "u16");
    assert_eq!(ty("ratio"), "f64");
    assert_eq!(ty("repos"), "Vec<String>");
    assert_eq!(ty("path"), "std::path::PathBuf");
    assert_eq!(ty("table"), "std::collections::BTreeMap<String, u8>");
    assert_eq!(ty("nested_generic"), "Vec<Vec<u8>>");

    assert!(schema.to_markdown().contains("| `Vec<String>` |"));
}

/// `required` already says whether a key may be left out, so `Option<String>` in the type column
/// would say it a second time and less clearly. What an operator supplies is a `String`.
#[test]
fn an_optional_key_reports_the_type_inside_the_option() {
    #[derive(Serialize, Describe)]
    struct Maybe {
        token: Option<String>,
    }

    let schema = Schema::describe::<Maybe>(&Terrace::new("T_").dialect());
    assert_eq!(key(&schema, "token").ty.as_deref(), Some("String"));
    assert!(!key(&schema, "token").required);
}

/// An enum of unit variants *is* the set of values one key accepts, so `Describe` on it reports
/// those values rather than refusing the shape.
#[test]
fn an_enum_key_reports_the_values_it_accepts() {
    #[derive(Serialize, Describe)]
    #[serde(rename_all = "lowercase")]
    enum LogLevel {
        Trace,
        Debug,
        Info,
    }

    #[derive(Serialize, Describe)]
    struct Observability {
        /// How much the service says.
        #[config(values)]
        log_level: LogLevel,
        /// Only when it is turned on at all.
        #[config(values)]
        fallback: Option<LogLevel>,
    }

    let schema = Schema::describe::<Observability>(&Terrace::new("T_").dialect());
    assert_eq!(key(&schema, "log_level").values, ["trace", "debug", "info"]);
    assert_eq!(key(&schema, "fallback").values, ["trace", "debug", "info"]);

    // The choices are what an operator can act on, so they are what the table prints, with the
    // separating pipes escaped, or they would end the cell.
    let markdown = schema.to_markdown();
    assert!(
        markdown.contains(r"`LogLevel`: `trace` \| `debug` \| `info`"),
        "{markdown}"
    );
}

/// Variant names are `PascalCase` by convention, so `rename_all` means something different for a
/// variant than for a field: `snake_case` has to insert the underscores rather than keep them.
#[test]
fn variant_renaming_follows_serdes_variant_rules() {
    macro_rules! variants {
        ($rule:literal) => {{
            #[derive(Describe)]
            #[serde(rename_all = $rule)]
            enum Rule {
                PlainOld,
                Second,
            }
            <Rule as terrace_config::schema::Values>::VARIANTS
        }};
    }

    assert_eq!(variants!("snake_case"), ["plain_old", "second"]);
    assert_eq!(variants!("SCREAMING_SNAKE_CASE"), ["PLAIN_OLD", "SECOND"]);
    assert_eq!(variants!("kebab-case"), ["plain-old", "second"]);
    assert_eq!(variants!("SCREAMING-KEBAB-CASE"), ["PLAIN-OLD", "SECOND"]);
    assert_eq!(variants!("camelCase"), ["plainOld", "second"]);
    assert_eq!(variants!("PascalCase"), ["PlainOld", "Second"]);
    assert_eq!(variants!("lowercase"), ["plainold", "second"]);
    assert_eq!(variants!("UPPERCASE"), ["PLAINOLD", "SECOND"]);
}

#[test]
fn a_renamed_or_skipped_variant_is_honoured() {
    #[derive(Describe)]
    enum Mixed {
        #[serde(rename = "spelled-out")]
        Renamed,
        #[serde(skip)]
        Hidden,
        Kept,
    }

    assert_eq!(
        <Mixed as terrace_config::schema::Values>::VARIANTS,
        ["spelled-out", "Kept"]
    );
}

/// An alias is a spelling that works. Left out of the schema it is documented nowhere, which is
/// the same class of silent gap as a wrong environment variable pointing the other way.
#[test]
fn serde_aliases_are_reported_as_the_key_paths_they_are() {
    #[derive(Serialize, Describe)]
    struct Aliased {
        #[config(nested)]
        github: Inner,
    }

    #[derive(Serialize, Describe)]
    struct Inner {
        /// The account.
        #[serde(alias = "user", alias = "login")]
        username: String,
    }

    let schema = Schema::describe::<Aliased>(&Terrace::new("T_").dialect());
    // Full paths, so each one's spellings derive exactly as the canonical path's do.
    assert_eq!(
        key(&schema, "github.username").aliases,
        ["github.user", "github.login"]
    );

    let markdown = schema.to_markdown_with(&[Column::Path, Column::Aliases]);
    assert!(markdown.contains("| `github.username` | `github.user`, `github.login` |"));
}

#[test]
fn a_key_with_no_aliases_reports_none() {
    assert_eq!(key(&schema(), "dist_dir").aliases, Vec::<String>::new());
}

/// The whole point of the type column: a required key with no default still tells the reader
/// what shape to supply.
#[test]
fn a_required_key_says_what_to_supply_even_with_no_default() {
    let markdown = schema()
        .with_defaults_from(&Config::default())
        .unwrap()
        .to_markdown();
    let row = markdown
        .lines()
        .find(|line| line.starts_with("| `github.username`"))
        .expect("the required key is in the table");

    assert!(row.contains("| `String` |"), "{row}");
    assert!(row.contains("| required |"), "{row}");
}

/// A key path carrying a NUL produces an environment spelling `std::env::set_var` refuses. POSIX
/// and Windows both forbid `=` in a variable name, and a NUL ends the string that carries it, so a
/// name containing either is one no operator can create. Advertising it is the same false claim as
/// printing the wrong name.
#[test]
fn a_spelling_no_operating_system_could_hold_is_not_advertised() {
    #[derive(Describe)]
    struct One {
        #[serde(rename = "a\0b")]
        nul: bool,
    }

    let schema = Schema::describe::<One>(&Terrace::new("T_").dialect());
    let key = key(&schema, "a\0b");
    assert_eq!(key.env, None);
    assert_eq!(key.env_file, None);
    assert_eq!(key.secrets_file, None);
}

/// The separator and the suffix are parameters too, so an unusable name can come from the
/// dialect rather than from the key.
#[test]
fn an_unusable_dialect_produces_no_spellings() {
    #[derive(Describe)]
    struct Nested {
        #[config(nested)]
        outer: Inner,
    }

    #[derive(Describe)]
    struct Inner {
        leaf: bool,
    }

    // A separator containing `=` lands in the middle of every nested variable name.
    let equals = Terrace::new("T_").nesting_separator("=").schema::<Nested>();
    assert_eq!(key(&equals, "outer.leaf").env, None);

    // A usable `env` does not make the indirection variable usable: the suffix is its own knob.
    let suffix = Terrace::new("T_").file_suffix("=F").schema::<Nested>();
    assert_eq!(
        key(&suffix, "outer.leaf").env.as_deref(),
        Some("T_OUTER__LEAF")
    );
    assert_eq!(key(&suffix, "outer.leaf").env_file, None);
}

/// A secrets-directory key is one entry *in* a directory. A name carrying a path separator names
/// a path instead, and `SecretsDir` reads `file_name()`, which can never contain one.
#[test]
fn a_secrets_file_name_that_would_be_a_path_is_not_advertised() {
    #[derive(Describe)]
    struct Nested {
        #[config(nested)]
        outer: Inner,
    }

    #[derive(Describe)]
    struct Inner {
        leaf: bool,
    }

    for separator in ["/", "\\"] {
        let schema = Terrace::new("T_")
            .nesting_separator(separator)
            .schema::<Nested>();
        assert_eq!(
            key(&schema, "outer.leaf").secrets_file,
            None,
            "separator {separator:?}"
        );
    }
}

/// A key path is not prose, but it is not the table author's to choose either:
/// `#[serde(rename = "a|b")]` puts a cell separator into it, and the `Path` column interpolates
/// that value like any other cell. One unescaped `|` adds a column to that row and the table stops
/// rendering.
#[test]
fn a_pipe_in_a_key_path_does_not_add_a_column() {
    #[derive(Describe)]
    struct Piped {
        #[serde(rename = "da|abase")]
        db: bool,
        normal: bool,
    }

    let markdown = Schema::describe::<Piped>(&Terrace::new("T_").dialect()).to_markdown();
    let widths: Vec<usize> = markdown
        .lines()
        .filter(|line| !line.is_empty())
        .map(cell_boundaries)
        .collect();
    assert!(widths.windows(2).all(|w| w[0] == w[1]), "{markdown}");
    assert!(markdown.contains(r"`da\|abase`"), "{markdown}");
}

/// The same hole in the other table: a loader variable's name comes from `Terrace::reserve` and
/// `Terrace::config_var`, which are the caller's strings.
#[test]
fn a_pipe_in_a_loader_variable_does_not_add_a_column() {
    #[derive(Describe)]
    struct One {
        a: bool,
    }

    let markdown = Terrace::new("T_")
        .config_var("T_CON|FIG")
        .reserve("T_PRO|FILE")
        .schema::<One>()
        .to_markdown();

    let loader_table = markdown.split("\n\n").next().expect("the loader table");
    let widths: Vec<usize> = loader_table
        .lines()
        .filter(|line| !line.is_empty())
        .map(cell_boundaries)
        .collect();
    assert!(widths.windows(2).all(|w| w[0] == w[1]), "{markdown}");
    assert!(markdown.contains(r"`T_CON\|FIG`"), "{markdown}");
    assert!(markdown.contains(r"`T_PRO\|FILE`"), "{markdown}");
}

/// figment's environment layer trims the key it produces, so a path with surrounding whitespace can
/// never come back from it: `TEST_BY ` arrives as `by`, and a schema advertising it would promise
/// to supply `by `. An operator following that would set a variable that quietly fills in a
/// *neighbouring* key, which is worse than one that does nothing.
#[test]
fn a_path_the_environment_layer_would_trim_has_no_environment_spelling() {
    #[derive(Describe)]
    struct Spaced {
        #[serde(rename = "by ")]
        trailing: bool,
        #[serde(rename = " by")]
        leading: bool,
        normal: bool,
    }

    let schema = Schema::describe::<Spaced>(&Terrace::new("T_").dialect());
    assert_eq!(key(&schema, "by ").env, None);
    assert_eq!(key(&schema, " by").env, None);
    assert_eq!(key(&schema, "normal").env.as_deref(), Some("T_NORMAL"));

    // The file layers do not trim, so they can still reach it. The two mechanisms genuinely differ,
    // and the schema reports them separately rather than blanket-refusing the key.
    assert_eq!(key(&schema, "by ").secrets_file.as_deref(), Some("by "));
}

/// figment drops a variable whose key has an empty segment rather than nesting it, so no
/// environment variable supplies such a path.
#[test]
fn a_path_with_an_empty_segment_has_no_environment_spelling() {
    #[derive(Describe)]
    struct Empties {
        #[config(nested)]
        outer: Inner,
    }

    #[derive(Describe)]
    struct Inner {
        #[serde(rename = "")]
        blank: bool,
    }

    let schema = Schema::describe::<Empties>(&Terrace::new("T_").dialect());
    assert_eq!(key(&schema, "outer.").env, None);
}

/// A `///` comment is rustdoc first and table prose second. Putting the whole of it into the
/// `Purpose` cell would force a field carrying four paragraphs of load-bearing explanation to
/// choose between documenting its type properly and rendering a readable table.
#[test]
fn only_the_summary_paragraph_reaches_the_table() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Documented {
        /// Hash the document's inline scripts instead
        /// of allowing `'unsafe-inline'`.
        ///
        /// The two are mutually exclusive: a `script-src` carrying any hash makes a browser
        /// ignore `'unsafe-inline'` entirely.
        ///
        /// So leaving an inline script unhashed blocks it rather than falling back.
        #[serde(default)]
        hash_inline_scripts: bool,
    }

    let schema = Terrace::new("T_").schema::<Documented>();

    // Nothing is lost: the contract carries the whole comment, paragraph breaks and all.
    let docs = &key(&schema, "hash_inline_scripts").docs;
    assert!(docs.contains("mutually exclusive"), "{docs}");
    assert!(
        docs.contains("blocks it rather than falling back"),
        "{docs}"
    );

    let markdown = schema.to_markdown();
    // The summary's own soft wrap is the author's line width, not a break to render.
    assert!(
        markdown
            .contains("Hash the document's inline scripts instead of allowing `'unsafe-inline'`."),
        "{markdown}"
    );
    assert!(!markdown.contains("mutually exclusive"), "{markdown}");
    assert!(!markdown.contains("<br>"), "{markdown}");
}

/// A comment that opens with a list has no leading paragraph. Taking the first block is still the
/// answer: an empty cell would be worse than a flattened one.
#[test]
fn a_comment_with_no_leading_paragraph_still_renders_a_cell() {
    #[derive(Describe)]
    struct Listed {
        /// - one
        /// - two
        ///
        /// Prose below.
        thing: bool,
        // No `///` at all, so there is no summary to find.
        blank: bool,
    }

    let markdown = Schema::describe::<Listed>(&Terrace::new("T_").dialect()).to_markdown();
    assert!(markdown.contains("- one - two"), "{markdown}");
    assert!(!markdown.contains("Prose below"), "{markdown}");
    // An empty comment falls back to the em dash every other empty cell uses.
    assert!(markdown.contains("| — |"), "{markdown}");
}

/// Both file spellings are mechanical (the secrets file is the path with the separator substituted,
/// the indirection variable is the environment name plus a documented suffix), so neither is in the
/// default set. Both are still in the contract, and still available by name.
#[test]
fn the_default_columns_leave_the_file_spellings_out() {
    let markdown = schema().to_markdown();
    let header = markdown
        .lines()
        .find(|line| line.starts_with("| TOML |"))
        .expect("a key table");

    assert_eq!(
        header,
        "| TOML | Type | Environment | Default | Flags | Purpose |"
    );
    assert!(!markdown.contains("_FILE"), "{markdown}");

    // Dropped from the table, not from the schema.
    assert_eq!(
        key(&schema(), "github.token").env_file.as_deref(),
        Some("PORTFOLIO_GITHUB__TOKEN_FILE")
    );
    assert!(
        schema()
            .to_markdown_with(&[Column::Path, Column::EnvFile])
            .contains("PORTFOLIO_GITHUB__TOKEN_FILE")
    );
}

/// A template pipeline concatenating sections has to know whether it must add a separator.
#[test]
fn the_rendered_markdown_ends_with_exactly_one_newline() {
    let markdown = schema().to_markdown();
    assert!(markdown.ends_with("|\n"), "{markdown:?}");
}

/// The escape hatch for a root type that cannot implement `Serialize`: the caller assembles the
/// value, and the schema reads it exactly as it reads a serialised one.
#[test]
fn defaults_can_be_supplied_as_an_already_serialised_value() {
    use figment::value::{Dict, Value};

    let mut github = Dict::new();
    github.insert("ttl_secs".to_owned(), Value::from(30u64));
    let mut root = Dict::new();
    root.insert("github".to_owned(), Value::from(github));

    let schema = schema().with_defaults_from_value(&Value::from(root));

    assert_eq!(
        key(&schema, "github.ttl_secs").default.as_deref(),
        Some("30")
    );
    // A path the value does not carry stays unset rather than inventing one.
    assert_eq!(key(&schema, "csp.hash_inline_scripts").default, None);
}

/// The case the `Serialize` bound bites on, and the reason it is worth documenting: a config
/// holding a secret is what this crate exists for. `secrecy::SecretString` refuses to implement
/// `Serialize` on purpose, so the struct cannot derive it either, unless the field is skipped,
/// which costs nothing because a secret's default is never rendered anyway.
#[test]
fn a_config_holding_a_secret_type_can_still_supply_defaults() {
    use secrecy::SecretString;

    #[derive(Deserialize, Serialize, Default, Describe)]
    struct WithSecret {
        /// Bearer token lifting the GitHub API rate limit.
        #[config(secret)]
        #[serde(skip_serializing)]
        token: Option<SecretString>,
        /// Revalidation interval in seconds.
        #[serde(default)]
        ttl_secs: u64,
    }

    let schema = Terrace::new("T_")
        .schema::<WithSecret>()
        .with_defaults_from(&WithSecret::default())
        .expect("the default config serialises");

    // The skipped field supplies no value, so the key is documented with no default at all, which
    // is the truth, and is what `secret` would have redacted to anyway.
    assert!(key(&schema, "token").secret);
    assert_eq!(key(&schema, "token").default, None);
    assert_eq!(key(&schema, "ttl_secs").default.as_deref(), Some("0"));
}

/// A workspace whose binaries read different halves of one configuration has no single root type.
/// Merging the roots they actually load is what keeps the document tied to them, rather than to
/// an aggregate struct that exists for the generator and can drift from both.
#[test]
fn merging_two_roots_unions_their_keys_and_loader_variables() {
    #[derive(Describe)]
    struct Server {
        #[config(nested)]
        csp: Csp,
    }

    #[derive(Describe)]
    struct Updater {
        #[config(nested)]
        github: Github,
    }

    let terrace = Terrace::new("PORTFOLIO_").reserve("PORTFOLIO_PROFILE");
    let merged = terrace
        .schema::<Server>()
        .merge(terrace.schema::<Updater>());

    // `self` first, then what `other` adds. Declaration order survives within each half.
    assert_eq!(
        paths(&merged),
        [
            "csp.hash_inline_scripts",
            "csp.cloudflare.turnstile",
            "github.username",
            "github.token",
            "github.ttl_secs",
        ]
    );
    // The loader variables are the same on both sides, so they are kept once rather than doubled.
    assert_eq!(merged.loader.len(), terrace.schema::<Server>().loader.len());
    assert_eq!(merged.schema_version, SCHEMA_VERSION);
}

/// Two binaries reading one shared key is the normal case in a workspace, not a mistake, so an
/// identical description on both sides is kept once rather than refused.
#[test]
fn a_key_described_the_same_way_on_both_sides_is_kept_once() {
    let merged = schema().merge(schema());
    assert_eq!(paths(&merged), paths(&schema()));
}

/// Two *different* descriptions of one key is the collision `Sink::leaf` already refuses, for the
/// same reason: a table that quietly picks one is worse than one that refuses to be generated.
#[test]
#[should_panic(expected = "described twice and differently")]
fn a_key_described_differently_on_each_side_is_refused() {
    #[derive(Describe)]
    struct Left {
        /// One thing.
        shared: bool,
    }

    #[derive(Describe)]
    struct Right {
        /// Something else entirely.
        shared: bool,
    }

    let terrace = Terrace::new("T_");
    let _ = terrace.schema::<Left>().merge(terrace.schema::<Right>());
}

/// Every environment spelling in a schema is derived from its dialect, so merging across two
/// dialects would produce a document whose rows have to be read under two sets of rules.
#[test]
#[should_panic(expected = "different dialects")]
fn schemas_of_different_dialects_cannot_be_merged() {
    let _ = Terrace::new("A_")
        .schema::<Github>()
        .merge(Terrace::new("B_").schema::<Csp>());
}

/// A README with one key table per subsystem wants the loader variables once, above the first of
/// them, not repeated over every table, and not reachable only by clearing a public field.
#[test]
fn each_table_renders_on_its_own() {
    let schema = schema();

    let loader = schema.to_markdown_loader();
    assert!(loader.starts_with("| Variable | Role |"), "{loader}");
    assert!(loader.contains("PORTFOLIO_CONFIG"), "{loader}");
    assert!(!loader.contains("github.username"), "{loader}");
    assert!(loader.ends_with("|\n"), "{loader:?}");

    let keys = schema.to_markdown_keys(Column::DEFAULT);
    assert!(keys.starts_with("| TOML | Type |"), "{keys}");
    assert!(keys.contains("github.username"), "{keys}");
    assert!(!keys.contains("PORTFOLIO_CONFIG |"), "{keys}");
    assert!(keys.ends_with("|\n"), "{keys:?}");

    // The pair is still exactly what it was: the halves, one blank line apart.
    assert_eq!(schema.to_markdown(), format!("{loader}\n{keys}"));
}

/// The loader table has no header of its own to render when there are no variables: a header with
/// no rows promises variables that do not exist. The key table is the opposite case, and the two
/// are deliberately not symmetric.
#[test]
fn an_empty_loader_table_is_empty_rather_than_a_bare_header() {
    struct Empty;
    impl Describe for Empty {
        fn describe(_sink: &mut terrace_config::schema::Sink) {}
    }

    let bare = Schema::describe::<Config>(&Terrace::new("T_").dialect());
    assert_eq!(bare.loader, Vec::new());
    assert_eq!(bare.to_markdown_loader(), "");
    // With nothing above it, the whole rendering is the key table, with no leading blank line.
    assert_eq!(bare.to_markdown(), bare.to_markdown_keys(Column::DEFAULT));

    let keyless = Terrace::new("T_").schema::<Empty>();
    assert_eq!(
        keyless.to_markdown_keys(Column::DEFAULT),
        "| TOML | Type | Environment | Default | Flags | Purpose |\n|---|---|---|---|---|---|\n"
    );
}

// ---------------------------------------------------------------------------------------------
// The two renderings that write a *file*.
//
// These are the tests that matter most, because the failure mode is worse. A reference table that
// has drifted reads wrong; a `config.example.toml` that has drifted is *copied* into a deployment,
// as the config a service actually loads; and a JSON Schema that has drifted tells an editor to
// underline a key that is perfectly valid.
//
// So the property under test is not "the string looks right". It is that the generated file goes
// back through a real TOML parse and a real `serde` extraction and arrives at the values it was
// rendered from.
// ---------------------------------------------------------------------------------------------

/// The example, from the same fixture every other test uses.
fn example() -> String {
    schema()
        .with_defaults_from(&Config::default())
        .expect("the default config serialises")
        .to_toml_example()
}

/// Uncomment every assignment in a generated example, leaving its prose alone.
///
/// What an operator does to the file, mechanically: it is how the claim "a commented line and a
/// deleted line mean the same thing" is checked rather than asserted.
fn uncomment(example: &str) -> String {
    example
        .lines()
        .map(|line| {
            line.strip_prefix("# ")
                .filter(|rest| is_assignment(rest))
                .unwrap_or(line)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a line is `key = value` rather than prose that happens to contain an `=`.
fn is_assignment(line: &str) -> bool {
    line.split_once(" = ").is_some_and(|(key, _)| {
        !key.is_empty()
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '"')
    })
}

/// Extracts a `Config` from TOML text, as the loader's own TOML layer would.
fn load(toml: &str) -> Config {
    Figment::new()
        .merge(Toml::string(toml))
        .extract()
        .unwrap_or_else(|e| panic!("the generated example does not load: {e}\n\n{toml}"))
}

/// The whole point of the rendering: what it writes is a file the loader reads.
///
/// Everything with a default is commented out, so this is the *empty* case: the generated file with
/// nothing filled in has to load, carrying the placeholder at each required key and the serde
/// default everywhere else.
#[test]
fn the_generated_example_loads_unedited() {
    let loaded = load(&example());

    assert_eq!(loaded.github.username, "<value>");
    assert_eq!(loaded.dist_dir, "public");
    assert_eq!(loaded.github.ttl_secs, 0);
    assert_eq!(loaded.github.token, None);
}

/// Uncommenting the file gives back the values it was rendered from.
///
/// This is what makes a commented line and a deleted line the same thing, and it is the assertion
/// that catches a default written as the wrong *type*: `dist_dir = public` does not parse, and
/// `ttl_secs = "0"` parses and then fails to deserialise.
#[test]
fn uncommenting_the_example_reproduces_the_defaults() {
    let loaded = load(&uncomment(&example()));

    assert_eq!(loaded.dist_dir, "public");
    assert_eq!(loaded.github.ttl_secs, 0);
    assert!(!loaded.csp.hash_inline_scripts);
    assert!(!loaded.csp.cloudflare.turnstile);
    // The one value that does not come back, because it was never written down.
    assert_eq!(loaded.github.token.as_deref(), Some("<secret>"));
}

/// A default that *is* a credential is exactly the case this file must not carry: it is committed.
#[test]
fn a_secret_default_never_reaches_the_example() {
    let example = example();

    assert!(!example.contains("hunter2"), "{example}");
    assert!(example.contains(r#"# token = "<secret>""#), "{example}");
    assert!(
        example.contains("Secret: the value below is a placeholder."),
        "{example}"
    );
}

/// The uncommented lines are exactly the required keys, so the generated file is both the whole
/// reference and the shortest file that loads.
#[test]
fn only_required_keys_are_uncommented() {
    for line in example()
        .lines()
        .filter(|line| !(line.is_empty() || line.starts_with('#') || line.starts_with('[')))
    {
        assert!(line.starts_with("username = "), "{line}");
    }
}

/// A reserved key is read from the environment before this file exists, so the file says so
/// rather than offering a key that a file may not supply.
#[test]
fn a_reserved_key_is_commented_out_with_its_reason() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Reserved {
        /// Which profile the service runs under.
        #[serde(default)]
        profile: String,
    }

    let example = Terrace::new("PORTFOLIO_")
        .reserve("PORTFOLIO_PROFILE")
        .schema::<Reserved>()
        .to_toml_example();

    assert!(
        example.contains("# Reserved: only PORTFOLIO_PROFILE supplies this key; a file may not."),
        "{example}"
    );
    assert!(example.contains(r#"# profile = "<value>""#), "{example}");
}

/// An unquoted key containing a space is not a key at all, and one containing a dot is a
/// different key. `#[serde(rename = "…")]` accepts both.
#[test]
fn a_key_that_cannot_be_bare_is_quoted() {
    struct Renamed;
    impl Describe for Renamed {
        fn describe(sink: &mut Sink) {
            sink.leaf(Leaf::new("log level").ty("String").required(true));
        }
    }

    let example = Terrace::new("T_")
        .schema::<Renamed>()
        .to_toml_example_with(&TomlExample::new().header(false).spellings(false));

    assert_eq!(
        example,
        concat!(
            "# Type: String\n",
            "# Required: nothing loads until this key is supplied.\n",
            "\"log level\" = \"<value>\"\n",
        )
    );
}

/// The renderings are one walk over one schema, so the file grouped into tables and the flat
/// table of paths cannot disagree about what the configuration is.
#[test]
fn the_example_carries_every_key_the_table_does() {
    let schema = schema().with_defaults_from(&Config::default()).unwrap();
    let example = schema.to_toml_example();

    for key in &schema.keys {
        let name = key.path.rsplit('.').next().expect("a path has a segment");
        assert!(
            example.contains(&format!("{name} = ")),
            "`{}` is in the table and not in the file:\n{example}",
            key.path
        );
    }
}

/// The preamble names the variables that decide whether this file is read at all: the ones no
/// derive can see, and the ones an operator needs before any key matters.
#[test]
fn the_preamble_names_the_loader_variables() {
    let example = example();
    assert!(example.contains("PORTFOLIO_CONFIG"), "{example}");
    assert!(example.contains("PORTFOLIO_SECRETS_DIR"), "{example}");

    let bare = schema()
        .with_defaults_from(&Config::default())
        .unwrap()
        .to_toml_example_with(&TomlExample::new().header(false));
    assert!(!bare.contains("PORTFOLIO_CONFIG"), "{bare}");
    assert!(bare.starts_with("# Bundle directory"), "{bare}");
}

// ---- the JSON Schema ----

/// The document, from the same fixture.
fn json_schema() -> serde_json::Value {
    let rendered = schema()
        .with_defaults_from(&Config::default())
        .expect("the default config serialises")
        .to_json_schema()
        .expect("the document serialises");
    serde_json::from_str(&rendered).expect("the rendering is JSON")
}

/// A nested key is a nested object, exactly as it is in the file it validates.
#[test]
fn the_json_schema_nests_the_way_the_file_does() {
    let document = json_schema();

    assert_eq!(document["$schema"], json!(DRAFT_2020_12));
    assert_eq!(document["type"], json!("object"));
    assert_eq!(
        document["properties"]["csp"]["properties"]["cloudflare"]["properties"]["turnstile"]["type"],
        json!("boolean")
    );
    assert_eq!(
        document["properties"]["dist_dir"]["default"],
        json!("public")
    );
    assert_eq!(
        document["properties"]["github"]["properties"]["ttl_secs"]["minimum"],
        json!(0)
    );
}

/// A key with no default makes the table holding it mandatory too: an operator cannot supply
/// `github.username` without writing `[github]`.
#[test]
fn a_required_key_makes_its_table_required() {
    let document = json_schema();

    assert_eq!(document["required"], json!(["github"]));
    assert_eq!(
        document["properties"]["github"]["required"],
        json!(["username"])
    );
    assert!(
        document["properties"]["csp"].get("required").is_none(),
        "{document}"
    );
}

/// A secret is annotated rather than valued. The default was redacted before it reached the
/// schema, and there is nothing here to put back.
#[test]
fn a_secret_is_write_only_and_has_no_default() {
    let token = &json_schema()["properties"]["github"]["properties"]["token"];

    assert_eq!(token["writeOnly"], json!(true));
    assert!(token.get("default").is_none(), "{token}");
}

/// A misspelled key is silently ignored by `serde`, which is the silent misconfiguration these
/// layers exist to remove. Closed by default, and openable for a document that is only part of a
/// larger one.
#[test]
fn the_document_is_closed_by_default() {
    assert_eq!(json_schema()["additionalProperties"], json!(false));

    let open = schema()
        .to_json_schema_with(&JsonSchema::new().closed(false))
        .unwrap();
    let open: serde_json::Value = serde_json::from_str(&open).unwrap();
    assert!(open.get("additionalProperties").is_none(), "{open}");
    assert!(
        open["properties"]["csp"]
            .get("additionalProperties")
            .is_none(),
        "{open}"
    );
}

/// A fixed set of values is stronger than any type, and it is the one thing an editor can
/// complete for the operator.
#[test]
fn a_choice_becomes_an_enum() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    #[serde(rename_all = "lowercase")]
    enum Level {
        Trace,
        #[default]
        Info,
    }

    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Observability {
        /// How much the service says.
        #[config(values)]
        #[serde(default)]
        log_level: Level,
    }

    let rendered = Terrace::new("T_")
        .schema::<Observability>()
        .to_json_schema()
        .unwrap();
    let document: serde_json::Value = serde_json::from_str(&rendered).unwrap();
    let level = &document["properties"]["log_level"];

    assert_eq!(level["type"], json!("string"));
    assert_eq!(level["enum"], json!(["trace", "info"]));
}

/// A type this crate cannot interpret constrains nothing, rather than being guessed at. A schema
/// that rejects a file the loader would have accepted stops a deployment that was correct.
#[test]
fn an_unknown_type_constrains_nothing() {
    struct Opaque;
    impl Describe for Opaque {
        fn describe(sink: &mut Sink) {
            sink.leaf(Leaf::new("pool").ty("crate::db::Pool"));
        }
    }

    let rendered = Terrace::new("T_")
        .schema::<Opaque>()
        .to_json_schema()
        .unwrap();
    let document: serde_json::Value = serde_json::from_str(&rendered).unwrap();

    assert!(
        document["properties"]["pool"].get("type").is_none(),
        "{document}"
    );
}

/// A reserved key is not a property. With the document closed, a file that sets one is flagged,
/// which is what the loader says about it too.
#[test]
fn a_reserved_key_is_not_a_property() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Reserved {
        /// Which profile the service runs under.
        #[serde(default)]
        profile: String,
        /// Anything else.
        #[serde(default)]
        other: String,
    }

    let rendered = Terrace::new("PORTFOLIO_")
        .reserve("PORTFOLIO_PROFILE")
        .schema::<Reserved>()
        .to_json_schema()
        .unwrap();
    let document: serde_json::Value = serde_json::from_str(&rendered).unwrap();

    assert!(
        document["properties"].get("profile").is_none(),
        "{document}"
    );
    assert!(document["properties"].get("other").is_some(), "{document}");
}

/// An alias is a spelling the loader accepts, so a closed schema that left it out would underline
/// a file that loads. Either spelling satisfies a required key, which `required` alone cannot say.
#[test]
fn an_alias_is_a_property_of_its_own() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Aliased {
        /// User whose repositories are listed.
        #[serde(alias = "user")]
        username: String,
    }

    let rendered = Terrace::new("T_")
        .schema::<Aliased>()
        .to_json_schema()
        .unwrap();
    let document: serde_json::Value = serde_json::from_str(&rendered).unwrap();

    assert_eq!(document["properties"]["user"]["type"], json!("string"));
    assert_eq!(
        document["properties"]["user"]["description"],
        json!("Another spelling of `username`.")
    );
    // Not `required`, which would demand the canonical spelling and reject the alias.
    assert!(document.get("required").is_none(), "{document}");
    assert_eq!(
        document["allOf"],
        json!([{ "anyOf": [{ "required": ["username"] }, { "required": ["user"] }] }])
    );
}

/// Draft-07 is what Helm validates `values.schema.json` against, and the only thing that changes
/// is the URI naming the dialect.
#[test]
fn the_dialect_is_a_choice() {
    let latest = schema().to_json_schema().unwrap();
    let helm = schema()
        .to_json_schema_with(&JsonSchema::new().meta_schema(DRAFT_07))
        .unwrap();

    assert_eq!(
        helm.replace(DRAFT_07, DRAFT_2020_12),
        latest,
        "only the dialect differs"
    );
}

// ---- what one element of a container-typed key holds ----

/// A route: a struct with keys of its own, one of them nested and one of them a choice. Every
/// shape the element walk has to carry, in the smallest type that carries them.
#[derive(Deserialize, Serialize, Default, Describe)]
struct Route {
    /// Name shown in the log line.
    name: String,
    /// Where the route delivers.
    #[config(nested)]
    target: Target,
    /// Lowest severity this route accepts.
    #[config(values)]
    #[serde(default)]
    min_severity: Severity,
}

#[derive(Deserialize, Serialize, Default, Describe)]
struct Target {
    /// Channel the card is posted to.
    #[serde(default)]
    id: u16,
}

#[derive(Deserialize, Serialize, Default, Describe)]
#[serde(rename_all = "lowercase")]
enum Severity {
    #[default]
    Info,
    Critical,
}

#[derive(Deserialize, Serialize, Default, Describe, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
enum Method {
    #[default]
    Get,
    Post,
}

/// Deliberately not `Describe`: the keys under it are operator-chosen names, and the producer
/// that owns this shape has said so. The feature must not force it to opt in.
///
/// Generic on purpose. The derive refuses a *bare* name it can read nothing from, so a fixture that
/// has to reach the runtime interpreter with a meaningless spelling has to be one of the shapes the
/// derive leaves alone, and what is under test is that module, which must keep publishing
/// `{"type": "object"}` for a map whose value it cannot name.
#[derive(Deserialize, Serialize, Default)]
struct Opaque<T> {
    region: T,
}

#[derive(Deserialize, Serialize, Default, Describe)]
struct Containers {
    /// Routes declared in the file.
    #[config(element)]
    #[serde(default)]
    routes: Vec<Route>,
    /// Peers, by name.
    #[config(element)]
    #[serde(default)]
    peers: std::collections::BTreeMap<String, Target>,
    /// Methods each path forwards.
    #[config(element_values)]
    #[serde(default)]
    paths: std::collections::HashMap<String, std::collections::HashSet<Method>>,
    /// Buckets, by the route name an operator chose.
    #[serde(default)]
    entries: std::collections::HashMap<String, Opaque<String>>,
}

/// The described schema of the fixture above.
fn containers() -> Schema {
    Terrace::new("T_")
        .schema::<Containers>()
        .with_defaults_from(&Containers::default())
        .expect("the default config serialises")
}

/// The one thing this must not do. An array index is not a key segment and no environment
/// variable names one, so an element's fields are a nested schema and never a row of their own.
#[test]
fn an_element_adds_no_keys() {
    let schema = containers();
    let paths: Vec<&str> = schema.keys.iter().map(|key| key.path.as_str()).collect();

    assert_eq!(paths, ["routes", "peers", "paths", "entries"]);
}

/// The whole point: `Vec<Route>` published `{"type": "array"}` and nothing about the element, and
/// a chart had to hand-transcribe the struct to say more.
#[test]
fn a_sequence_of_a_describing_struct_carries_its_element_shape() {
    let schema = containers();
    let routes = schema.keys[0]
        .constraint
        .as_ref()
        .expect("an array of described routes");

    assert_eq!(routes["type"], json!("array"));
    let item = &routes["items"];
    assert_eq!(item["type"], json!("object"));
    assert_eq!(item["properties"]["name"]["type"], json!("string"));
    assert_eq!(
        item["properties"]["name"]["description"],
        json!("Name shown in the log line.")
    );
    // `#[config(nested)]` inside the element is a level of the element, not a key path.
    assert_eq!(
        item["properties"]["target"]["properties"]["id"]["maximum"],
        json!(65_535)
    );
    // `#[config(values)]` inside the element is the same choice it would be at the top level.
    assert_eq!(
        item["properties"]["min_severity"]["enum"],
        json!(["info", "critical"])
    );
    // A field of an element that nothing defaults is required *of the element*: no environment
    // variable and no mounted file reaches inside an array element, so the document is the only
    // layer that could supply it.
    assert_eq!(item["required"], json!(["name"]));
}

/// A map is an object over its value type, and a described value type fills the same position
/// `additionalProperties` already held for a value type the tokens could name.
#[test]
fn a_map_of_a_describing_struct_carries_its_element_under_additional_properties() {
    let schema = containers();
    let peers = schema.keys[1]
        .constraint
        .as_ref()
        .expect("an object of described targets");

    assert_eq!(peers["type"], json!("object"));
    assert_eq!(
        peers["additionalProperties"]["properties"]["id"]["type"],
        json!("integer")
    );
}

/// The composition case, and the one that shows this is not only about structs: both containers
/// were already read correctly and only the innermost element was blank.
#[test]
fn a_map_of_sets_reaches_the_element_enum_through_both() {
    let schema = containers();
    let paths = schema.keys[2]
        .constraint
        .as_ref()
        .expect("an object of sets of methods");

    assert_eq!(paths["type"], json!("object"));
    let set = &paths["additionalProperties"];
    assert_eq!(set["type"], json!("array"));
    assert_eq!(set["uniqueItems"], json!(true));
    assert_eq!(
        set["items"],
        json!({ "type": "string", "enum": ["GET", "POST"] })
    );
}

/// Opt-in, and nothing changes for a container that did not. A producer whose element type is
/// deliberately a leaf keeps the bytes it published before this existed.
#[test]
fn a_container_whose_element_describes_nothing_emits_what_it_always_did() {
    let schema = containers();
    let entries = schema.keys[3]
        .constraint
        .as_ref()
        .expect("an object of something");

    assert_eq!(*entries, json!({ "type": "object" }));
}

/// Document space only. The environment layer still carries the whole container as one TOML
/// literal, and an element schema says nothing about the characters of one.
#[test]
fn an_element_schema_leaves_the_text_constraint_alone() {
    let schema = containers();
    let described = &schema.keys[0];
    let undescribed = &schema.keys[3];

    assert_eq!(described.text_form, undescribed.text_form);
    assert_eq!(described.text_constraint, undescribed.text_constraint);
}

/// The rendering an editor and a Helm chart read carries the same shape, nested at the key's
/// position, and closes the element's objects for the reason it closes the document's own.
#[test]
fn the_json_schema_renders_the_element_shape() {
    let rendered = containers()
        .to_json_schema()
        .expect("the document serialises");
    let document: serde_json::Value =
        serde_json::from_str(&rendered).expect("the rendering is JSON");

    let item = &document["properties"]["routes"]["items"];
    assert_eq!(item["properties"]["name"]["type"], json!("string"));
    assert_eq!(item["additionalProperties"], json!(false));
    assert_eq!(
        item["properties"]["target"]["additionalProperties"],
        json!(false)
    );
    // A map's `additionalProperties` is a schema and must be recursed into, never overwritten with
    // `false`, which would turn "every value looks like this" into "there are no values".
    assert_eq!(
        document["properties"]["peers"]["additionalProperties"]["properties"]["id"]["type"],
        json!("integer")
    );
    assert_eq!(
        document["properties"]["peers"]["additionalProperties"]["additionalProperties"],
        json!(false)
    );
}

/// Whether an undeclared key is an error is the rendering's question, so an open document leaves
/// the element open too. `Key::constraint` is open either way: it is the certainly-true half, and
/// `serde` accepts a field nobody declared unless the struct says otherwise.
#[test]
fn an_open_document_leaves_the_element_open() {
    let rendered = containers()
        .to_json_schema_with(&JsonSchema::new().closed(false))
        .expect("the document serialises");
    let document: serde_json::Value =
        serde_json::from_str(&rendered).expect("the rendering is JSON");

    let item = &document["properties"]["routes"]["items"];
    assert_eq!(item["properties"]["name"]["type"], json!("string"));
    assert!(item.get("additionalProperties").is_none(), "{item}");
}

/// A hand-written `Describe` reports whatever type text it likes, so the composition has to
/// refuse a type with no element position rather than claim the key *is* one element.
#[test]
fn a_reported_element_on_a_key_that_is_not_a_container_is_dropped() {
    struct Mistaken;

    impl Describe for Mistaken {
        fn describe(sink: &mut Sink) {
            sink.repeated(
                Leaf::new("route").ty("RouteConfig"),
                Element::Fields(<Route as Describe>::describe),
            );
        }
    }

    let schema = Schema::describe::<Mistaken>(&Terrace::new("T_").dialect());
    assert_eq!(schema.keys.len(), 1);
    assert!(schema.keys[0].constraint.is_none(), "{:?}", schema.keys[0]);
}

/// An element type whose elements contain itself is cyclic exactly as a field of itself is, and has
/// no finite shape to describe, only a stack overflow or this.
#[test]
#[should_panic(expected = "nests more than 32 levels deep")]
fn an_element_that_contains_itself_is_refused_rather_than_overflowing_the_stack() {
    struct Cyclic;

    impl Describe for Cyclic {
        fn describe(sink: &mut Sink) {
            sink.repeated(
                Leaf::new("children").ty("Vec<Cyclic>"),
                Element::Fields(Self::describe),
            );
        }
    }

    let _ = Schema::describe::<Cyclic>(&Terrace::new("T_").dialect());
}

// ---- what a type cannot say about a number, and what a struct can say about itself ----

/// A domain newtype: not a spelling `rust_type` recognises, so the annotated interval is the whole
/// of what a schema can say about it. The case `range` exists for, in the smallest type that is
/// one.
#[derive(Deserialize, Serialize, Default)]
struct Fraction(f32);

/// A struct that refuses a key it did not declare, holding one that does not. Both halves matter:
/// the schema has to close the first without closing the second, or it is publishing a rule the
/// deserialiser does not have.
#[derive(Deserialize, Serialize, Default, Describe)]
#[serde(deny_unknown_fields)]
struct Sealed {
    /// Where the peer is reached.
    upstream: String,
    /// How the peer is addressed.
    #[config(nested)]
    target: Target,
}

#[derive(Deserialize, Serialize, Default, Describe)]
struct Bounded {
    /// Share of requests that are traced.
    #[config(range(min = 0.0, max = 1.0))]
    #[serde(default)]
    sample_rate: f32,
    /// Workers, which must leave one core for the reactor.
    #[config(range(min = 1, max = 63))]
    #[serde(default)]
    workers: u16,
    /// Retries, annotated looser than the type already is.
    #[config(range(max = 100_000))]
    #[serde(default)]
    retries: u16,
    /// A share of a whole, in a type that says none of that.
    #[config(range(min = 0.0, exclusive_max = 1.0))]
    #[serde(default)]
    ratio: Fraction,
    /// Backoff multipliers, none of which may shrink the wait.
    #[config(range(exclusive_min = 1.0))]
    #[serde(default)]
    backoff: Vec<f64>,
    /// Weights per bucket, each one a fraction.
    #[config(range(min = 0.0, max = 1.0))]
    #[serde(default)]
    weights: std::collections::BTreeMap<String, Vec<f32>>,
    /// Peers, by the name an operator chose.
    #[config(element)]
    #[serde(default)]
    peers: std::collections::BTreeMap<String, Sealed>,
}

/// The described schema of the fixture above.
fn bounded() -> Schema {
    Terrace::new("T_").schema::<Bounded>()
}

/// The constraint of one key, which is where everything below lands.
fn constraint(schema: &Schema, path: &str) -> serde_json::Value {
    key(schema, path)
        .constraint
        .clone()
        .unwrap_or_else(|| panic!("`{path}` is unconstrained"))
}

/// The whole point of the attribute: `f32` publishes `{"type": "number"}` and every consumer that
/// knew the value was a fraction wrote the two keywords itself.
#[test]
fn a_bound_says_the_thing_the_type_cannot() {
    let rate = constraint(&bounded(), "sample_rate");

    assert_eq!(rate["type"], json!("number"));
    assert_eq!(rate["minimum"], json!(0.0));
    assert_eq!(rate["maximum"], json!(1.0));
}

/// A bound narrows what the spelling justified. `u16` was already `0..=65535`, and the annotation
/// says which of those the service will take.
#[test]
fn a_bound_narrows_what_the_type_already_justified() {
    let workers = constraint(&bounded(), "workers");

    assert_eq!(workers["type"], json!("integer"));
    assert_eq!(workers["minimum"], json!(1));
    assert_eq!(workers["maximum"], json!(63));
}

/// The rule the whole module is written around, one attribute further out: `maximum` is one
/// keyword, so a looser annotation would *replace* the exact bound rather than sit beside it, and
/// the schema would then accept a file the loader refuses.
#[test]
fn a_bound_that_would_widen_the_type_is_dropped() {
    let retries = constraint(&bounded(), "retries");

    assert_eq!(retries["maximum"], json!(65_535));
    assert_eq!(retries["minimum"], json!(0));
}

/// An integer literal stays an integer on the way out. `minimum: 1.0` is a different number to a
/// consumer that walks the keywords itself, and nothing about the annotation asked for a float.
#[test]
fn an_integer_bound_is_published_as_an_integer() {
    let workers = constraint(&bounded(), "workers");

    assert_eq!(
        serde_json::to_string(&workers["minimum"]).expect("a number serialises"),
        "1"
    );
    assert_eq!(
        serde_json::to_string(&workers["maximum"]).expect("a number serialises"),
        "63"
    );
    // And the other way for a float, so the pair is the whole claim: a fraction keeps its point.
    let rate = constraint(&bounded(), "sample_rate");
    assert_eq!(
        serde_json::to_string(&rate["maximum"]).expect("a number serialises"),
        "1.0"
    );
}

/// The exclusive keywords, and the case where the bounds are all there is: a domain newtype has no
/// `type` this crate can publish, and keywords that apply to numbers and nothing else are exactly
/// what is known about it.
#[test]
fn an_exclusive_bound_on_an_unrecognised_type_stands_alone() {
    let ratio = constraint(&bounded(), "ratio");

    assert_eq!(ratio["minimum"], json!(0.0));
    assert_eq!(ratio["exclusiveMaximum"], json!(1.0));
    assert!(ratio.get("type").is_none(), "{ratio}");
    assert!(ratio.get("maximum").is_none(), "{ratio}");
}

/// The position an element fills, reached by the same walk: there is nothing a `minimum` could say
/// about a `Vec`, so it says it about what the vector holds.
#[test]
fn a_bound_on_a_container_lands_on_the_element() {
    let backoff = constraint(&bounded(), "backoff");

    assert_eq!(backoff["type"], json!("array"));
    assert_eq!(backoff["items"]["type"], json!("number"));
    assert_eq!(backoff["items"]["exclusiveMinimum"], json!(1.0));
    assert!(backoff.get("exclusiveMinimum").is_none(), "{backoff}");
}

/// However deep the containers are stacked, for the reason a map of sets reaches a described
/// element through both: the walk was already reading every level and only the bottom was blank.
#[test]
fn a_bound_reaches_the_element_through_stacked_containers() {
    let weights = constraint(&bounded(), "weights");
    let bucket = &weights["additionalProperties"];

    assert_eq!(weights["type"], json!("object"));
    assert_eq!(bucket["type"], json!("array"));
    assert_eq!(bucket["items"]["minimum"], json!(0.0));
    assert_eq!(bucket["items"]["maximum"], json!(1.0));
}

/// A bound applies to the parsed value; the text of an environment variable is a separate
/// question, and a pattern cannot express a numeric range. Nothing about `text_constraint` moves.
#[test]
fn a_bound_leaves_the_text_constraint_alone() {
    let schema = bounded();
    let workers = key(&schema, "workers");

    assert_eq!(workers.text_form, TextForm::Integer);
    let text = workers
        .text_constraint
        .as_ref()
        .expect("an integer's text is described");
    assert_eq!(text["type"], json!("string"));
    assert!(text.get("minimum").is_none(), "{text}");
}

/// The second gap: a described struct and an open map were the same `properties` object, so a
/// misspelt field passed every validator. `deny_unknown_fields` is what tells them apart, and the
/// map around the struct stays open because an operator chooses the names in it.
#[test]
fn a_closed_element_says_so_inside_an_open_map() {
    let peers = constraint(&bounded(), "peers");
    let peer = &peers["additionalProperties"];

    // The map is open: its keys are operator-chosen, and `additionalProperties` is the element
    // schema rather than a `false`.
    assert_eq!(peers["type"], json!("object"));
    assert!(peer.is_object(), "{peers}");

    assert_eq!(peer["properties"]["upstream"]["type"], json!("string"));
    assert_eq!(peer["required"], json!(["upstream"]));
    assert_eq!(peer["additionalProperties"], json!(false));
}

/// One struct saying it is closed does not close the ones inside it. `Target` accepts a field
/// nobody declared, and a schema claiming otherwise would reject a file that loads.
#[test]
fn an_open_struct_inside_a_closed_one_stays_open() {
    let peers = constraint(&bounded(), "peers");
    let target = &peers["additionalProperties"]["properties"]["target"];

    assert_eq!(target["properties"]["id"]["type"], json!("integer"));
    assert!(target.get("additionalProperties").is_none(), "{target}");
}

/// Nothing is claimed for a struct that did not say so. `serde` accepts an undeclared field by
/// default, and this is the assertion that keeps the feature from becoming a default.
#[test]
fn a_struct_that_said_nothing_is_still_open() {
    let routes = containers().keys[0]
        .constraint
        .clone()
        .expect("`routes` carries its element");

    assert_eq!(
        routes["items"]["properties"]["name"]["type"],
        json!("string")
    );
    assert!(
        routes["items"].get("additionalProperties").is_none(),
        "{routes}"
    );
}

/// The rendering's question and the type's are different questions, and a document that answered
/// only the first would leave a level open that the deserialiser closes. With the document open,
/// the type's answer is the one that survives.
#[test]
fn an_open_document_still_reports_a_closed_element() {
    let rendered = bounded()
        .to_json_schema_with(&JsonSchema::new().closed(false))
        .expect("the document serialises");
    let document: serde_json::Value =
        serde_json::from_str(&rendered).expect("the rendering is JSON");

    let peer = &document["properties"]["peers"]["additionalProperties"];
    assert_eq!(peer["additionalProperties"], json!(false));
    assert!(
        document.get("additionalProperties").is_none(),
        "the document itself was asked to stay open"
    );
}

/// A level the type closed must not stop the rendering from closing the levels below it, which is
/// the one way the two answers could have collided.
#[test]
fn a_closed_document_still_closes_what_is_inside_a_closed_element() {
    let rendered = bounded().to_json_schema().expect("the document serialises");
    let document: serde_json::Value =
        serde_json::from_str(&rendered).expect("the rendering is JSON");

    let peer = &document["properties"]["peers"]["additionalProperties"];
    assert_eq!(peer["additionalProperties"], json!(false));
    assert_eq!(
        peer["properties"]["target"]["additionalProperties"],
        json!(false)
    );
}

/// Both attributes are additive, so the version gating a consumer's reading of this document has
/// no reason to move: nothing was added to the document's *shape*. `constraint` already carried
/// `minimum` and `additionalProperties`, and it carries them in more places now.
#[test]
fn neither_attribute_changes_the_shape_of_the_document() {
    assert_eq!(bounded().schema_version, SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 2);
}

// ---- values a trait cannot reach ----

/// Stands in for an enum owned by another crate: nothing here can implement
/// `terrace_config::schema::Values` for it, because the orphan rule sits between an application
/// and both halves of that impl.
///
/// Its own `Deserialize` is the derived one, which is what makes a list of its variant spellings
/// true: the property `#[config(values(…))]` asserts and this crate cannot check. A type whose
/// `Deserialize` converts from something else is the case that must *not* be described this way;
/// `tracing::Level` is the one that turns up, and `docs/SCHEMA.md` works it through.
#[derive(Deserialize, Serialize, Default)]
#[serde(rename_all = "lowercase")]
enum Foreign {
    Trace,
    #[default]
    Info,
}

/// What `#[serde(remote = "…")]` produces, without a foreign crate to be remote to: a local enum
/// whose variants are matched exactly, deriving `Values` for `values_from` to point at.
#[derive(Deserialize, Serialize, Default, Describe)]
#[serde(rename_all = "lowercase")]
enum ForeignDef {
    Trace,
    #[default]
    Info,
}

/// The whole of what the literal form does: the spellings reach the schema, and nothing is asked
/// of the type they describe.
#[test]
fn a_literal_value_list_describes_a_type_no_impl_can_reach() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Observability {
        /// How much the service says.
        #[config(values("trace", "info"))]
        #[serde(default)]
        log_level: Foreign,
    }

    let schema = Terrace::new("T_").schema::<Observability>();
    assert_eq!(key(&schema, "log_level").values, ["trace", "info"]);

    // Reported exactly as the derived form is, which is what keeps every rendering unchanged.
    let rendered = schema.to_json_schema().expect("the document serialises");
    let document: serde_json::Value =
        serde_json::from_str(&rendered).expect("the rendering is JSON");
    let level = &document["properties"]["log_level"];
    assert_eq!(level["type"], json!("string"));
    assert_eq!(level["enum"], json!(["trace", "info"]));

    // And the type column still says what the field is written as, not what the list says.
    assert_eq!(key(&schema, "log_level").ty.as_deref(), Some("Foreign"));
}

/// The route to prefer: the spellings are read off a type rather than retyped, so they cannot drift
/// from what serde matches, and every rendering is identical to the list's.
#[test]
fn values_from_reports_another_types_variants() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Observability {
        /// How much the service says.
        #[config(values_from = "ForeignDef")]
        #[serde(default)]
        log_level: Foreign,
    }

    let schema = Terrace::new("T_").schema::<Observability>();
    assert_eq!(key(&schema, "log_level").values, ["trace", "info"]);
    assert_eq!(key(&schema, "log_level").ty.as_deref(), Some("Foreign"));

    // Byte for byte what the literal list produces, which is what makes the two interchangeable
    // for every consumer.
    let listed = {
        #[derive(Deserialize, Serialize, Default, Describe)]
        struct Listed {
            /// How much the service says.
            #[config(values("trace", "info"))]
            #[serde(default)]
            log_level: Foreign,
        }
        Terrace::new("T_").schema::<Listed>()
    };
    assert_eq!(
        schema.to_json_schema().expect("serialises"),
        listed.to_json_schema().expect("serialises")
    );
}

/// One level down, and through the container the tokens already read.
#[test]
fn element_values_from_reports_another_types_variants() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Observability {
        /// Levels each module is pinned to.
        #[config(element_values_from = "ForeignDef")]
        #[serde(default)]
        module_levels: std::collections::BTreeMap<String, Foreign>,
    }

    let schema = Terrace::new("T_").schema::<Observability>();
    let rendered = schema.to_json_schema().expect("the document serialises");
    let document: serde_json::Value =
        serde_json::from_str(&rendered).expect("the rendering is JSON");

    assert_eq!(
        document["properties"]["module_levels"]["additionalProperties"]["enum"],
        json!(["trace", "info"])
    );
}

/// One level down, which is the position a container of a foreign enum leaves blank.
#[test]
fn a_literal_element_list_describes_a_container_of_one() {
    #[derive(Deserialize, Serialize, Default, Describe)]
    struct Observability {
        /// Levels each module is pinned to.
        #[config(element_values("trace", "info"))]
        #[serde(default)]
        module_levels: std::collections::BTreeMap<String, Foreign>,
    }

    let schema = Terrace::new("T_").schema::<Observability>();
    let rendered = schema.to_json_schema().expect("the document serialises");
    let document: serde_json::Value =
        serde_json::from_str(&rendered).expect("the rendering is JSON");
    let levels = &document["properties"]["module_levels"];

    assert_eq!(levels["type"], json!("object"));
    assert_eq!(
        levels["additionalProperties"]["enum"],
        json!(["trace", "info"])
    );

    // Still one key. An array index is not a key segment however the element was described.
    assert_eq!(paths(&schema), ["module_levels"]);

    // And the environment layer is untouched: the whole map is still one TOML literal.
    assert_eq!(
        key(&schema, "module_levels").text_form,
        TextForm::Structured
    );
}

// ---- the leaf list the derive and the interpreter share ----

/// Aliases for the three spellings this crate reads as strings without depending on the crates
/// they come from.
///
/// Both halves match the *last segment of the type token* and resolve nothing, so an alias named
/// `Url` is exactly the same input as the real one, which is what makes this test possible without
/// `url`, `uuid` and `secrecy` in the dependency list.
mod leaf_alias {
    pub(crate) type Url = String;
    pub(crate) type Uuid = String;
    pub(crate) type SecretString = String;
}

/// Every spelling the crate reads a shape out of, in one struct.
///
/// It holds the two halves of one fact together. The derive's own list decides which of these
/// fields compile at all (a spelling missing from it is refused as publishing nothing), and
/// `rust_type` decides which of them publish a constraint. A leaf recognised by one half and not
/// the other fails here rather than in a consumer's build, and the key count below is what forces a
/// leaf added to either half to arrive with a field of its own.
#[derive(Describe)]
struct Leaves {
    string: String,
    str_slice: &'static str,
    path_buf: std::path::PathBuf,
    path: &'static std::path::Path,
    os_string: std::ffi::OsString,
    os_str: &'static std::ffi::OsStr,
    c_string: std::ffi::CString,
    c_str: &'static std::ffi::CStr,
    secret_string: leaf_alias::SecretString,
    url: leaf_alias::Url,
    uuid: leaf_alias::Uuid,
    ip_addr: std::net::IpAddr,
    ipv4_addr: std::net::Ipv4Addr,
    ipv6_addr: std::net::Ipv6Addr,
    socket_addr: std::net::SocketAddr,
    socket_addr_v4: std::net::SocketAddrV4,
    socket_addr_v6: std::net::SocketAddrV6,
    character: char,
    flag: bool,
    float_32: f32,
    float_64: f64,
    unsigned_8: u8,
    unsigned_16: u16,
    unsigned_32: u32,
    unsigned_64: u64,
    unsigned_128: u128,
    unsigned_size: usize,
    signed_8: i8,
    signed_16: i16,
    signed_32: i32,
    signed_64: i64,
    signed_128: i128,
    signed_size: isize,
    non_zero_u8: std::num::NonZeroU8,
    non_zero_u16: std::num::NonZeroU16,
    non_zero_u32: std::num::NonZeroU32,
    non_zero_u64: std::num::NonZeroU64,
    non_zero_u128: std::num::NonZeroU128,
    non_zero_usize: std::num::NonZeroUsize,
    non_zero_i8: std::num::NonZeroI8,
    non_zero_i16: std::num::NonZeroI16,
    non_zero_i32: std::num::NonZeroI32,
    non_zero_i64: std::num::NonZeroI64,
    non_zero_i128: std::num::NonZeroI128,
    non_zero_isize: std::num::NonZeroIsize,
}

#[test]
fn every_known_leaf_is_read_by_both_halves() {
    let schema = Schema::describe::<Leaves>(&Terrace::new("T_").dialect());
    assert_eq!(schema.keys.len(), 45);
    for entry in &schema.keys {
        assert!(
            entry.constraint.is_some(),
            "`{}` compiled but publishes no constraint",
            entry.path
        );
    }
}

/// The other half of the same fact: a container of any of them is read to the bottom, so it needs
/// no attribute either.
#[test]
fn a_container_of_leaves_is_read_without_an_attribute() {
    #[derive(Describe)]
    struct Containers {
        repos: Vec<String>,
        labels: std::collections::BTreeMap<String, u16>,
        ports: Option<Vec<std::num::NonZeroU16>>,
        digest: [u8; 4],
        nested: std::collections::HashMap<String, std::collections::HashSet<f64>>,
    }

    let schema = Schema::describe::<Containers>(&Terrace::new("T_").dialect());
    for entry in &schema.keys {
        assert!(
            entry.constraint.is_some(),
            "`{}` publishes no constraint",
            entry.path
        );
    }
    assert_eq!(
        constraint(&schema, "labels")["additionalProperties"]["type"],
        json!("integer")
    );
}

// ---- scopes, reported by hand ----

/// A scope says something about the keys inside it and nothing about the keys beside it, and an
/// element is outside every scope: its fields are required of each element that is there, whether
/// or not the key holding them has to be.
#[test]
fn a_scope_covers_its_own_keys_and_stops_at_an_element() {
    struct Item;
    impl Describe for Item {
        fn describe(sink: &mut Sink) {
            sink.leaf(Leaf::new("name").ty("String").required(true));
        }
    }

    struct Scoped;
    impl Describe for Scoped {
        fn describe(sink: &mut Sink) {
            sink.optional(|sink| {
                sink.nested("inner", Item::describe);
                sink.repeated(
                    Leaf::new("items").ty("Vec<Item>").required(true),
                    Element::Fields(Item::describe),
                );
            });
            sink.reload(terrace_config::schema::Reload::Live, |sink| {
                sink.leaf(Leaf::new("live").ty("u8"));
                sink.reload(terrace_config::schema::Reload::Restart, |sink| {
                    sink.leaf(Leaf::new("restart").ty("u8"));
                });
            });
            sink.leaf(Leaf::new("beside").ty("u8").required(true));
        }
    }

    let schema = Schema::describe::<Scoped>(&Terrace::new("T_").dialect());
    let seen: Vec<_> = schema
        .keys
        .iter()
        .map(|key| (key.path.as_str(), key.required, key.reload))
        .collect();
    assert_eq!(
        seen,
        [
            ("inner.name", false, None),
            ("items", false, None),
            ("live", false, Some(terrace_config::schema::Reload::Live)),
            (
                "restart",
                false,
                Some(terrace_config::schema::Reload::Restart)
            ),
            ("beside", true, None),
        ]
    );
    let items = schema.keys[1].constraint.as_ref().expect("an array");
    assert_eq!(items["items"]["required"], serde_json::json!(["name"]));
}

// ---- a library that depends on terrace-describe alone ----

/// What a library that names only `terrace-describe` publishes.
mod library {
    use std::collections::BTreeMap;

    use terrace_describe::{Describe, Refine, Refinement};

    #[derive(Describe)]
    #[serde(rename_all = "lowercase")]
    pub(crate) enum Level {
        Info,
        Warn,
    }

    #[derive(Describe)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct Document {
        url: String,
    }

    #[derive(Describe)]
    pub(crate) struct Legal {
        /// Every document.
        #[config(element)]
        documents: BTreeMap<String, Document>,
        #[config(values)]
        level: Level,
        #[config(range(min = 1, max = 5))]
        tries: u8,
    }

    pub(crate) struct Rules;

    impl Refine for Rules {
        fn refinements(&self) -> Vec<(String, Refinement)> {
            vec![(
                "documents".to_owned(),
                Refinement::RequiredEntries(["terms".to_owned()].into()),
            )]
        }
    }
}

/// `terrace_config` under another name, for `#[config(crate = "…")]`.
mod facade {
    pub(crate) use terrace_config as renamed;
}

/// An application's own derive nests a library's, and reads everything the library reported.
#[test]
fn a_librarys_description_composes_with_an_applications() {
    #[derive(Describe)]
    #[config(crate = "crate::facade::renamed")]
    struct Host {
        #[config(nested)]
        legal: library::Legal,
    }

    let schema = Schema::describe::<Host>(&Terrace::new("T_").dialect())
        .refine_with("legal", &library::Rules)
        .expect("the library's rules apply");
    let paths: Vec<_> = schema.keys.iter().map(|key| key.path.as_str()).collect();
    assert_eq!(paths, ["legal.documents", "legal.level", "legal.tries"]);

    let documents = schema.keys[0].constraint.as_ref().expect("a map");
    assert_eq!(documents["required"], json!(["terms"]));
    let document = &documents["additionalProperties"];
    assert_eq!(document["required"], json!(["url"]));
    assert_eq!(document["additionalProperties"], json!(false));
    assert_eq!(schema.keys[0].docs, "Every document.");
    assert_eq!(schema.keys[1].values, ["info", "warn"]);
    let tries = schema.keys[2].constraint.as_ref().expect("a number");
    assert_eq!(
        (&tries["minimum"], &tries["maximum"]),
        (&json!(1), &json!(5))
    );
}

/// Unknown variants are refused where they are read, but a struct's new field is read by nobody, so
/// a `terrace-describe` that adds one would compile and drop what it says from every schema.
///
/// When this fails, read the new field in `Collector::field` or `rust_type`, then update the text.
#[test]
fn every_field_a_description_carries_is_one_this_version_reads() {
    use terrace_config::schema::{Bound, Bounds};

    struct Full;
    impl Describe for Full {
        fn describe(sink: &mut Sink) {
            let bounds = Bounds::new().min(Bound::Integer(1)).max(Bound::Integer(2));
            sink.leaf(Leaf::new("n").bounds(bounds));
        }
    }
    assert_eq!(
        format!("{:?}", terrace_describe::Description::of::<Full>()),
        concat!(
            r#"Description { nodes: [Field(Field { name: "n", docs: "", ty: None, values: [], "#,
            "bounds: Some(Bounds { min: Some(Integer(1)), max: Some(Integer(2)), ",
            "min_exclusive: false, max_exclusive: false }), form: None, aliases: [], note: None, ",
            "required: false, secret: false, element: None })] }",
        )
    );
}
