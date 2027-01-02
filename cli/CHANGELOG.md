# Changelog

## [0.15.3](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.15.2...terrace-contract-v0.15.3) (2027-01-02)


### Dependencies

* **deps:** lock file maintenance ([#514](https://github.com/TimSchoenle/terrace-config/issues/514)) ([be61cc1](https://github.com/TimSchoenle/terrace-config/commit/be61cc1d841bdef238a065990eea6a29f3e67a2d))
* **deps:** lock file maintenance ([#515](https://github.com/TimSchoenle/terrace-config/issues/515)) ([b5fd83b](https://github.com/TimSchoenle/terrace-config/commit/b5fd83b190e85ac5cc0c10b6f5dc2e35db8a5e11))
* **deps:** update rust crate jsonschema to v0.68.0 ([#522](https://github.com/TimSchoenle/terrace-config/issues/522)) ([d58d46e](https://github.com/TimSchoenle/terrace-config/commit/d58d46e4e5a992d112d6b7b04bcf8dc0280e8ae6))
* **deps:** update rust crate saphyr-parser to 0.5.0 ([#516](https://github.com/TimSchoenle/terrace-config/issues/516)) ([b0e3827](https://github.com/TimSchoenle/terrace-config/commit/b0e38279a0e2fba1f4c52da28a6d365e7f3ad3fe))
* **deps:** update rust crate thiserror to v2.0.24 ([#511](https://github.com/TimSchoenle/terrace-config/issues/511)) ([3b63198](https://github.com/TimSchoenle/terrace-config/commit/3b63198aefdc2fcb1f719b0f023154f0bfd7ca53))
* **deps:** update rust crate thiserror to v2.0.27 ([#524](https://github.com/TimSchoenle/terrace-config/issues/524)) ([e63f0b7](https://github.com/TimSchoenle/terrace-config/commit/e63f0b7227d337d094f00fcaca63b0f374876f21))

## [0.15.2](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.15.1...terrace-contract-v0.15.2) (2026-12-24)


### Dependencies

* **deps:** lock file maintenance ([#465](https://github.com/TimSchoenle/terrace-config/issues/465)) ([5761a71](https://github.com/TimSchoenle/terrace-config/commit/5761a71f16f29c6770b74d39f667392d3b138c62))
* **deps:** update rust crate jsonschema to v0.66.0 ([#483](https://github.com/TimSchoenle/terrace-config/issues/483)) ([e553679](https://github.com/TimSchoenle/terrace-config/commit/e5536790206882920e48870543d5da1923e9ea35))
* **deps:** update rust crate jsonschema to v0.67.0 ([#505](https://github.com/TimSchoenle/terrace-config/issues/505)) ([5f86cfd](https://github.com/TimSchoenle/terrace-config/commit/5f86cfdcba749ba5741d223ff69784210d332128))
* **deps:** update rust crate tar to v0.4.47 ([#491](https://github.com/TimSchoenle/terrace-config/issues/491)) ([ab3f15b](https://github.com/TimSchoenle/terrace-config/commit/ab3f15bfb96b61e3ebb2b92c43afd3b893c07bdc))

## [0.15.1](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.15.0...terrace-contract-v0.15.1) (2026-12-10)


### Dependencies

* **deps:** update rust crate jsonschema to v0.64.1 ([#460](https://github.com/TimSchoenle/terrace-config/issues/460)) ([4533d37](https://github.com/TimSchoenle/terrace-config/commit/4533d37446b28991f485d7d348f3ac7617a3802c))
* **deps:** update rust crate jsonschema to v0.65.0 ([#478](https://github.com/TimSchoenle/terrace-config/issues/478)) ([86d4909](https://github.com/TimSchoenle/terrace-config/commit/86d4909e382fbb55db4620352a0276dd493afb41))
* **deps:** update rust crate serde to v1.0.230 ([#475](https://github.com/TimSchoenle/terrace-config/issues/475)) ([ca52f12](https://github.com/TimSchoenle/terrace-config/commit/ca52f1218c9e5e8b5a3ed427f14f9be5223e2533))
* **deps:** update rust crate serde_json to v1.0.157 [security] ([#468](https://github.com/TimSchoenle/terrace-config/issues/468)) ([e2d1498](https://github.com/TimSchoenle/terrace-config/commit/e2d149872553757149478011e38939225166a070))

## [0.15.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.14.3...terrace-contract-v0.15.0) (2026-12-05)


### ⚠ BREAKING CHANGES

* **schema:** the pinned terrace-describe tag moves to terrace-describe-v1.1.0, so every crate in a build implementing `Describe` has to name that tag.

### Features

* prune unnecessary cargo-deny skip entries automatically ([#451](https://github.com/TimSchoenle/terrace-config/issues/451)) ([4b1a61f](https://github.com/TimSchoenle/terrace-config/commit/4b1a61fee8c294f24d21305bfa43beb7a8077894))
* **schema:** render a library-supplied wire form ([#456](https://github.com/TimSchoenle/terrace-config/issues/456)) ([38726ce](https://github.com/TimSchoenle/terrace-config/commit/38726ce3c0a85733c8485d95c1075d5f5acd156c))


### Dependencies

* **deps:** lock file maintenance ([#440](https://github.com/TimSchoenle/terrace-config/issues/440)) ([4d40d84](https://github.com/TimSchoenle/terrace-config/commit/4d40d84d201febaf6ef6e0beb0fc2e02d21a0b87))
* **deps:** update rust crate jsonschema to v0.63.2 ([#439](https://github.com/TimSchoenle/terrace-config/issues/439)) ([e29c9b6](https://github.com/TimSchoenle/terrace-config/commit/e29c9b674b83cada6361c245590f7092863dc43b))
* **deps:** update rust crate jsonschema to v0.64.0 ([#454](https://github.com/TimSchoenle/terrace-config/issues/454)) ([1a48333](https://github.com/TimSchoenle/terrace-config/commit/1a48333f938dbaa3ea70c587f2086efc40de6e24))
* **deps:** update rust crate sha2 to v0.11.2 ([#430](https://github.com/TimSchoenle/terrace-config/issues/430)) ([f7075da](https://github.com/TimSchoenle/terrace-config/commit/f7075da6e0bd98293b6eec837120b4dc816433ea))
* **deps:** update rust crate sha2 to v0.11.3 ([#450](https://github.com/TimSchoenle/terrace-config/issues/450)) ([f97d5bd](https://github.com/TimSchoenle/terrace-config/commit/f97d5bd41c6510b7d5a02900ac7eea05b100f039))

## [0.14.3](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.14.2...terrace-contract-v0.14.3) (2026-11-28)


### Dependencies

* **deps:** update rust crate clap to v4.6.10 ([#425](https://github.com/TimSchoenle/terrace-config/issues/425)) ([2c1bb6c](https://github.com/TimSchoenle/terrace-config/commit/2c1bb6c4b4e0e07a4f447b997821bc3c8e03c870))
* **deps:** update rust crate clap to v4.6.9 ([#412](https://github.com/TimSchoenle/terrace-config/issues/412)) ([63e85f1](https://github.com/TimSchoenle/terrace-config/commit/63e85f1d15b4a88ccea7833579a581bedc9024ed))
* **deps:** update rust crate jsonschema to v0.63.1 ([#418](https://github.com/TimSchoenle/terrace-config/issues/418)) ([48aedd6](https://github.com/TimSchoenle/terrace-config/commit/48aedd68ac285c21ad3b4d72f5808941a934a83e))
* **deps:** update rust crate saphyr-parser to 0.4.0 ([#420](https://github.com/TimSchoenle/terrace-config/issues/420)) ([ec439c1](https://github.com/TimSchoenle/terrace-config/commit/ec439c1b013a1eba356e54d210ba923b0905a679))
* **deps:** update rust crate toml to v1.2.2 ([#413](https://github.com/TimSchoenle/terrace-config/issues/413)) ([f25c08a](https://github.com/TimSchoenle/terrace-config/commit/f25c08a6a50da6fe63829529fd4f0cfc44477637))
* **deps:** update rust crate toml to v1.2.2 ([#415](https://github.com/TimSchoenle/terrace-config/issues/415)) ([58896c0](https://github.com/TimSchoenle/terrace-config/commit/58896c0b30c9e11183a0f936a05cac8cc6ce09d4))
* **deps:** update rust crate toml to v1.2.3 ([#426](https://github.com/TimSchoenle/terrace-config/issues/426)) ([b5a631a](https://github.com/TimSchoenle/terrace-config/commit/b5a631a381f626cffa56d383422b9efa67b61fc0))
* **deps:** update rust crate toml to v1.2.3 ([#428](https://github.com/TimSchoenle/terrace-config/issues/428)) ([834ad81](https://github.com/TimSchoenle/terrace-config/commit/834ad8100106ca943b502e4e8c921786aaf3dd3e))

## [0.14.2](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.14.1...terrace-contract-v0.14.2) (2026-11-22)


### Bug Fixes

* **cli:** accept byte-identical duplicate contract referrers ([#404](https://github.com/TimSchoenle/terrace-config/issues/404)) ([0704e96](https://github.com/TimSchoenle/terrace-config/commit/0704e961b0a5d36eccae42ab47d3a00e9147e566))

## [0.14.1](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.14.0...terrace-contract-v0.14.1) (2026-11-19)


### Dependencies

* **deps:** lock file maintenance ([#402](https://github.com/TimSchoenle/terrace-config/issues/402)) ([497063e](https://github.com/TimSchoenle/terrace-config/commit/497063e20b27b62d4fb37267afcd732688d50add))
* **deps:** update rust crate jsonschema to v0.61.0 ([#386](https://github.com/TimSchoenle/terrace-config/issues/386)) ([004ca38](https://github.com/TimSchoenle/terrace-config/commit/004ca3840c35d2deea366fa08c206fde0d06a92f))
* **deps:** update rust crate jsonschema to v0.61.2 ([#398](https://github.com/TimSchoenle/terrace-config/issues/398)) ([4ced33e](https://github.com/TimSchoenle/terrace-config/commit/4ced33e0f52145f5ac3890f66c521b8c41011e87))
* **deps:** update rust crate saphyr-parser to v0.3.4 ([86cd3f2](https://github.com/TimSchoenle/terrace-config/commit/86cd3f237afd441439bb2c103f56a0080a16c6c9))
* **deps:** update rust crate saphyr-parser to v0.3.4 ([#399](https://github.com/TimSchoenle/terrace-config/issues/399)) ([86cd3f2](https://github.com/TimSchoenle/terrace-config/commit/86cd3f237afd441439bb2c103f56a0080a16c6c9))

## [0.14.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.13.1...terrace-contract-v0.14.0) (2026-11-10)


### Features

* say what a chart value left at null leaves in effect ([#381](https://github.com/TimSchoenle/terrace-config/issues/381)) ([dffc119](https://github.com/TimSchoenle/terrace-config/commit/dffc1194aeeb5d4bdcf74bb4c66d85bea2054642))


### Bug Fixes

* generate schemas helm-schema 0.18.1 keeps and projections that never null a table ([#382](https://github.com/TimSchoenle/terrace-config/issues/382)) ([a216b96](https://github.com/TimSchoenle/terrace-config/commit/a216b96e3dccde3f0746a95be74fe47e66993209))


### Dependencies

* **deps:** lock file maintenance ([#370](https://github.com/TimSchoenle/terrace-config/issues/370)) ([d6131a0](https://github.com/TimSchoenle/terrace-config/commit/d6131a051a312b7fe5a4ef98f3a6407c4483118a))
* **deps:** lock file maintenance ([#380](https://github.com/TimSchoenle/terrace-config/issues/380)) ([562caa6](https://github.com/TimSchoenle/terrace-config/commit/562caa6c0589bd0d1f418145343abd4cb8877a37))
* **deps:** update rust crate toml to v1.2.0 ([#369](https://github.com/TimSchoenle/terrace-config/issues/369)) ([83e81ac](https://github.com/TimSchoenle/terrace-config/commit/83e81ac3f9a9fae8198a2494801b875075c4496b))
* **deps:** update rust crate toml to v1.2.1 ([#377](https://github.com/TimSchoenle/terrace-config/issues/377)) ([86ed2f7](https://github.com/TimSchoenle/terrace-config/commit/86ed2f75942a8953bfb703c5d5d157829661a528))

## [0.13.1](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.13.0...terrace-contract-v0.13.1) (2026-11-02)


### Bug Fixes

* stop requiring the keys of a section the loader can leave out ([#357](https://github.com/TimSchoenle/terrace-config/issues/357)) ([0aa01d2](https://github.com/TimSchoenle/terrace-config/commit/0aa01d22def33feb578b94987b127dd3ab32e15c))


### Dependencies

* **deps:** update rust crate jsonschema to v0.60.2 ([#354](https://github.com/TimSchoenle/terrace-config/issues/354)) ([c3ed2fa](https://github.com/TimSchoenle/terrace-config/commit/c3ed2fa9f9d85790e58bc1569c19230d7db55eb9))

## [0.13.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.12.0...terrace-contract-v0.13.0) (2026-10-29)


### Features

* **cli:** add gate 2b, requiredness, and envFrom to the container environment ([01ea010](https://github.com/TimSchoenle/terrace-config/commit/01ea0103f4dc5e506299de6d2fd56f14d4d1ce78))


### Code Refactoring

* **cli:** move inline tests out and split the five largest modules ([#336](https://github.com/TimSchoenle/terrace-config/issues/336)) ([0bf13a5](https://github.com/TimSchoenle/terrace-config/commit/0bf13a5642643445d1209ca2acc543198bab49ca))
* **cli:** split the binary into a module tree ([#334](https://github.com/TimSchoenle/terrace-config/issues/334)) ([6484c7c](https://github.com/TimSchoenle/terrace-config/commit/6484c7caddddaa60754dc080881445a32c4b67e1))


### Dependencies

* **deps:** update rust crate jsonschema to v0.60.0 ([#327](https://github.com/TimSchoenle/terrace-config/issues/327)) ([d9647a7](https://github.com/TimSchoenle/terrace-config/commit/d9647a7660514cac7d22f3e6d9b3a89c076cee5a))
* **deps:** update rust crate jsonschema to v0.60.1 ([#343](https://github.com/TimSchoenle/terrace-config/issues/343)) ([3a2dc0b](https://github.com/TimSchoenle/terrace-config/commit/3a2dc0b99b72803046b14151192e5c6783eec48d))
* **deps:** update rust crate saphyr-parser to 0.3.0 ([#347](https://github.com/TimSchoenle/terrace-config/issues/347)) ([1e821b5](https://github.com/TimSchoenle/terrace-config/commit/1e821b5ea550d51b4d7d5fe88c9e6a0dbf145470))

## [0.12.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.11.1...terrace-contract-v0.12.0) (2026-10-20)


### Features

* phase 5 producers (image verify --image, image attach, Dockerfile --write, Rust and Java build-time generators, Gradle plugin, producer guide) ([#312](https://github.com/TimSchoenle/terrace-config/issues/312)) ([cf45df5](https://github.com/TimSchoenle/terrace-config/commit/cf45df5a1864ed096e62681d2518b8e6d0ddc1a4))

## [0.11.1](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.11.0...terrace-contract-v0.11.1) (2026-10-20)


### Bug Fixes

* **cli:** pull the contracts a declaration leaves to its defaults ([#311](https://github.com/TimSchoenle/terrace-config/issues/311)) ([63ba480](https://github.com/TimSchoenle/terrace-config/commit/63ba480483a88eb6c82543b84ee9cba3d11713e6))

## [0.11.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.10.0...terrace-contract-v0.11.0) (2026-10-20)


### Features

* **cli:** declaration defaults, inferred consumers and enrolment in config-contract.yaml ([#310](https://github.com/TimSchoenle/terrace-config/issues/310)) ([e1e9ca4](https://github.com/TimSchoenle/terrace-config/commit/e1e9ca4557b859e1df38b4adc53b72cdce4ac826))


### Dependencies

* **deps:** update rust crate jsonschema to v0.59.0 ([#307](https://github.com/TimSchoenle/terrace-config/issues/307)) ([1521f1e](https://github.com/TimSchoenle/terrace-config/commit/1521f1e708e6d7025bf36783d23c0196003d5549))

## [0.10.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.9.0...terrace-contract-v0.10.0) (2026-10-20)


### Features

* **cli:** port the chart writers into terrace-contract (migrate, adopt, helm init) ([#304](https://github.com/TimSchoenle/terrace-config/issues/304)) ([015c2c6](https://github.com/TimSchoenle/terrace-config/commit/015c2c6180fdda90c19eb1da75f288d553573965))

## [0.9.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.8.0...terrace-contract-v0.9.0) (2026-10-19)


### Features

* **cli:** add scope and sync, one entry point for chart repository CI ([#300](https://github.com/TimSchoenle/terrace-config/issues/300)) ([7cf7ba4](https://github.com/TimSchoenle/terrace-config/commit/7cf7ba440ecb7894dcaa9b6748e1a8c6e1168081))

## [0.8.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.7.3...terrace-contract-v0.8.0) (2026-10-19)


### Features

* **cli:** terrace.yaml repository settings; verify every Dockerfile label region; fix Java release paths ([#299](https://github.com/TimSchoenle/terrace-config/issues/299)) ([c54e8c3](https://github.com/TimSchoenle/terrace-config/commit/c54e8c340612e5710c90d1bfb53d4b6296eedf9b))


### Dependencies

* **deps:** lock file maintenance ([#296](https://github.com/TimSchoenle/terrace-config/issues/296)) ([7138d26](https://github.com/TimSchoenle/terrace-config/commit/7138d2655f75203591e519bc3eca6a6fefd4343b))

## [0.7.3](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.7.2...terrace-contract-v0.7.3) (2026-10-16)


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.58.6 ([#254](https://github.com/TimSchoenle/terrace-config/issues/254)) ([9491c68](https://github.com/TimSchoenle/terrace-config/commit/9491c68b882d2841a49952fc4ebdef81aa30367a))
* **deps:** update rust crate toml to v1.1.7 ([#271](https://github.com/TimSchoenle/terrace-config/issues/271)) ([b8165ba](https://github.com/TimSchoenle/terrace-config/commit/b8165ba559e56c04ce7d4aec8f27768af0aaac7e))
* **deps:** update rust crate toml to v1.1.8 ([#275](https://github.com/TimSchoenle/terrace-config/issues/275)) ([8785d7a](https://github.com/TimSchoenle/terrace-config/commit/8785d7a8c30ff0dc098030f1ca6ba77a000d9f98))


### Dependencies

* **deps:** lock file maintenance ([#274](https://github.com/TimSchoenle/terrace-config/issues/274)) ([ffa5ad9](https://github.com/TimSchoenle/terrace-config/commit/ffa5ad9f8cefaebcdd6cb795149d33364612734b))
* **deps:** update rust crate saphyr-parser to v0.1.2 ([#284](https://github.com/TimSchoenle/terrace-config/issues/284)) ([2df814c](https://github.com/TimSchoenle/terrace-config/commit/2df814c1482b6664f426068949963d619823cb7f))
* **deps:** update rust crate saphyr-parser to v0.2.1 ([#285](https://github.com/TimSchoenle/terrace-config/issues/285)) ([c98cdbb](https://github.com/TimSchoenle/terrace-config/commit/c98cdbba8c28bc2e7c357e72895d769698dce831))
* **deps:** update rust crate sha2 to v0.11.1 ([#287](https://github.com/TimSchoenle/terrace-config/issues/287)) ([ad86424](https://github.com/TimSchoenle/terrace-config/commit/ad864249b5f88b6db3af533f853feff2a9bda361))

## [0.7.2](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.7.1...terrace-contract-v0.7.2) (2026-10-07)


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.58.2 ([#220](https://github.com/TimSchoenle/terrace-config/issues/220)) ([0f16bc3](https://github.com/TimSchoenle/terrace-config/commit/0f16bc3c01434cfe940e3b704c72cc86b0088bac))
* **deps:** update rust crate jsonschema to v0.58.4 ([#240](https://github.com/TimSchoenle/terrace-config/issues/240)) ([3cc6342](https://github.com/TimSchoenle/terrace-config/commit/3cc6342d01d8df7f1e78a99dd0598146fa6c54b1))
* **deps:** update rust crate jsonschema to v0.58.5 ([#242](https://github.com/TimSchoenle/terrace-config/issues/242)) ([f57264c](https://github.com/TimSchoenle/terrace-config/commit/f57264c2fa469c5eae3dced54c8320df538f4fa9))


### Dependencies

* **deps:** lock file maintenance ([#241](https://github.com/TimSchoenle/terrace-config/issues/241)) ([17b81ee](https://github.com/TimSchoenle/terrace-config/commit/17b81eeca081674a43ef33ccd8d8462614564f38))

## [0.7.1](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.7.0...terrace-contract-v0.7.1) (2026-10-04)


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.58.0 ([#215](https://github.com/TimSchoenle/terrace-config/issues/215)) ([96ef649](https://github.com/TimSchoenle/terrace-config/commit/96ef64945cc57e45604f28c736351b2b956aba38))
* **deps:** update rust crate jsonschema to v0.58.1 ([#219](https://github.com/TimSchoenle/terrace-config/issues/219)) ([f3621ab](https://github.com/TimSchoenle/terrace-config/commit/f3621ab6f3ddf970b8f0e94cef6bd2e5b3a3cc51))
* **lint:** satisfy clippy assert_is_empty from Rust 1.99 ([#230](https://github.com/TimSchoenle/terrace-config/issues/230)) ([7c826b9](https://github.com/TimSchoenle/terrace-config/commit/7c826b98f714896634aa461f80a95f005364af9d))


### Miscellaneous

* **deps:** update actions-rust-lang/setup-rust-toolchain action to v2 ([#125](https://github.com/TimSchoenle/terrace-config/issues/125)) ([1b95c25](https://github.com/TimSchoenle/terrace-config/commit/1b95c250afe7baac16ddaab73d697c68507ea085))
* **deps:** update rust crate thiserror to v2.0.21 ([#209](https://github.com/TimSchoenle/terrace-config/issues/209)) ([1990db7](https://github.com/TimSchoenle/terrace-config/commit/1990db73193be39a441a9c96050ab9304a34da29))


### Dependencies

* **deps:** lock file maintenance ([#213](https://github.com/TimSchoenle/terrace-config/issues/213)) ([656e4ed](https://github.com/TimSchoenle/terrace-config/commit/656e4ed88d933a8c02ce69088057d424145fa77c))

## [0.7.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.6.0...terrace-contract-v0.7.0) (2026-09-26)


### Features

* **schema:** refine a map's entry names with a portable pattern ([#204](https://github.com/TimSchoenle/terrace-config/issues/204)) ([e8ef79d](https://github.com/TimSchoenle/terrace-config/commit/e8ef79d7d843ac141950be558ed1fec7db07a162))
* **schema:** string patterns, addressable inside a key's element schema ([#206](https://github.com/TimSchoenle/terrace-config/issues/206)) ([75cec22](https://github.com/TimSchoenle/terrace-config/commit/75cec22cf86a7215821a1925e778e153ef2c9ed8))


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.57.0 ([#199](https://github.com/TimSchoenle/terrace-config/issues/199)) ([977a2c2](https://github.com/TimSchoenle/terrace-config/commit/977a2c2ff6de064728f1ec9fa7067cf74e4eaa05))

## [0.6.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.5.0...terrace-contract-v0.6.0) (2026-09-23)


### Features

* **cli:** narrow the chart gates to named charts ([#192](https://github.com/TimSchoenle/terrace-config/issues/192)) ([97772da](https://github.com/TimSchoenle/terrace-config/commit/97772daee08af7b4575fa879017883f47ab6836a))


### Bug Fixes

* **cli:** count render prerequisites a chart value carries into a required map ([#191](https://github.com/TimSchoenle/terrace-config/issues/191)) ([a86180d](https://github.com/TimSchoenle/terrace-config/commit/a86180dc353a2c5079502383956651cde052befc))

## [0.5.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.4.1...terrace-contract-v0.5.0) (2026-09-23)


### Features

* publish and enforce whether a configuration change needs a restart ([#187](https://github.com/TimSchoenle/terrace-config/issues/187)) ([e0fd0de](https://github.com/TimSchoenle/terrace-config/commit/e0fd0de5c4992adecb1162063436b4ca95f7c411))

## [0.4.1](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.4.0...terrace-contract-v0.4.1) (2026-09-22)


### Bug Fixes

* **cli:** pin the container image by a tag that exists ([#185](https://github.com/TimSchoenle/terrace-config/issues/185)) ([f1825bd](https://github.com/TimSchoenle/terrace-config/commit/f1825bd83f0730b4a46ea5c386608f45fb0c82c6))

## [0.4.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.3.0...terrace-contract-v0.4.0) (2026-09-22)


### Features

* schema refinements — constraints a type cannot state, supplied at schema-build time ([#174](https://github.com/TimSchoenle/terrace-config/issues/174)) ([5812492](https://github.com/TimSchoenle/terrace-config/commit/581249281f8ecb0736827de07d2d5ad192ae6472))


### Bug Fixes

* **deps:** update rust crate saphyr-parser to 0.1.0 ([#177](https://github.com/TimSchoenle/terrace-config/issues/177)) ([b4bf142](https://github.com/TimSchoenle/terrace-config/commit/b4bf1420d3692e4cf3de33eb4a87c44dec6ec58d))

## [0.3.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.2.2...terrace-contract-v0.3.0) (2026-09-22)


### Features

* implement experimental java implementation ([#98](https://github.com/TimSchoenle/terrace-config/issues/98)) ([26ffc70](https://github.com/TimSchoenle/terrace-config/commit/26ffc70d67d286964688f03d651fe51977e5df4f))


### Bug Fixes

* **deps:** update rust crate jsonschema to v0.55.1 ([#127](https://github.com/TimSchoenle/terrace-config/issues/127)) ([8599dbc](https://github.com/TimSchoenle/terrace-config/commit/8599dbc9a0a1a671ae6274855c6295e877df5f6a))
* **deps:** update rust crate jsonschema to v0.56.0 ([#131](https://github.com/TimSchoenle/terrace-config/issues/131)) ([14b5729](https://github.com/TimSchoenle/terrace-config/commit/14b5729ab582f721dae9eab80d3d18fed9ae0484))
* **deps:** update rust crate toml to v1.1.6 ([#144](https://github.com/TimSchoenle/terrace-config/issues/144)) ([f7b403b](https://github.com/TimSchoenle/terrace-config/commit/f7b403b938576c0c1766b02b367bc4e35bfb77cf))


### Miscellaneous

* **deps:** update rust crate toml to v1.1.6 ([#163](https://github.com/TimSchoenle/terrace-config/issues/163)) ([1934d03](https://github.com/TimSchoenle/terrace-config/commit/1934d03aeca21462490649a6ed6de7bf32a52b6d))


### Dependencies

* **deps:** lock file maintenance ([#172](https://github.com/TimSchoenle/terrace-config/issues/172)) ([bb1a406](https://github.com/TimSchoenle/terrace-config/commit/bb1a406dd2be432080730502f6b02a74eaf4d616))

## [0.2.2](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.2.1...terrace-contract-v0.2.2) (2026-09-10)


### Miscellaneous

* **cli:** re-release as 0.2.2 to publish the image 0.2.1 never got ([#119](https://github.com/TimSchoenle/terrace-config/issues/119)) ([87b2ce8](https://github.com/TimSchoenle/terrace-config/commit/87b2ce84717ca3bb1930b2308c7cd630dce89607))

## [0.2.1](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.2.0...terrace-contract-v0.2.1) (2026-09-10)


### Bug Fixes

* **deps:** update rust crate sha2 to 0.11 ([#112](https://github.com/TimSchoenle/terrace-config/issues/112)) ([6131467](https://github.com/TimSchoenle/terrace-config/commit/61314675a6d6b54a6ee96ff8290afcb8992f3c29))
* **deps:** update rust crate toml to v1 ([#101](https://github.com/TimSchoenle/terrace-config/issues/101)) ([78bd77f](https://github.com/TimSchoenle/terrace-config/commit/78bd77f872470d20b77f4f00b540f7f449e69e59))

## [0.2.0](https://github.com/TimSchoenle/terrace-config/compare/terrace-contract-v0.1.0...terrace-contract-v0.2.0) (2026-09-10)


### Features

* **cli:** the consumer half — the gates, the markers, the derived documents and the network ([#104](https://github.com/TimSchoenle/terrace-config/issues/104)) ([a6ce4e5](https://github.com/TimSchoenle/terrace-config/commit/a6ce4e5e05d76c5ef190c11b1d45ba5f451e9153))
* one contract toolchain for every implementation ([#96](https://github.com/TimSchoenle/terrace-config/issues/96)) ([59ee6a6](https://github.com/TimSchoenle/terrace-config/commit/59ee6a6c9e49e88bbcc0a37a4d6821652b388bf7))


### Bug Fixes

* **deps:** update rust crate toml to 0.9 ([#100](https://github.com/TimSchoenle/terrace-config/issues/100)) ([0cf063c](https://github.com/TimSchoenle/terrace-config/commit/0cf063c36897a9f15c7843690f579f06ba0c9224))


### Miscellaneous

* **deps:** pin rust crate serde_norway to =0.9.42 ([#109](https://github.com/TimSchoenle/terrace-config/issues/109)) ([ee20865](https://github.com/TimSchoenle/terrace-config/commit/ee20865b4ac9cc4b12ce4bb7630165626531a9d9))
* **deps:** pin rust crate toml to =0.8.23 ([#99](https://github.com/TimSchoenle/terrace-config/issues/99)) ([2f1049e](https://github.com/TimSchoenle/terrace-config/commit/2f1049ef28a888c8a09712f9765d7450f78261d8))
