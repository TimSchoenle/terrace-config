# Changelog

## [0.20.4](https://github.com/TimSchoenle/terrace-config/compare/v0.20.3...v0.20.4) (2027-01-02)


### Dependencies

* **deps:** update rust crate figment to 0.11 ([#519](https://github.com/TimSchoenle/terrace-config/issues/519)) ([d7edeae](https://github.com/TimSchoenle/terrace-config/commit/d7edeaeb042f172858c9faa3f841504464df4820))
* **deps:** update rust crate jsonschema to v0.68.0 ([#522](https://github.com/TimSchoenle/terrace-config/issues/522)) ([d58d46e](https://github.com/TimSchoenle/terrace-config/commit/d58d46e4e5a992d112d6b7b04bcf8dc0280e8ae6))
* **deps:** update rust crate tokio to v1.55.1 ([#518](https://github.com/TimSchoenle/terrace-config/issues/518)) ([060f4a9](https://github.com/TimSchoenle/terrace-config/commit/060f4a997284213b759fe2265cc93a63f82d9923))

## [0.20.3](https://github.com/TimSchoenle/terrace-config/compare/v0.20.2...v0.20.3) (2026-12-28)


### Dependencies

* **deps:** update notify to v9 and notify-debouncer-full to 0.8 ([#501](https://github.com/TimSchoenle/terrace-config/issues/501)) ([901e98a](https://github.com/TimSchoenle/terrace-config/commit/901e98a8aca6505c3c84109610adad27b79bf928))
* **deps:** update rust crate jsonschema to v0.67.0 ([#505](https://github.com/TimSchoenle/terrace-config/issues/505)) ([5f86cfd](https://github.com/TimSchoenle/terrace-config/commit/5f86cfdcba749ba5741d223ff69784210d332128))
* **deps:** update rust crate tokio to v1.55.0 ([#506](https://github.com/TimSchoenle/terrace-config/issues/506)) ([4439094](https://github.com/TimSchoenle/terrace-config/commit/4439094691fd169d62452db7c12e37b1bd2519e1))

## [0.20.2](https://github.com/TimSchoenle/terrace-config/compare/v0.20.1...v0.20.2) (2026-12-22)


### Dependencies

* **deps:** update rust crate jsonschema to v0.66.0 ([#483](https://github.com/TimSchoenle/terrace-config/issues/483)) ([e553679](https://github.com/TimSchoenle/terrace-config/commit/e5536790206882920e48870543d5da1923e9ea35))
* **deps:** update rust crate tokio to v1.54.2 ([#480](https://github.com/TimSchoenle/terrace-config/issues/480)) ([065e6fa](https://github.com/TimSchoenle/terrace-config/commit/065e6fa5959e316d267fa7b69f9466a4f78091c1))

## [0.20.1](https://github.com/TimSchoenle/terrace-config/compare/v0.20.0...v0.20.1) (2026-12-13)


### Dependencies

* **deps:** update rust crate jsonschema to v0.64.1 ([#460](https://github.com/TimSchoenle/terrace-config/issues/460)) ([4533d37](https://github.com/TimSchoenle/terrace-config/commit/4533d37446b28991f485d7d348f3ac7617a3802c))
* **deps:** update rust crate jsonschema to v0.65.0 ([#478](https://github.com/TimSchoenle/terrace-config/issues/478)) ([86d4909](https://github.com/TimSchoenle/terrace-config/commit/86d4909e382fbb55db4620352a0276dd493afb41))
* **deps:** update rust crate serde to v1.0.230 ([#475](https://github.com/TimSchoenle/terrace-config/issues/475)) ([ca52f12](https://github.com/TimSchoenle/terrace-config/commit/ca52f1218c9e5e8b5a3ed427f14f9be5223e2533))
* **deps:** update rust crate serde_json to v1.0.157 [security] ([#468](https://github.com/TimSchoenle/terrace-config/issues/468)) ([e2d1498](https://github.com/TimSchoenle/terrace-config/commit/e2d149872553757149478011e38939225166a070))

## [0.20.0](https://github.com/TimSchoenle/terrace-config/compare/v0.19.0...v0.20.0) (2026-12-05)


### ⚠ BREAKING CHANGES

* **schema:** the pinned terrace-describe tag moves to terrace-describe-v1.1.0, so every crate in a build implementing `Describe` has to name that tag.

### Features

* prune unnecessary cargo-deny skip entries automatically ([#451](https://github.com/TimSchoenle/terrace-config/issues/451)) ([4b1a61f](https://github.com/TimSchoenle/terrace-config/commit/4b1a61fee8c294f24d21305bfa43beb7a8077894))
* **schema:** render a library-supplied wire form ([#456](https://github.com/TimSchoenle/terrace-config/issues/456)) ([38726ce](https://github.com/TimSchoenle/terrace-config/commit/38726ce3c0a85733c8485d95c1075d5f5acd156c))


### Dependencies

* **deps:** update rust crate jsonschema to v0.63.2 ([#439](https://github.com/TimSchoenle/terrace-config/issues/439)) ([e29c9b6](https://github.com/TimSchoenle/terrace-config/commit/e29c9b674b83cada6361c245590f7092863dc43b))
* **deps:** update rust crate jsonschema to v0.64.0 ([#454](https://github.com/TimSchoenle/terrace-config/issues/454)) ([1a48333](https://github.com/TimSchoenle/terrace-config/commit/1a48333f938dbaa3ea70c587f2086efc40de6e24))

## [0.19.0](https://github.com/TimSchoenle/terrace-config/compare/v0.18.3...v0.19.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* a library implementing `Describe` for applications on another terrace-config tag depends on `terrace-describe`. `Leaf` and `Bounds` are `#[non_exhaustive]`: a hand-written `Describe` builds them with `Leaf::new(name)` and `Bounds::new()`. The derive rejects structs with `#[serde(from, try_from, transparent)]`, enums with `tag`, `content` or `untagged`, and variants with `untagged`, `with`, `deserialize_with` or `other`. Variant aliases are accepted values, and an `Option` with a custom deserialiser and no default is required. A flattened field counts toward the limit of 32 levels.

### Features

* take the schema interface from terrace-describe ([fdc807e](https://github.com/TimSchoenle/terrace-config/commit/fdc807eae427d6ac078de56abe00af5944fb81fe))


### Dependencies

* **deps:** update rust crate jsonschema to v0.63.1 ([#418](https://github.com/TimSchoenle/terrace-config/issues/418)) ([48aedd6](https://github.com/TimSchoenle/terrace-config/commit/48aedd68ac285c21ad3b4d72f5808941a934a83e))

## [0.18.3](https://github.com/TimSchoenle/terrace-config/compare/v0.18.2...v0.18.3) (2026-11-22)


### Bug Fixes

* **cli:** accept byte-identical duplicate contract referrers ([#404](https://github.com/TimSchoenle/terrace-config/issues/404)) ([0704e96](https://github.com/TimSchoenle/terrace-config/commit/0704e961b0a5d36eccae42ab47d3a00e9147e566))

## [0.18.2](https://github.com/TimSchoenle/terrace-config/compare/v0.18.1...v0.18.2) (2026-11-19)


### Dependencies

* **deps:** update rust crate jsonschema to v0.61.0 ([#386](https://github.com/TimSchoenle/terrace-config/issues/386)) ([004ca38](https://github.com/TimSchoenle/terrace-config/commit/004ca3840c35d2deea366fa08c206fde0d06a92f))
* **deps:** update rust crate jsonschema to v0.61.2 ([#398](https://github.com/TimSchoenle/terrace-config/issues/398)) ([4ced33e](https://github.com/TimSchoenle/terrace-config/commit/4ced33e0f52145f5ac3890f66c521b8c41011e87))
* **deps:** update rust crate saphyr-parser to v0.3.4 ([86cd3f2](https://github.com/TimSchoenle/terrace-config/commit/86cd3f237afd441439bb2c103f56a0080a16c6c9))
* **deps:** update rust crate saphyr-parser to v0.3.4 ([#399](https://github.com/TimSchoenle/terrace-config/issues/399)) ([86cd3f2](https://github.com/TimSchoenle/terrace-config/commit/86cd3f237afd441439bb2c103f56a0080a16c6c9))
* **deps:** update rust to v1.100.0 ([#401](https://github.com/TimSchoenle/terrace-config/issues/401)) ([1ec7207](https://github.com/TimSchoenle/terrace-config/commit/1ec72078f62bbbcf07b3780fe871fb00e2587a5e))

## [0.18.1](https://github.com/TimSchoenle/terrace-config/compare/v0.18.0...v0.18.1) (2026-11-02)


### Bug Fixes

* stop requiring the keys of a section the loader can leave out ([#357](https://github.com/TimSchoenle/terrace-config/issues/357)) ([0aa01d2](https://github.com/TimSchoenle/terrace-config/commit/0aa01d22def33feb578b94987b127dd3ab32e15c))


### Dependencies

* **deps:** update rust crate jsonschema to v0.60.2 ([#354](https://github.com/TimSchoenle/terrace-config/issues/354)) ([c3ed2fa](https://github.com/TimSchoenle/terrace-config/commit/c3ed2fa9f9d85790e58bc1569c19230d7db55eb9))

## [0.18.0](https://github.com/TimSchoenle/terrace-config/compare/v0.17.0...v0.18.0) (2026-10-29)


### Features

* **cli:** add gate 2b, requiredness, and envFrom to the container environment ([01ea010](https://github.com/TimSchoenle/terrace-config/commit/01ea0103f4dc5e506299de6d2fd56f14d4d1ce78))


### Code Refactoring

* **macros:** split the derive crate into modules ([#335](https://github.com/TimSchoenle/terrace-config/issues/335)) ([cfd289a](https://github.com/TimSchoenle/terrace-config/commit/cfd289a4c16608d2e8f05e725344f5091be78bc9))


### Dependencies

* **deps:** update rust crate jsonschema to v0.60.0 ([#327](https://github.com/TimSchoenle/terrace-config/issues/327)) ([d9647a7](https://github.com/TimSchoenle/terrace-config/commit/d9647a7660514cac7d22f3e6d9b3a89c076cee5a))
* **deps:** update rust crate jsonschema to v0.60.1 ([#343](https://github.com/TimSchoenle/terrace-config/issues/343)) ([3a2dc0b](https://github.com/TimSchoenle/terrace-config/commit/3a2dc0b99b72803046b14151192e5c6783eec48d))
* **deps:** update rust crate tokio to v1.54.1 ([#328](https://github.com/TimSchoenle/terrace-config/issues/328)) ([5550295](https://github.com/TimSchoenle/terrace-config/commit/55502953063d239d4e6a0e01cdf3e053ade781b9))

## [0.17.0](https://github.com/TimSchoenle/terrace-config/compare/v0.16.0...v0.17.0) (2026-10-20)


### Features

* phase 5 producers (image verify --image, image attach, Dockerfile --write, Rust and Java build-time generators, Gradle plugin, producer guide) ([#312](https://github.com/TimSchoenle/terrace-config/issues/312)) ([cf45df5](https://github.com/TimSchoenle/terrace-config/commit/cf45df5a1864ed096e62681d2518b8e6d0ddc1a4))


### Dependencies

* **deps:** update rust crate jsonschema to v0.59.0 ([#307](https://github.com/TimSchoenle/terrace-config/issues/307)) ([1521f1e](https://github.com/TimSchoenle/terrace-config/commit/1521f1e708e6d7025bf36783d23c0196003d5549))

## [0.16.0](https://github.com/TimSchoenle/terrace-config/compare/v0.15.2...v0.16.0) (2026-10-20)


### Features

* **cli:** terrace.yaml repository settings; verify every Dockerfile label region; fix Java release paths ([#299](https://github.com/TimSchoenle/terrace-config/issues/299)) ([c54e8c3](https://github.com/TimSchoenle/terrace-config/commit/c54e8c340612e5710c90d1bfb53d4b6296eedf9b))


### Dependencies

* **deps:** update rust crate tokio to v1.53.3 ([#289](https://github.com/TimSchoenle/terrace-config/issues/289)) ([a613e48](https://github.com/TimSchoenle/terrace-config/commit/a613e488e7a06da139e85107d9c9538dc5f4e46b))

## [0.15.2](https://github.com/TimSchoenle/terrace-config/compare/v0.15.1...v0.15.2) (2026-10-16)


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.58.6 ([#254](https://github.com/TimSchoenle/terrace-config/issues/254)) ([9491c68](https://github.com/TimSchoenle/terrace-config/commit/9491c68b882d2841a49952fc4ebdef81aa30367a))


### Dependencies

* **deps:** update rust crate tokio-util to v0.7.20 ([#279](https://github.com/TimSchoenle/terrace-config/issues/279)) ([91ca7b4](https://github.com/TimSchoenle/terrace-config/commit/91ca7b4a23dec0a812d74ec780856775f13fa6ff))

## [0.15.1](https://github.com/TimSchoenle/terrace-config/compare/v0.15.0...v0.15.1) (2026-10-06)


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.58.0 ([#215](https://github.com/TimSchoenle/terrace-config/issues/215)) ([96ef649](https://github.com/TimSchoenle/terrace-config/commit/96ef64945cc57e45604f28c736351b2b956aba38))
* **deps:** update rust crate jsonschema to v0.58.1 ([#219](https://github.com/TimSchoenle/terrace-config/issues/219)) ([f3621ab](https://github.com/TimSchoenle/terrace-config/commit/f3621ab6f3ddf970b8f0e94cef6bd2e5b3a3cc51))
* **deps:** update rust crate jsonschema to v0.58.2 ([#220](https://github.com/TimSchoenle/terrace-config/issues/220)) ([0f16bc3](https://github.com/TimSchoenle/terrace-config/commit/0f16bc3c01434cfe940e3b704c72cc86b0088bac))
* **deps:** update rust crate jsonschema to v0.58.4 ([#240](https://github.com/TimSchoenle/terrace-config/issues/240)) ([3cc6342](https://github.com/TimSchoenle/terrace-config/commit/3cc6342d01d8df7f1e78a99dd0598146fa6c54b1))
* **deps:** update rust crate jsonschema to v0.58.5 ([#242](https://github.com/TimSchoenle/terrace-config/issues/242)) ([f57264c](https://github.com/TimSchoenle/terrace-config/commit/f57264c2fa469c5eae3dced54c8320df538f4fa9))
* **fuzz:** bound the schema oracle's dotted path depth ([#231](https://github.com/TimSchoenle/terrace-config/issues/231)) ([1dd51ec](https://github.com/TimSchoenle/terrace-config/commit/1dd51ec0b75c3eb87a92a4e731df8107835da1fc))
* **lint:** satisfy clippy assert_is_empty from Rust 1.99 ([#230](https://github.com/TimSchoenle/terrace-config/issues/230)) ([7c826b9](https://github.com/TimSchoenle/terrace-config/commit/7c826b98f714896634aa461f80a95f005364af9d))


### Miscellaneous

* **deps:** update actions-rust-lang/setup-rust-toolchain action to v2 ([#125](https://github.com/TimSchoenle/terrace-config/issues/125)) ([1b95c25](https://github.com/TimSchoenle/terrace-config/commit/1b95c250afe7baac16ddaab73d697c68507ea085))
* **deps:** update rust crate tokio to v1.53.2 ([#243](https://github.com/TimSchoenle/terrace-config/issues/243)) ([958a385](https://github.com/TimSchoenle/terrace-config/commit/958a38585ddc80f70fc201c9e2113000498a70c5))

## [0.15.0](https://github.com/TimSchoenle/terrace-config/compare/v0.14.0...v0.15.0) (2026-09-26)


### Features

* **schema:** refine a map's entry names with a portable pattern ([#204](https://github.com/TimSchoenle/terrace-config/issues/204)) ([e8ef79d](https://github.com/TimSchoenle/terrace-config/commit/e8ef79d7d843ac141950be558ed1fec7db07a162))
* **schema:** string patterns, addressable inside a key's element schema ([#206](https://github.com/TimSchoenle/terrace-config/issues/206)) ([75cec22](https://github.com/TimSchoenle/terrace-config/commit/75cec22cf86a7215821a1925e778e153ef2c9ed8))


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.57.0 ([#199](https://github.com/TimSchoenle/terrace-config/issues/199)) ([977a2c2](https://github.com/TimSchoenle/terrace-config/commit/977a2c2ff6de064728f1ec9fa7067cf74e4eaa05))

## [0.14.0](https://github.com/TimSchoenle/terrace-config/compare/v0.13.0...v0.14.0) (2026-09-23)


### Features

* publish and enforce whether a configuration change needs a restart ([#187](https://github.com/TimSchoenle/terrace-config/issues/187)) ([e0fd0de](https://github.com/TimSchoenle/terrace-config/commit/e0fd0de5c4992adecb1162063436b4ca95f7c411))

## [0.13.0](https://github.com/TimSchoenle/terrace-config/compare/v0.12.0...v0.13.0) (2026-09-22)


### Features

* implement experimental java implementation ([#98](https://github.com/TimSchoenle/terrace-config/issues/98)) ([26ffc70](https://github.com/TimSchoenle/terrace-config/commit/26ffc70d67d286964688f03d651fe51977e5df4f))
* **Java:** improve java conformance level ([#164](https://github.com/TimSchoenle/terrace-config/issues/164)) ([dbd94cd](https://github.com/TimSchoenle/terrace-config/commit/dbd94cd07cfd6f5e06f42bcc0d0169e272648996))
* schema refinements — constraints a type cannot state, supplied at schema-build time ([#174](https://github.com/TimSchoenle/terrace-config/issues/174)) ([5812492](https://github.com/TimSchoenle/terrace-config/commit/581249281f8ecb0736827de07d2d5ad192ae6472))


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.56.0 ([#131](https://github.com/TimSchoenle/terrace-config/issues/131)) ([14b5729](https://github.com/TimSchoenle/terrace-config/commit/14b5729ab582f721dae9eab80d3d18fed9ae0484))
* **example:** keep the service contract in step with release bumps ([#179](https://github.com/TimSchoenle/terrace-config/issues/179)) ([b7a87ea](https://github.com/TimSchoenle/terrace-config/commit/b7a87eaf908a0b44bcfac0ff644586454f100482))

## [0.12.0](https://github.com/TimSchoenle/terrace-config/compare/v0.11.0...v0.12.0) (2026-09-10)


### Features

* **cli:** the consumer half — the gates, the markers, the derived documents and the network ([#104](https://github.com/TimSchoenle/terrace-config/issues/104)) ([a6ce4e5](https://github.com/TimSchoenle/terrace-config/commit/a6ce4e5e05d76c5ef190c11b1d45ba5f451e9153))
* one contract toolchain for every implementation ([#96](https://github.com/TimSchoenle/terrace-config/issues/96)) ([59ee6a6](https://github.com/TimSchoenle/terrace-config/commit/59ee6a6c9e49e88bbcc0a37a4d6821652b388bf7))
* **schema:** publish the contract format as a versioned spec ([#94](https://github.com/TimSchoenle/terrace-config/issues/94)) ([d298dd1](https://github.com/TimSchoenle/terrace-config/commit/d298dd1efaa74055ac87f9a5e391b2f0ffdd8723))


### Bug Fixes

* **deps:** update rust crate toml to 0.9 ([#100](https://github.com/TimSchoenle/terrace-config/issues/100)) ([0cf063c](https://github.com/TimSchoenle/terrace-config/commit/0cf063c36897a9f15c7843690f579f06ba0c9224))


### Miscellaneous

* add .gitattributes ([ffcc8ab](https://github.com/TimSchoenle/terrace-config/commit/ffcc8abc7f1b86b6412e0242a0389084a0df7aff))
* **deps:** pin rust crate toml to =0.8.23 ([#99](https://github.com/TimSchoenle/terrace-config/issues/99)) ([2f1049e](https://github.com/TimSchoenle/terrace-config/commit/2f1049ef28a888c8a09712f9765d7450f78261d8))
* **deps:** update taiki-e/install-action action to v2.87.5 ([#93](https://github.com/TimSchoenle/terrace-config/issues/93)) ([893f992](https://github.com/TimSchoenle/terrace-config/commit/893f9923d4fe67886bc01992873a276f9a37cd5f))
* **deps:** update taiki-e/install-action action to v2.87.6 ([#97](https://github.com/TimSchoenle/terrace-config/issues/97)) ([95483eb](https://github.com/TimSchoenle/terrace-config/commit/95483ebbd5261a98ebd55de3f48c46e37ceacd2d))
* **deps:** update taiki-e/install-action action to v2.87.7 ([#102](https://github.com/TimSchoenle/terrace-config/issues/102)) ([a9a28fa](https://github.com/TimSchoenle/terrace-config/commit/a9a28faee4592d15cce1b764718ca1db2af22605))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-auto-approve-renovate.yaml to vworkflows-maintenance-auto-approve-renovate-v1.4.23 ([#86](https://github.com/TimSchoenle/terrace-config/issues/86)) ([4e10f63](https://github.com/TimSchoenle/terrace-config/commit/4e10f632cdee5222c19c1fdf52d352ce2af4c4c9))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-timed-auto-pr-approve.yaml to vworkflows-maintenance-timed-auto-pr-approve-v1.2.35 ([#87](https://github.com/TimSchoenle/terrace-config/issues/87)) ([d15f23e](https://github.com/TimSchoenle/terrace-config/commit/d15f23e8d0eb1ee33905aa90d764f51a0ef0746d))
* **deps:** update timschoenle/actions/actions/common/commit-changes to vactions-common-commit-changes-v1.5.0 ([#90](https://github.com/TimSchoenle/terrace-config/issues/90)) ([2685dec](https://github.com/TimSchoenle/terrace-config/commit/2685dec61c4d85257ca4032428f6f55079217c9e))
* **deps:** update timschoenle/actions/actions/common/commit-changes to vactions-common-commit-changes-v1.5.1 ([#103](https://github.com/TimSchoenle/terrace-config/issues/103)) ([4cb7c00](https://github.com/TimSchoenle/terrace-config/commit/4cb7c00b17b574fa405175a3f002f2f45fa11101))
* **deps:** update timschoenle/actions/actions/common/readme-variables to vactions-common-readme-variables-v1.2.0 ([#91](https://github.com/TimSchoenle/terrace-config/issues/91)) ([1218362](https://github.com/TimSchoenle/terrace-config/commit/1218362a7c016da215ddedc1afe9b9d51b3a6224))
* **deps:** update timschoenle/actions/actions/common/render-template to vactions-common-render-template-v1.2.0 ([#92](https://github.com/TimSchoenle/terrace-config/issues/92)) ([4fea88b](https://github.com/TimSchoenle/terrace-config/commit/4fea88b338e5c16e8b5ef3cc51e02956db6094f8))
* **deps:** update timschoenle/actions/actions/common/render-template to vactions-common-render-template-v1.2.1 ([#106](https://github.com/TimSchoenle/terrace-config/issues/106)) ([260db22](https://github.com/TimSchoenle/terrace-config/commit/260db2240aeef093045c8aeb7a8eae88b90f0923))
* **deps:** update timschoenle/actions/actions/common/render-template-and-commit to vactions-common-render-template-and-commit-v1.1.6 ([#89](https://github.com/TimSchoenle/terrace-config/issues/89)) ([825ae02](https://github.com/TimSchoenle/terrace-config/commit/825ae02734d526cca4b24faa0f37cdc56e760bb7))
* **deps:** update timschoenle/actions/actions/common/render-template-and-commit to vactions-common-render-template-and-commit-v1.1.7 ([#107](https://github.com/TimSchoenle/terrace-config/issues/107)) ([63b2fbc](https://github.com/TimSchoenle/terrace-config/commit/63b2fbc163c065f250df94d53d1ff66afb413fbc))

## [0.11.0](https://github.com/TimSchoenle/terrace-config/compare/v0.10.0...v0.11.0) (2026-09-06)


### Features

* **schema:** publish numeric bounds and closed structs ([#84](https://github.com/TimSchoenle/terrace-config/issues/84)) ([377801a](https://github.com/TimSchoenle/terrace-config/commit/377801a4a1694910580a6181a8c3aaaf55c83d7f))
* **schema:** refuse a named type that describes nothing, and list values a trait cannot reach ([#85](https://github.com/TimSchoenle/terrace-config/issues/85)) ([6e74491](https://github.com/TimSchoenle/terrace-config/commit/6e7449160903a96dab52c261f1582c67daf3b188))


### Miscellaneous

* **deps:** update all non-major action updates ([84c632b](https://github.com/TimSchoenle/terrace-config/commit/84c632b8bd3b0ff836fa6d44f66a28da1221b491))
* **deps:** update all non-major action updates ([#76](https://github.com/TimSchoenle/terrace-config/issues/76)) ([84c632b](https://github.com/TimSchoenle/terrace-config/commit/84c632b8bd3b0ff836fa6d44f66a28da1221b491))
* **deps:** update taiki-e/install-action action to v2.87.2 ([#74](https://github.com/TimSchoenle/terrace-config/issues/74)) ([9096c80](https://github.com/TimSchoenle/terrace-config/commit/9096c800ef3a09a322b819b5e30eff8caa235e54))
* **deps:** update taiki-e/install-action action to v2.87.3 ([#77](https://github.com/TimSchoenle/terrace-config/issues/77)) ([343303a](https://github.com/TimSchoenle/terrace-config/commit/343303ade6dafdd59dfbd253b947d93c2dcc56b4))
* **deps:** update taiki-e/install-action action to v2.87.4 ([#78](https://github.com/TimSchoenle/terrace-config/issues/78)) ([4956b85](https://github.com/TimSchoenle/terrace-config/commit/4956b851caa751587dd20ee459a64ef48f6b4081))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-auto-approve-renovate.yaml to vworkflows-maintenance-auto-approve-renovate-v1.4.22 ([#79](https://github.com/TimSchoenle/terrace-config/issues/79)) ([5876f1a](https://github.com/TimSchoenle/terrace-config/commit/5876f1a3f572e8a39e85b2d681458dfd4fd6df16))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-timed-auto-pr-approve.yaml to vworkflows-maintenance-timed-auto-pr-approve-v1.2.34 ([#80](https://github.com/TimSchoenle/terrace-config/issues/80)) ([38a3cbb](https://github.com/TimSchoenle/terrace-config/commit/38a3cbbbe678b26c2614d82f540c2acba3a31546))
* **deps:** update timschoenle/actions/actions/common/commit-changes to vactions-common-commit-changes-v1.4.1 ([#81](https://github.com/TimSchoenle/terrace-config/issues/81)) ([2d970df](https://github.com/TimSchoenle/terrace-config/commit/2d970df0a29c8d64666030bfddaaa7c14bb82a61))
* **deps:** update timschoenle/actions/actions/common/readme-variables to vactions-common-readme-variables-v1.1.2 ([#82](https://github.com/TimSchoenle/terrace-config/issues/82)) ([f2343c9](https://github.com/TimSchoenle/terrace-config/commit/f2343c914566d6669093d68257d4ecc5aced0f9e))
* **deps:** update timschoenle/actions/actions/common/render-template to vactions-common-render-template-v1.1.3 ([#83](https://github.com/TimSchoenle/terrace-config/issues/83)) ([10a340b](https://github.com/TimSchoenle/terrace-config/commit/10a340b4f9be2e7ae5bb0b4d3f12083c3244782d))

## [0.10.0](https://github.com/TimSchoenle/terrace-config/compare/v0.9.2...v0.10.0) (2026-09-02)


### Features

* add deep type contract support ([#73](https://github.com/TimSchoenle/terrace-config/issues/73)) ([f3d7f52](https://github.com/TimSchoenle/terrace-config/commit/f3d7f52abfbfb6e8c118bded3076ebe0142af81d))


### Miscellaneous

* **deps:** update timschoenle/actions/actions/common/render-template-and-commit to vactions-common-render-template-and-commit-v1.1.5 ([#71](https://github.com/TimSchoenle/terrace-config/issues/71)) ([6407d57](https://github.com/TimSchoenle/terrace-config/commit/6407d578c75eedd1ce89e1dfdc44014eb77e26c8))

## [0.9.2](https://github.com/TimSchoenle/terrace-config/compare/v0.9.1...v0.9.2) (2026-09-01)


### Bug Fixes

* **loader:** withhold the loader's own variables from the environment layer ([#69](https://github.com/TimSchoenle/terrace-config/issues/69)) ([850cb66](https://github.com/TimSchoenle/terrace-config/commit/850cb661543235113d95334b8c395d0ebb5e1430))


### Miscellaneous

* **deps:** update taiki-e/install-action action to v2.86.7 ([#60](https://github.com/TimSchoenle/terrace-config/issues/60)) ([d492ed1](https://github.com/TimSchoenle/terrace-config/commit/d492ed1f01aec03de5ae539d12dea38bb40abca8))
* **deps:** update taiki-e/install-action action to v2.86.8 ([#62](https://github.com/TimSchoenle/terrace-config/issues/62)) ([3611190](https://github.com/TimSchoenle/terrace-config/commit/36111905991e2c80e5fb2abf298b7dc434801dbc))
* **deps:** update taiki-e/install-action action to v2.87.0 ([#67](https://github.com/TimSchoenle/terrace-config/issues/67)) ([2c707f7](https://github.com/TimSchoenle/terrace-config/commit/2c707f7d41ecfaa207bc629d38f50a1d00d69a6a))
* **deps:** update taiki-e/install-action action to v2.87.1 ([#70](https://github.com/TimSchoenle/terrace-config/issues/70)) ([78f25ec](https://github.com/TimSchoenle/terrace-config/commit/78f25ec1e96eac2fed089dd49e3f12ae23246a4f))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-timed-auto-pr-approve.yaml to vworkflows-maintenance-timed-auto-pr-approve-v1.2.33 ([#64](https://github.com/TimSchoenle/terrace-config/issues/64)) ([492f411](https://github.com/TimSchoenle/terrace-config/commit/492f4117fbca843915b6ec5e6b5b08cbcb56288d))
* **deps:** update timschoenle/actions/actions/common/commit-changes to vactions-common-commit-changes-v1.4.0 ([#68](https://github.com/TimSchoenle/terrace-config/issues/68)) ([c7451b4](https://github.com/TimSchoenle/terrace-config/commit/c7451b40ad0e200e5d5cb715c6d43878f697eafb))
* **deps:** update timschoenle/actions/actions/common/readme-variables to vactions-common-readme-variables-v1.1.1 ([#65](https://github.com/TimSchoenle/terrace-config/issues/65)) ([57a97c1](https://github.com/TimSchoenle/terrace-config/commit/57a97c15cc247ec0bbb1715f60fa15bc25b254c5))
* **deps:** update timschoenle/actions/actions/common/render-template to vactions-common-render-template-v1.1.2 ([#66](https://github.com/TimSchoenle/terrace-config/issues/66)) ([87a6c7f](https://github.com/TimSchoenle/terrace-config/commit/87a6c7f484f8d23510eb6dc96f74d7a95c265937))
* **deps:** update timschoenle/actions/actions/common/render-template-and-commit to vactions-common-render-template-and-commit-v1.1.4 ([#63](https://github.com/TimSchoenle/terrace-config/issues/63)) ([3abfe95](https://github.com/TimSchoenle/terrace-config/commit/3abfe950fe97d02206138977406d3db4cc74365e))

## [0.9.1](https://github.com/TimSchoenle/terrace-config/compare/v0.9.0...v0.9.1) (2026-08-26)


### Bug Fixes

* **schema:** print exactly one trailing newline from Cli::main ([#48](https://github.com/TimSchoenle/terrace-config/issues/48)) ([1a87714](https://github.com/TimSchoenle/terrace-config/commit/1a8771465096da1688ea2f93c59afa70e765c8b6))


### Miscellaneous

* **deps:** update taiki-e/install-action action to v2.86.2 ([#50](https://github.com/TimSchoenle/terrace-config/issues/50)) ([4128975](https://github.com/TimSchoenle/terrace-config/commit/41289758bde574b71d16c4d104c26c0fcd93e049))
* **deps:** update taiki-e/install-action action to v2.86.3 ([#53](https://github.com/TimSchoenle/terrace-config/issues/53)) ([0e7f918](https://github.com/TimSchoenle/terrace-config/commit/0e7f9189a0b32992ef7791f9283bf9d1a77f00aa))
* **deps:** update taiki-e/install-action action to v2.86.4 ([#54](https://github.com/TimSchoenle/terrace-config/issues/54)) ([9733a80](https://github.com/TimSchoenle/terrace-config/commit/9733a801e78480a52b57c5f41439967f9eaf226a))
* **deps:** update taiki-e/install-action action to v2.86.5 ([#57](https://github.com/TimSchoenle/terrace-config/issues/57)) ([64be52d](https://github.com/TimSchoenle/terrace-config/commit/64be52dcc551695200300793dd394537fda10c0a))
* **deps:** update taiki-e/install-action action to v2.86.6 ([#59](https://github.com/TimSchoenle/terrace-config/issues/59)) ([0bef463](https://github.com/TimSchoenle/terrace-config/commit/0bef4635dd9d3908bb08ecc40d9af858879395e4))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-auto-approve-renovate.yaml to vworkflows-maintenance-auto-approve-renovate-v1.4.21 ([#51](https://github.com/TimSchoenle/terrace-config/issues/51)) ([4c89386](https://github.com/TimSchoenle/terrace-config/commit/4c89386ffa9f71dbe925ed055545cebed0db8fb9))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-timed-auto-pr-approve.yaml to vworkflows-maintenance-timed-auto-pr-approve-v1.2.32 ([#52](https://github.com/TimSchoenle/terrace-config/issues/52)) ([8d0868a](https://github.com/TimSchoenle/terrace-config/commit/8d0868a91afa479286842f137f2013f87f9885ed))
* **deps:** update timschoenle/actions/actions/common/commit-changes to vactions-common-commit-changes-v1.3.3 ([#58](https://github.com/TimSchoenle/terrace-config/issues/58)) ([8dc824f](https://github.com/TimSchoenle/terrace-config/commit/8dc824f1e5943b19d3a9c7e576ab183dad96ecfd))

## [0.9.0](https://github.com/TimSchoenle/terrace-config/compare/v0.8.0...v0.9.0) (2026-08-19)


### Features

* **schema:** finish the second layer, and the third markdown rendering ([#46](https://github.com/TimSchoenle/terrace-config/issues/46)) ([3cf04fa](https://github.com/TimSchoenle/terrace-config/commit/3cf04fa3a5ed6fc5c9b7621470f151440228278a))

## [0.8.0](https://github.com/TimSchoenle/terrace-config/compare/v0.7.0...v0.8.0) (2026-08-19)


### Features

* **schema:** give the generator the two renderings its consumers still hand-rolled ([#44](https://github.com/TimSchoenle/terrace-config/issues/44)) ([8ba68e5](https://github.com/TimSchoenle/terrace-config/commit/8ba68e58dd9522f3440488352acead22d47cd0bd))

## [0.7.0](https://github.com/TimSchoenle/terrace-config/compare/v0.6.0...v0.7.0) (2026-08-19)


### Features

* **schema:** ship the generator every consumer was writing by hand ([#43](https://github.com/TimSchoenle/terrace-config/issues/43)) ([ca21526](https://github.com/TimSchoenle/terrace-config/commit/ca21526cdcc7b1e0644d18dbc0052e5fa84d2871))


### Miscellaneous

* **deps:** update taiki-e/install-action action to v2.86.1 ([#35](https://github.com/TimSchoenle/terrace-config/issues/35)) ([97ed80a](https://github.com/TimSchoenle/terrace-config/commit/97ed80a47d0ec7dd339db125b6a387f80555cf34))
* **deps:** update timschoenle/actions/actions/common/commit-changes to vactions-common-commit-changes-v1.3.2 ([#37](https://github.com/TimSchoenle/terrace-config/issues/37)) ([bdebfab](https://github.com/TimSchoenle/terrace-config/commit/bdebfab2c28df79c8937716053c8a853f84ecca9))

## [0.6.0](https://github.com/TimSchoenle/terrace-config/compare/v0.5.0...v0.6.0) (2026-08-18)


### Features

* **schema:** publish a config contract with the image ([#31](https://github.com/TimSchoenle/terrace-config/issues/31)) ([3074f1a](https://github.com/TimSchoenle/terrace-config/commit/3074f1aa9edce441d5cf851937afbea250c2f919))


### Miscellaneous

* **deps:** update taiki-e/install-action action to v2.85.14 ([#33](https://github.com/TimSchoenle/terrace-config/issues/33)) ([0070103](https://github.com/TimSchoenle/terrace-config/commit/0070103cd44304093291bce4dfcfb598ca60dac1))
* **deps:** update taiki-e/install-action action to v2.86.0 ([#34](https://github.com/TimSchoenle/terrace-config/issues/34)) ([c43263a](https://github.com/TimSchoenle/terrace-config/commit/c43263ab8d3d8b387f00c609245fd09f5f2d66fd))

## [0.5.0](https://github.com/TimSchoenle/terrace-config/compare/v0.4.0...v0.5.0) (2026-08-18)


### Features

* add example config generator ([#30](https://github.com/TimSchoenle/terrace-config/issues/30)) ([b1056c4](https://github.com/TimSchoenle/terrace-config/commit/b1056c457e96f7c7611ef54c2ccfc05b8d90eff8))
* **explain:** report which layer supplied each key ([#28](https://github.com/TimSchoenle/terrace-config/issues/28)) ([690056f](https://github.com/TimSchoenle/terrace-config/commit/690056f8c07d7556f207ffd877373099c805f361))
* **testing:** add a test harness for consuming projects ([#29](https://github.com/TimSchoenle/terrace-config/issues/29)) ([4643e38](https://github.com/TimSchoenle/terrace-config/commit/4643e385a38609529050157fc8eafd7d31ec92bd))


### Miscellaneous

* **deps:** update step-security/harden-runner action to v2.21.0 ([#26](https://github.com/TimSchoenle/terrace-config/issues/26)) ([379a84f](https://github.com/TimSchoenle/terrace-config/commit/379a84f8df318f584735865a49ac4380bfb37dce))

## [0.4.0](https://github.com/TimSchoenle/terrace-config/compare/v0.3.0...v0.4.0) (2026-08-18)


### Features

* **schema:** render the Markdown tables for reading ([#24](https://github.com/TimSchoenle/terrace-config/issues/24)) ([cb9e15e](https://github.com/TimSchoenle/terrace-config/commit/cb9e15ecf709a70918dcbecf7448fc6a44bd6231))

## [0.3.0](https://github.com/TimSchoenle/terrace-config/compare/v0.2.0...v0.3.0) (2026-08-17)


### Features

* add schema crate to automate config automation ([#23](https://github.com/TimSchoenle/terrace-config/issues/23)) ([e8bda9f](https://github.com/TimSchoenle/terrace-config/commit/e8bda9f8d62eebf833cf71f7cf87b5cb6051713c))


### Miscellaneous

* **deps:** update taiki-e/install-action action to v2.85.10 ([#12](https://github.com/TimSchoenle/terrace-config/issues/12)) ([df82fb9](https://github.com/TimSchoenle/terrace-config/commit/df82fb9ca21ee9122b3888d85bb8d6fc6e387bb7))
* **deps:** update taiki-e/install-action action to v2.85.11 ([#15](https://github.com/TimSchoenle/terrace-config/issues/15)) ([61d89e5](https://github.com/TimSchoenle/terrace-config/commit/61d89e54b0b5564298dc466a59f72e70653072b4))
* **deps:** update taiki-e/install-action action to v2.85.12 ([#21](https://github.com/TimSchoenle/terrace-config/issues/21)) ([71b049c](https://github.com/TimSchoenle/terrace-config/commit/71b049cb49e7ca914cba59c09070f24143cbb394))
* **deps:** update taiki-e/install-action action to v2.85.13 ([#22](https://github.com/TimSchoenle/terrace-config/issues/22)) ([d2029b0](https://github.com/TimSchoenle/terrace-config/commit/d2029b014b21874b27d03737646614705fa011f5))
* **deps:** update taiki-e/install-action action to v2.85.9 ([#10](https://github.com/TimSchoenle/terrace-config/issues/10)) ([62c0755](https://github.com/TimSchoenle/terrace-config/commit/62c07553267a72453abab36b67dffc5f37040d0b))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-auto-approve-renovate.yaml to vworkflows-maintenance-auto-approve-renovate-v1.4.19 ([#13](https://github.com/TimSchoenle/terrace-config/issues/13)) ([7afd126](https://github.com/TimSchoenle/terrace-config/commit/7afd126ff4eb4ff7de00f2549d15f70085baa75a))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-auto-approve-renovate.yaml to vworkflows-maintenance-auto-approve-renovate-v1.4.20 ([#19](https://github.com/TimSchoenle/terrace-config/issues/19)) ([c14f9bb](https://github.com/TimSchoenle/terrace-config/commit/c14f9bb35ec18b19fb6a761c5132bcd521f6a247))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-timed-auto-pr-approve.yaml to vworkflows-maintenance-timed-auto-pr-approve-v1.2.30 ([#14](https://github.com/TimSchoenle/terrace-config/issues/14)) ([b900d1a](https://github.com/TimSchoenle/terrace-config/commit/b900d1a81180672abf2d84f7ee38a0eb4538e9a0))
* **deps:** update timschoenle/actions/.github/workflows/maintenance-timed-auto-pr-approve.yaml to vworkflows-maintenance-timed-auto-pr-approve-v1.2.31 ([#20](https://github.com/TimSchoenle/terrace-config/issues/20)) ([d87dcb2](https://github.com/TimSchoenle/terrace-config/commit/d87dcb243ddab7d71662f41a6355cd1c46deda99))
* **deps:** update timschoenle/actions/actions/common/commit-changes to vactions-common-commit-changes-v1.3.1 ([#16](https://github.com/TimSchoenle/terrace-config/issues/16)) ([4fb329e](https://github.com/TimSchoenle/terrace-config/commit/4fb329efd1adbb5e11c804207b9e0a2a870d33d5))
* **deps:** update timschoenle/actions/actions/common/render-template to vactions-common-render-template-v1.1.1 ([#17](https://github.com/TimSchoenle/terrace-config/issues/17)) ([96902b4](https://github.com/TimSchoenle/terrace-config/commit/96902b4552690c6342ecf60c2f808e7605bded14))
* **deps:** update timschoenle/actions/actions/common/render-template-and-commit to vactions-common-render-template-and-commit-v1.1.3 ([#18](https://github.com/TimSchoenle/terrace-config/issues/18)) ([b7ffa03](https://github.com/TimSchoenle/terrace-config/commit/b7ffa0322675b080da4aa46723ff73f3f4de97bd))

## [0.2.0](https://github.com/TimSchoenle/terrace-config/compare/v0.1.0...v0.2.0) (2026-08-08)


### Features

* add config prototype ([#2](https://github.com/TimSchoenle/terrace-config/issues/2)) ([fd72402](https://github.com/TimSchoenle/terrace-config/commit/fd724026c6a75d05669eaacd6a9a412f9713b9db))


### Bug Fixes

* release please failing to create release ([b6b673e](https://github.com/TimSchoenle/terrace-config/commit/b6b673e1dcc71a88fe63fa97f0e4d07fd070c3fd))


### Miscellaneous

* **deps:** pin dependencies ([#3](https://github.com/TimSchoenle/terrace-config/issues/3)) ([58c5afa](https://github.com/TimSchoenle/terrace-config/commit/58c5afa980d0be618625abcee93e545ac1f1cdc4))
* **deps:** update taiki-e/install-action action to v2.85.8 ([#6](https://github.com/TimSchoenle/terrace-config/issues/6)) ([5bf854b](https://github.com/TimSchoenle/terrace-config/commit/5bf854bee3ee6a92d78425025b1fe6b43f3a1d5a))
* release main ([#8](https://github.com/TimSchoenle/terrace-config/issues/8)) ([c2d510a](https://github.com/TimSchoenle/terrace-config/commit/c2d510ad061431c8964cf32d3f280003a91bd29c))

## 0.1.0 (2026-08-08)


### Features

* add config prototype ([#2](https://github.com/TimSchoenle/terrace-config/issues/2)) ([fd72402](https://github.com/TimSchoenle/terrace-config/commit/fd724026c6a75d05669eaacd6a9a412f9713b9db))


### Miscellaneous

* **deps:** pin dependencies ([#3](https://github.com/TimSchoenle/terrace-config/issues/3)) ([58c5afa](https://github.com/TimSchoenle/terrace-config/commit/58c5afa980d0be618625abcee93e545ac1f1cdc4))
* **deps:** update taiki-e/install-action action to v2.85.8 ([#6](https://github.com/TimSchoenle/terrace-config/issues/6)) ([5bf854b](https://github.com/TimSchoenle/terrace-config/commit/5bf854bee3ee6a92d78425025b1fe6b43f3a1d5a))
