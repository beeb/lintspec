# Changelog

All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.


## [0.22.0] - 2027-01-02

### Changed

- **(deps)** [**breaking**] update figment to 0.11 ([#285](https://github.com/beeb/lintspec/pull/285)) - ([7fdc4b9](https://github.com/beeb/lintspec/commit/7fdc4b93fdbadf83d90aecabd5a7b79ff091ea82))




**Full Changelog**: [0.21.0...0.22.0](https://github.com/beeb/lintspec/compare/v0.21.0...v0.22.0)


## [0.21.0] - 2026-12-20

### Added

- **(files)** [**breaking**] always sort and deduplicate found files ([#273](https://github.com/beeb/lintspec/pull/273)) - ([b74cae0](https://github.com/beeb/lintspec/commit/b74cae0bfa68e6ec407aa3aca7778eac095a00f1))

### Changed

- [**breaking**] update MSRV and dependencies ([#266](https://github.com/beeb/lintspec/pull/266)) - ([03418c4](https://github.com/beeb/lintspec/commit/03418c42f4c2ed09cd41731df56b2d51bc0d3142))
- [**breaking**] various simplifications ([#275](https://github.com/beeb/lintspec/pull/275)) - ([2d2b1cd](https://github.com/beeb/lintspec/commit/2d2b1cd2f213406f0518db77d628b4fc9fe0d661))

### Fixed

- **(files)** don't skip folders with a dot in their name ([#272](https://github.com/beeb/lintspec/pull/272)) - ([c6b1b72](https://github.com/beeb/lintspec/commit/c6b1b726c1d6931ec16b8d574a95ad324d4a0c19))
- **(lint)** [**breaking**] report extra @param at its real location ([#268](https://github.com/beeb/lintspec/pull/268)) - ([151a626](https://github.com/beeb/lintspec/commit/151a626f23bd05bcfae9dc3cefac85119ae4f824))
- **(lint)** skip unnamed params when counting @param ([#269](https://github.com/beeb/lintspec/pull/269)) - ([3672ace](https://github.com/beeb/lintspec/commit/3672ace1c65df10ea4243465471f73263f7e6350))

### Removed

- remove fastrand and zerocopy dependencies ([#276](https://github.com/beeb/lintspec/pull/276)) - ([b0227f1](https://github.com/beeb/lintspec/commit/b0227f1146e33b7065e5b3443cf6f94efdc29d72))
- [**breaking**] remove the slang parser backend ([#277](https://github.com/beeb/lintspec/pull/277)) - ([dacb1cb](https://github.com/beeb/lintspec/commit/dacb1cb5fe87001689d2b3f588c4e08963d139f0))




**Full Changelog**: [0.20.0...0.21.0](https://github.com/beeb/lintspec/compare/v0.20.0...v0.21.0)


## [0.20.0] - 2026-11-02

### Changed

- **(deps)** [**breaking**] update deps ([#261](https://github.com/beeb/lintspec/pull/261)) - ([3e4e8be](https://github.com/beeb/lintspec/commit/3e4e8bec355cc832227f86de43de88fc63bf058a))






**Full Changelog**: [0.19.0...0.20.0](https://github.com/beeb/lintspec/compare/v0.19.0...v0.20.0)


## [0.19.0] - 2026-09-22

### Added


-  [**breaking**] change MSRV to 1.97.1 ([#260](https://github.com/beeb/lintspec/pull/260)) - ([9e836ef](https://github.com/beeb/lintspec/commit/9e836ef0e6e3ed29fea3e32bd3684f56c879e5e4))

### Changed

- **(textindex)** migrate to fearless_simd ([#259](https://github.com/beeb/lintspec/pull/259)) - ([fac8c98](https://github.com/beeb/lintspec/commit/fac8c980683b2bfbe846949b5fe99616b115c11c))






**Full Changelog**: [0.18.1...0.19.0](https://github.com/beeb/lintspec/compare/v0.18.1...v0.19.0)


## [0.18.1] - 2026-08-22




**Full Changelog**: [0.18.0...0.18.1](https://github.com/beeb/lintspec/compare/v0.18.0...v0.18.1)


## [0.18.0] - 2026-07-10

### Changed

- **(deps)** [**breaking**] update dependencies ([#251](https://github.com/beeb/lintspec/pull/251)) - ([a7b973f](https://github.com/beeb/lintspec/commit/a7b973fa99817ee76a00ae996ce974c3e09a40a2))






**Full Changelog**: [0.17.0...0.18.0](https://github.com/beeb/lintspec/compare/v0.17.0...v0.18.0)


## [0.17.0] - 2026-05-10

### Changed


-  [**breaking**] update msrv ([#248](https://github.com/beeb/lintspec/pull/248)) - ([c7f8940](https://github.com/beeb/lintspec/commit/c7f8940f28895e3001f01802653aaa5c88bae358))




**Full Changelog**: [0.16.0...0.17.0](https://github.com/beeb/lintspec/compare/v0.16.0...v0.17.0)


## [0.16.0] - 2026-03-11

### Added


-  add `--stdout` and `--exit-zero` cli flags ([#236](https://github.com/beeb/lintspec/pull/236)) - ([230b469](https://github.com/beeb/lintspec/commit/230b469ff467ee3d39e294a82b8f53476cb07447))
-  [**breaking**] add `-n` to specify parallelism ([#240](https://github.com/beeb/lintspec/pull/240)) - ([2d59f14](https://github.com/beeb/lintspec/commit/2d59f14270e05233bf4131e3e7176d149c07281f))




**Full Changelog**: [0.15.0...0.16.0](https://github.com/beeb/lintspec/compare/v0.15.0...v0.16.0)


## [0.15.0] - 2026-02-15

### Added

- **(textindex)** [**breaking**] add column position in all encodings ([#229](https://github.com/beeb/lintspec/pull/229)) - ([3bd1b9f](https://github.com/beeb/lintspec/commit/3bd1b9f0370c41a5a19956ada0cdd35d19101c74))



### Changed

- **(error)** [**breaking**] rename enum to ErrorKind and create boxed Error type ([#228](https://github.com/beeb/lintspec/pull/228)) - ([6b85ad9](https://github.com/beeb/lintspec/commit/6b85ad9a2f290d2398f9187d7413ce39f56b4082))

- **(textindex)** [**breaking**] use u32 where appropriate ([#231](https://github.com/beeb/lintspec/pull/231)) - ([e2ecedd](https://github.com/beeb/lintspec/commit/e2ecedd0b80ae20ac3a1bafbf7340b718d4ac5f2))






**Full Changelog**: [0.14.0...0.15.0](https://github.com/beeb/lintspec/compare/v0.14.0...v0.15.0)


## [0.14.0] - 2026-02-11

### Changed


-  [**breaking**] intern strings ([#222](https://github.com/beeb/lintspec/pull/222)) - ([70c6f5c](https://github.com/beeb/lintspec/commit/70c6f5c7a8f173316327170f2067f7e91e25da33))
-  [**breaking**] faster printing (compact) ([#225](https://github.com/beeb/lintspec/pull/225)) - ([e36cfbf](https://github.com/beeb/lintspec/commit/e36cfbfc731f357c1dc88b2b4a4c2ce29808a274))
-  reduce vec allocations and sorting ([#226](https://github.com/beeb/lintspec/pull/226)) - ([045976c](https://github.com/beeb/lintspec/commit/045976c490d36cd14ca2b17b70a581f87747387e))

### Documentation

- **(core)** move to README ([#220](https://github.com/beeb/lintspec/pull/220)) - ([4feb91a](https://github.com/beeb/lintspec/commit/4feb91a394d8d21dcbb7bf42a882e8e3ac4bcfff))

- **(interner)** add missing docs ([#224](https://github.com/beeb/lintspec/pull/224)) - ([29bc27c](https://github.com/beeb/lintspec/commit/29bc27c4b4969fe6fad979295ea99291b09f48aa))






**Full Changelog**: [0.13.0...0.14.0](https://github.com/beeb/lintspec/compare/v0.13.0...v0.14.0)


## [0.13.0] - 2026-02-10

### Changed

- **(core)** use random u64 for DocumentId ([#219](https://github.com/beeb/lintspec/pull/219)) - ([f7f5edc](https://github.com/beeb/lintspec/commit/f7f5edc987c5060b7cb10878bd8b2739fd591c75))


-  [**breaking**] split logic into core crate ([#216](https://github.com/beeb/lintspec/pull/216)) - ([fea17ce](https://github.com/beeb/lintspec/commit/fea17ce886823d59b2dc5c1f3f9a217258d154d8))

### Fixed


-  derive ValueEnum for types used in clap ([#217](https://github.com/beeb/lintspec/pull/217)) - ([b2b045c](https://github.com/beeb/lintspec/commit/b2b045cf4fb796a83036223bf08a0c3c15a47d76))




**Full Changelog**: [0.12.2...0.13.0](https://github.com/beeb/lintspec/compare/v0.12.2...v0.13.0)


## [0.12.2] - 2025-12-22

### Changed

- **(deps)** update deps ([#213](https://github.com/beeb/lintspec/pull/213)) - ([aa2375b](https://github.com/beeb/lintspec/commit/aa2375bb4b5d8776063c0c4da9c75b6483df4fd1))


-  small improvements ([#203](https://github.com/beeb/lintspec/pull/203)) - ([2e3bd0d](https://github.com/beeb/lintspec/commit/2e3bd0de8cb461f839fdf778ad783e56e465a66d))
-  clippy config ([#206](https://github.com/beeb/lintspec/pull/206)) - ([3811c30](https://github.com/beeb/lintspec/commit/3811c3003213711a50b3696bb23249ffa4174666))
-  move all allow lints to expect ([#209](https://github.com/beeb/lintspec/pull/209)) - ([5ca3fdd](https://github.com/beeb/lintspec/commit/5ca3fddf3df251d971260d07d8971c1726c031cc))

### Documentation


-  typo ([#205](https://github.com/beeb/lintspec/pull/205)) - ([9a68ba4](https://github.com/beeb/lintspec/commit/9a68ba4f875888179fff49dec2413e7c723f6385))




**Full Changelog**: [0.12.1...0.12.2](https://github.com/beeb/lintspec/compare/v0.12.1...v0.12.2)


## [0.12.1] - 2025-11-18

### Tests


-  set git tag for e2e bench ([#201](https://github.com/beeb/lintspec/pull/201)) - ([9af337a](https://github.com/beeb/lintspec/commit/9af337ac8ee3983a3b9b78a71737348853f9e482))




**Full Changelog**: [0.12.0...0.12.1](https://github.com/beeb/lintspec/compare/v0.12.0...v0.12.1)


## [0.12.0] - 2025-11-05

### Changed

- **(deps)** update dependencies ([#197](https://github.com/beeb/lintspec/pull/197)) - ([2356dc7](https://github.com/beeb/lintspec/commit/2356dc7d5b2026cb9b7c4ad433ead9996f926111))

- **(lint)** [**breaking**] check params ([#189](https://github.com/beeb/lintspec/pull/189)) - ([b97b62a](https://github.com/beeb/lintspec/commit/b97b62a5b3d902f95410b2ff5ad6579de8a56574))

- **(lint)** [**breaking**] check returns ([#190](https://github.com/beeb/lintspec/pull/190)) - ([2f96aac](https://github.com/beeb/lintspec/commit/2f96aacc49860f26361f6a7d0f71898bf46f10d5))

- **(lint)** [**breaking**] check notice and dev ([#191](https://github.com/beeb/lintspec/pull/191)) - ([35b4f94](https://github.com/beeb/lintspec/commit/35b4f942f479e0a67ffe40b9c6165ed2c767714c))

- **(lint)** [**breaking**] check author and title ([#192](https://github.com/beeb/lintspec/pull/192)) - ([4dc3c75](https://github.com/beeb/lintspec/commit/4dc3c75d7cbe2cd2913bea51bad32345d3b2ec94))

- **(lint)** avoid cloning spans ([#193](https://github.com/beeb/lintspec/pull/193)) - ([091bbae](https://github.com/beeb/lintspec/commit/091bbae5505cad1ffe8b52f480d2fd4c4770cbf6))

- **(textindex)** chunk processing ([#184](https://github.com/beeb/lintspec/pull/184)) - ([a58f9b9](https://github.com/beeb/lintspec/commit/a58f9b9d1e9220439e0474f66d5facf4d2eef98a))

- **(textindex)** chunk check ([#186](https://github.com/beeb/lintspec/pull/186)) - ([9e55fa1](https://github.com/beeb/lintspec/commit/9e55fa15c14440d703efa5142b19bf15f50c923e))

- **(textindex)** [**breaking**] process line endings with SIMD ([#187](https://github.com/beeb/lintspec/pull/187)) - ([b1f92f4](https://github.com/beeb/lintspec/commit/b1f92f4aeb21778c584e21f67fc7a18829473ba1))

- **(textindex)** optimize unicode processing ([#188](https://github.com/beeb/lintspec/pull/188)) - ([a4273e3](https://github.com/beeb/lintspec/commit/a4273e30b6a77bb48bfc9bace020d0e0104a0982))






**Full Changelog**: [0.11.4...0.12.0](https://github.com/beeb/lintspec/compare/v0.11.4...v0.12.0)


## [0.11.4] - 2025-10-21

### Changed

- **(slang)** update slang legacy parser ([#98](https://github.com/beeb/lintspec/pull/98)) - ([c0a884a](https://github.com/beeb/lintspec/commit/c0a884a8dcc455a1fdd5c75aab09a7924c07b111))



### Documentation


-  update benchmark in readme ([#183](https://github.com/beeb/lintspec/pull/183)) - ([5329ae4](https://github.com/beeb/lintspec/commit/5329ae4d94d64f5e6486092ef687c16c1630bce6))




**Full Changelog**: [0.11.3...0.11.4](https://github.com/beeb/lintspec/compare/v0.11.3...v0.11.4)


## [0.11.3] - 2025-10-18

### Added

- **(solar)** expose LintspecVisitor definitions and complete_text_ranges ([#179](https://github.com/beeb/lintspec/pull/179)) - ([eebb060](https://github.com/beeb/lintspec/commit/eebb0604f44d8603953d9edeaa3153b9f6d3e90d))



### Changed

- **(solar)** take definitions by mutable reference ([#180](https://github.com/beeb/lintspec/pull/180)) - ([fc1249c](https://github.com/beeb/lintspec/commit/fc1249c5be59d0b6fd5497b3c1cd9405fef1f108))

- **(solar)** use 256-bit register (avx2) ([#181](https://github.com/beeb/lintspec/pull/181)) - ([72b86bc](https://github.com/beeb/lintspec/commit/72b86bcc1c8f21a5a90b381122c2cb712cddf594))



### Documentation


-  update readme ([#177](https://github.com/beeb/lintspec/pull/177)) - ([1ce735b](https://github.com/beeb/lintspec/commit/1ce735be8123d5f6d01024c1f4180bcbbdda8e02))




**Full Changelog**: [0.11.2...0.11.3](https://github.com/beeb/lintspec/compare/v0.11.2...v0.11.3)


## [0.11.2] - 2025-10-16

### Added


-  add run function ([#175](https://github.com/beeb/lintspec/pull/175)) - ([961e21c](https://github.com/beeb/lintspec/commit/961e21c63241c6e18ed9feae3216d383de2e2e76))

### Changed


-  don't negate all file types in ignore's TypesBuilder ([#176](https://github.com/beeb/lintspec/pull/176)) - ([7d4bef0](https://github.com/beeb/lintspec/commit/7d4bef0a2640647c467c3c36efade65b95af2368))

### Documentation


-  comments ([#172](https://github.com/beeb/lintspec/pull/172)) - ([dd0bf7e](https://github.com/beeb/lintspec/commit/dd0bf7e1304dafecc6af3db5ea93697215960cbf))

### Fixed


-  update ignore crate ([#174](https://github.com/beeb/lintspec/pull/174)) - ([9e415c2](https://github.com/beeb/lintspec/commit/9e415c2688ba636c6c8eeab1bf17894cb0ba0bbe))




**Full Changelog**: [0.11.1...0.11.2](https://github.com/beeb/lintspec/compare/v0.11.1...v0.11.2)


## [0.11.1] - 2025-10-15

### Tests


-  remove miette decorations and color during test ([#170](https://github.com/beeb/lintspec/pull/170)) - ([e1ffe21](https://github.com/beeb/lintspec/commit/e1ffe21798c71573af74f495fe49fbd1b338d37b))




**Full Changelog**: [0.11.0...0.11.1](https://github.com/beeb/lintspec/compare/v0.11.0...v0.11.1)


## [0.11.0] - 2025-10-15

### Added


-  [**breaking**] make solar the default parser ([#168](https://github.com/beeb/lintspec/pull/168)) - ([4b1ed48](https://github.com/beeb/lintspec/commit/4b1ed48daa9d6fc8cb3d54658e3c560e7cc60fb6))

### Changed

- **(definitions)** improve TextIndex advance ([#163](https://github.com/beeb/lintspec/pull/163)) - ([f7c10dc](https://github.com/beeb/lintspec/commit/f7c10dcc361b548c953022771075ed03cafed09e))

- **(solar)** improve span calculations ([#161](https://github.com/beeb/lintspec/pull/161)) - ([589aeaf](https://github.com/beeb/lintspec/commit/589aeafcf7c42a660e53f1339f415a280c662488))

- **(solar)** [**breaking**] use SIMD to accelerate offset calculations ([#164](https://github.com/beeb/lintspec/pull/164)) - ([1352848](https://github.com/beeb/lintspec/commit/135284863585d35cd8bc4dfbffad393172ed789e))


-  generic functions with inner non-generic params ([#159](https://github.com/beeb/lintspec/pull/159)) - ([ee7ea9c](https://github.com/beeb/lintspec/commit/ee7ea9cf2a07798aa9ff4b7520c42163ff0b104e))

### Documentation


-  update versions and library usage ([#166](https://github.com/beeb/lintspec/pull/166)) - ([b091959](https://github.com/beeb/lintspec/commit/b09195973b1b1abd13b5c90cea493f91d5c59613))

### Fixed

- **(textindex)** populating offset zero ([#167](https://github.com/beeb/lintspec/pull/167)) - ([a571ce7](https://github.com/beeb/lintspec/commit/a571ce78ddd7780b2682b8528ad2a37556c7c746))



### Removed


-  remove two benches that are noisy ([#162](https://github.com/beeb/lintspec/pull/162)) - ([f3a3ce2](https://github.com/beeb/lintspec/commit/f3a3ce27ceba097a5d73e888463d2524e1dafe10))

### Tests


-  add unicode sample ([#165](https://github.com/beeb/lintspec/pull/165)) - ([554ca96](https://github.com/beeb/lintspec/commit/554ca969ba4788a1b9c4dc35b28107756bfc7a2b))




**Full Changelog**: [0.10.0...0.11.0](https://github.com/beeb/lintspec/compare/v0.10.0...v0.11.0)


## [0.10.0] - 2025-10-10

### Added


-  [**breaking**] add support for contracts, interfaces, and libraries ([#149](https://github.com/beeb/lintspec/pull/149)) - ([e1c6dce](https://github.com/beeb/lintspec/commit/e1c6dcefc3bc498436083b3f0e31878ef5937ec8))

### Changed


-  [**breaking**] derive macro for definitions ([#152](https://github.com/beeb/lintspec/pull/152)) - ([a67d876](https://github.com/beeb/lintspec/commit/a67d876e305cf659412f96ee4345141f0a3e4df5))

### Documentation


-  fix readme include ([#156](https://github.com/beeb/lintspec/pull/156)) - ([0d6b06d](https://github.com/beeb/lintspec/commit/0d6b06dcfc753f55c5295e908657d88b0efa5dbf))

### Fixed


-  fix cargo readme path ([#155](https://github.com/beeb/lintspec/pull/155)) - ([e02d056](https://github.com/beeb/lintspec/commit/e02d056eda0b7c88f30b2a60a63b00534feaef7c))




**Full Changelog**: [0.9.1...0.10.0](https://github.com/beeb/lintspec/compare/v0.9.1...v0.10.0)


## [0.9.1] - 2025-09-16

### Changed


-  box large errors ([#141](https://github.com/beeb/lintspec/pull/141)) - ([dad3b26](https://github.com/beeb/lintspec/commit/dad3b26b97ab34f48056f882e6453c4b122f5376))

### Fixed


-  compact output ([#143](https://github.com/beeb/lintspec/pull/143)) - ([81aa462](https://github.com/beeb/lintspec/commit/81aa46276a656898bda7b3dda8915af412e4c69e))




**Full Changelog**: [0.9.0...0.9.1](https://github.com/beeb/lintspec/compare/v0.9.0...v0.9.1)


## [0.9.0] - 2025-09-11

### Added

- **(cli)** add command to generate shell completions ([#137](https://github.com/beeb/lintspec/pull/137)) - ([d387cad](https://github.com/beeb/lintspec/commit/d387cadaeeefb7c76dcad195bf4aed024cacb366))

- **(flake)** add shell completions generation ([#139](https://github.com/beeb/lintspec/pull/139)) - ([7ab149e](https://github.com/beeb/lintspec/commit/7ab149e85d8ff5d1f51a372cebd9be5bd252516f))


-  [**breaking**] add `cli` feature flag to make more dependencies optional ([#136](https://github.com/beeb/lintspec/pull/136)) - ([3c68daf](https://github.com/beeb/lintspec/commit/3c68dafdfe84754bd482f8e08ba25f7a0388b8aa))

### Changed


-  update example config ([#133](https://github.com/beeb/lintspec/pull/133)) - ([c748986](https://github.com/beeb/lintspec/commit/c7489867dc34a50dd76745ffd3f12dfbc58629ab))

### Documentation


-  readme ([#135](https://github.com/beeb/lintspec/pull/135)) - ([4eaa395](https://github.com/beeb/lintspec/commit/4eaa395fa72eb92b53cb6bf414a0e12893ceb7c3))
-  update readme ([#138](https://github.com/beeb/lintspec/pull/138)) - ([29e0ef4](https://github.com/beeb/lintspec/commit/29e0ef43ccd6a8b2f3287aad3157f7dba259c36b))




**Full Changelog**: [0.8.0...0.9.0](https://github.com/beeb/lintspec/compare/v0.8.0...v0.9.0)


## [0.8.0] - 2025-09-09

### Added

- **(parser)** [**breaking**] parsers own the source buffers ([#127](https://github.com/beeb/lintspec/pull/127)) - ([c9c77a0](https://github.com/beeb/lintspec/commit/c9c77a00481c0ccf0b7115a324a0c2b9163961b2))


-  [**breaking**] add `inheritdoc_override` param for internal functions and modifiers ([#131](https://github.com/beeb/lintspec/pull/131)) - ([e956075](https://github.com/beeb/lintspec/commit/e9560755af7c1fb255028431a25e90facd5fe846))

### Changed


-  update codspeed action ([#129](https://github.com/beeb/lintspec/pull/129)) - ([501820d](https://github.com/beeb/lintspec/commit/501820d2164c56d4d1d43d19ec0f8e028aea9780))

### Removed

- **(slang)** [**breaking**] remove private field from builder ([#132](https://github.com/beeb/lintspec/pull/132)) - ([d83cb74](https://github.com/beeb/lintspec/commit/d83cb741a9c3054ba7c71b547196b414161db066))






**Full Changelog**: [0.7.1...0.8.0](https://github.com/beeb/lintspec/compare/v0.7.1...v0.8.0)

## [0.7.1] - 2025-09-02

### Changed


-  make parser optional ([#124](https://github.com/beeb/lintspec/pull/124)) - ([3cde643](https://github.com/beeb/lintspec/commit/3cde64362167258ad3a3fa88083e8cf6e851e2f7))




**Full Changelog**: [0.7.0...0.7.1](https://github.com/beeb/lintspec/compare/v0.7.0...v0.7.1)

## [0.7.0] - 2025-08-29

### Added

- **(config)** [**breaking**] add config path CLI argument ([#121](https://github.com/beeb/lintspec/pull/121)) - ([6022705](https://github.com/beeb/lintspec/commit/602270568842b817b27d926fa741a288b173501b))



### Changed

- **(deps)** update deps ([#117](https://github.com/beeb/lintspec/pull/117)) - ([d728fb1](https://github.com/beeb/lintspec/commit/d728fb12343b5d141f335b926ca539f5cd805eb0))


-  update actions in cargo-dist ([#116](https://github.com/beeb/lintspec/pull/116)) - ([6c93c22](https://github.com/beeb/lintspec/commit/6c93c22a7c64544d73917125b6c0ea40fb1a3b4d))




**Full Changelog**: [0.6.2...0.7.0](https://github.com/beeb/lintspec/compare/v0.6.2...v0.7.0)

## [0.6.2] - 2025-08-12

### Added

- **(bench)** add more benchmarks ([#105](https://github.com/beeb/lintspec/pull/105)) - ([f2a3d9c](https://github.com/beeb/lintspec/commit/f2a3d9c1f60ca185d4bd8712886f1cba37366f59))


-  add trusted publishing ([#108](https://github.com/beeb/lintspec/pull/108)) - ([4ad36c5](https://github.com/beeb/lintspec/commit/4ad36c556d96f972e369deb269af9e26c88177c1))

### Changed

- **(deps)** update deps ([#103](https://github.com/beeb/lintspec/pull/103)) - ([349bc06](https://github.com/beeb/lintspec/commit/349bc06f41f634178a8442500b26b65fb5600e90))

- **(deps)** bump actions/download-artifact from 4 to 5 ([#109](https://github.com/beeb/lintspec/pull/109)) - ([1df56c7](https://github.com/beeb/lintspec/commit/1df56c79def540417ecdde1054b4d6746b8a737d))


-  use environment for crates.io secret ([#107](https://github.com/beeb/lintspec/pull/107)) - ([888cc04](https://github.com/beeb/lintspec/commit/888cc0425381a52fa8863c232320a05fb7a0f3a0))
-  let-chains and dependencies update ([#106](https://github.com/beeb/lintspec/pull/106)) - ([0fed638](https://github.com/beeb/lintspec/commit/0fed638af35ade0da556a06b6a6e04277b706ebc))
-  revert download-artifact version for cargo-dist ([#110](https://github.com/beeb/lintspec/pull/110)) - ([03ab645](https://github.com/beeb/lintspec/commit/03ab645c6bd2fd8f2478531f7b718b21b2dfdcde))
-  update checkout action version ([#111](https://github.com/beeb/lintspec/pull/111)) - ([1a29c06](https://github.com/beeb/lintspec/commit/1a29c06b860fa57f77b9362edc811ec0f6d762d8))

### Fixed

- **(natspec)** consume input in parser to avoid winnow errors ([#102](https://github.com/beeb/lintspec/pull/102)) - ([bf5e21f](https://github.com/beeb/lintspec/commit/bf5e21f1fe4d6836a669bacff687c16053424cf3))






**Full Changelog**: [0.6.1...0.6.2](https://github.com/beeb/lintspec/compare/v0.6.1...v0.6.2)

<!-- generated by git-cliff -->
## [0.6.1] - 2025-06-27

### Added

- **(lint)** orphan params generate diagnostics ([#99](https://github.com/beeb/lintspec/pull/99)) - ([10de7ad](https://github.com/beeb/lintspec/commit/10de7adf96d7118148c8670fd1fd7dd557a840ad))

- **(lint)** refine diagnostic range for extra params ([#100](https://github.com/beeb/lintspec/pull/100)) - ([56e1ef2](https://github.com/beeb/lintspec/commit/56e1ef2a7b80dcaaafb0acf120ece3ee0801b04f))



### Changed

- **(changelog)** automatically assign features to the "Added" group ([#94](https://github.com/beeb/lintspec/pull/94)) - ([eff452d](https://github.com/beeb/lintspec/commit/eff452dc0ab971977b37d20620d860ec019cb846))

- **(flake)** reduce toolchain scope ([#96](https://github.com/beeb/lintspec/pull/96)) - ([d247d97](https://github.com/beeb/lintspec/commit/d247d974c6dea3ebff59f44c6d10901b62b418e8))


-  rust edition 2024 ([#101](https://github.com/beeb/lintspec/pull/101)) - ([7498d5a](https://github.com/beeb/lintspec/commit/7498d5a463e7eafc2bea01bc62165a66ceeb8ff6))




**Full Changelog**: [0.6.0...0.6.1](https://github.com/beeb/lintspec/compare/v0.6.0...v0.6.1)

## [0.6.0] - 2025-06-04

### Added

- **(definitions)** add TryInto/TryFrom implementations for each variant ([#80](https://github.com/beeb/lintspec/pull/80)) - ([1bd37fa](https://github.com/beeb/lintspec/commit/1bd37fa4c4c3cac829fa1ec8e24125d6400128de))

-  [**breaking**] solar parsing backend ([#69](https://github.com/beeb/lintspec/pull/69)) - ([01e39ee](https://github.com/beeb/lintspec/commit/01e39ee613d1e1d32352972a94b3792b77a212a2))


### Changed

- **(deps)** update cargo deps ([#92](https://github.com/beeb/lintspec/pull/92)) - ([0a4c251](https://github.com/beeb/lintspec/commit/0a4c2518be38eb1e53db5c4aea82b9da8d567744))

- **(flake)** refactor flake ([#81](https://github.com/beeb/lintspec/pull/81)) - ([cc67a60](https://github.com/beeb/lintspec/commit/cc67a602e1073b086e3572116640d06a63d6e562))

- **(flake)** update ([#88](https://github.com/beeb/lintspec/pull/88)) - ([cb93eb8](https://github.com/beeb/lintspec/commit/cb93eb835c88a86d54a01dcdc7e43f2241f5da22))

- **(parser)** [**breaking**] change input from path to reader ([#74](https://github.com/beeb/lintspec/pull/74)) - ([7f29a31](https://github.com/beeb/lintspec/commit/7f29a31890cbf960c4a9dcbe83dc7d1a5003e562))

### Documentation

- **(readme)** add codspeed badge ([#82](https://github.com/beeb/lintspec/pull/82)) - ([ade1baf](https://github.com/beeb/lintspec/commit/ade1baf97d4dade5653b4827dd54f336feb0cc7d))

- **(readme)** fix command ([#84](https://github.com/beeb/lintspec/pull/84)) - ([fbe5ffd](https://github.com/beeb/lintspec/commit/fbe5ffde016bd6613a68564e7c2c66767b25d6e9))

- **(readme)** update benchmarks for 0.6 ([#93](https://github.com/beeb/lintspec/pull/93)) - ([593ed4b](https://github.com/beeb/lintspec/commit/593ed4b76dcfe477411a2f78354b0d1bb3411dbc))



### Fixed

- **(natspec)** [**breaking**] consider some comment delimiters as errors ([#77](https://github.com/beeb/lintspec/pull/77)) - ([3156ea0](https://github.com/beeb/lintspec/commit/3156ea0b384da29d3237bc0024624e728c129993))

- **(slang)** ignore non-doc-comments in span ([#76](https://github.com/beeb/lintspec/pull/76)) - ([fbc2dce](https://github.com/beeb/lintspec/commit/fbc2dcef1a3e8ff9c2a32c4d2c496e2f97e57121))

- **(slang)** ignore natspec comments which start with too many slashes or stars ([#78](https://github.com/beeb/lintspec/pull/78)) - ([fc411f0](https://github.com/beeb/lintspec/commit/fc411f0c0dbf49506e7450c9ee48694729dc1cb1))

- **(slang)** span start for variable definition with non-native type ([#85](https://github.com/beeb/lintspec/pull/85)) - ([4519ba0](https://github.com/beeb/lintspec/commit/4519ba0920df5c0cb52f54e0b4559ea0f509fee6))

- **(solar)** temp fix for bad line endings on Windows ([#83](https://github.com/beeb/lintspec/pull/83)) - ([0fad2c1](https://github.com/beeb/lintspec/commit/0fad2c16005632a4ff5567f1bec1266ca512a8dc))

- **(solar)** differences in offsets/spans ([#86](https://github.com/beeb/lintspec/pull/86)) - ([e40d552](https://github.com/beeb/lintspec/commit/e40d552ea0939929aa309eba36e2f409b809cecf))



### Tests

- **(definitions)** simplify parsing helper ([#79](https://github.com/beeb/lintspec/pull/79)) - ([92cba6f](https://github.com/beeb/lintspec/commit/92cba6f3caad469a8088ae552acf69b9f638f829))






**Full Changelog**: [0.5.0...0.6.0](https://github.com/beeb/lintspec/compare/v0.5.0...v0.6.0)

## [0.5.0] - 2025-04-19

### Changed

- **(definitions)** create own text range type ([#70](https://github.com/beeb/lintspec/pull/70)) - ([e50f927](https://github.com/beeb/lintspec/commit/e50f927681ba6d838e391b84d079a83ba2e4bf25))

- **(deps)** bump actions/create-github-app-token from 1 to 2 ([#68](https://github.com/beeb/lintspec/pull/68)) - ([e109dc6](https://github.com/beeb/lintspec/commit/e109dc603b1a6054b63d0ee38bf1d59ea3f07b6a))

- **(deps)** update dependencies ([#71](https://github.com/beeb/lintspec/pull/71)) - ([619c3d9](https://github.com/beeb/lintspec/commit/619c3d92e8e73efcb4aa873ff347e2f6cc783e8e))


-  [**breaking**] allow to skip solidity version detection ([#67](https://github.com/beeb/lintspec/pull/67)) - ([d087faa](https://github.com/beeb/lintspec/commit/d087faaebfb485b8abc18d9fd83258f1d55e904f))
-  update runner image for dist ([#72](https://github.com/beeb/lintspec/pull/72)) - ([b4ddd0f](https://github.com/beeb/lintspec/commit/b4ddd0fd6e336aaa7da72544e221af55caba83f9))

### Documentation


-  pin action version in readme ([#63](https://github.com/beeb/lintspec/pull/63)) - ([dc97ea4](https://github.com/beeb/lintspec/commit/dc97ea456b503e8e258aa7c3ed723b66528491a3))
-  fix example for action extra args ([#65](https://github.com/beeb/lintspec/pull/65)) - ([7970bc2](https://github.com/beeb/lintspec/commit/7970bc2dc27882f5752e3d493c3f63d4f894972f))

### Fixed

- **(slang)** normalize the span for definitions ([#66](https://github.com/beeb/lintspec/pull/66)) - ([314ba71](https://github.com/beeb/lintspec/commit/314ba711a06db426a0395daf56e2c8eb1b22ef13))






**Full Changelog**: [0.4.1...0.5.0](https://github.com/beeb/lintspec/compare/v0.4.1...v0.5.0)

## [0.4.1] - 2025-03-19

### Changed


-  update readme benchmark ([#59](https://github.com/beeb/lintspec/pull/59)) - ([a27384a](https://github.com/beeb/lintspec/commit/a27384a9dc280940a6987b6266f03a117747cee1))
-  contributing guide ([#60](https://github.com/beeb/lintspec/pull/60)) - ([93e52d7](https://github.com/beeb/lintspec/commit/93e52d7379c7aa7990af478b45facca6b2bfc863))

### Documentation


-  add missing documentation ([#57](https://github.com/beeb/lintspec/pull/57)) - ([013d524](https://github.com/beeb/lintspec/commit/013d5244c3719be81330393f1d4ec6dc3e8a02ab))

### Fixed


-  undesirable print-out of config ([#62](https://github.com/beeb/lintspec/pull/62)) - ([d09bc4e](https://github.com/beeb/lintspec/commit/d09bc4e9841cc1bbf56596303de72174bc023e85))




**Full Changelog**: [0.4.0...0.4.1](https://github.com/beeb/lintspec/compare/v0.4.0...v0.4.1)

## [0.4.0] - 2025-03-13

### Added


-  add cargo deny ([#49](https://github.com/beeb/lintspec/pull/49)) - ([d144a9c](https://github.com/beeb/lintspec/commit/d144a9c4b56417123313c7d530b4895c74639e69))

### Changed


-  update readme ([#51](https://github.com/beeb/lintspec/pull/51)) - ([79a7638](https://github.com/beeb/lintspec/commit/79a763877f7b5750322b93861b7ab5381e162e22))
-  [**breaking**] separate parsing from validation ([#54](https://github.com/beeb/lintspec/pull/54)) - ([9cdd90d](https://github.com/beeb/lintspec/commit/9cdd90d69d469c15ac539ec499e82ee96dc29c6e))
-  [**breaking**] granular configuration ([#56](https://github.com/beeb/lintspec/pull/56)) - ([e286013](https://github.com/beeb/lintspec/commit/e286013090873fda3e14347b3cdc6198b9761e18))

### Removed


-  remove deprecated feature ([#53](https://github.com/beeb/lintspec/pull/53)) - ([8cfc11f](https://github.com/beeb/lintspec/commit/8cfc11f4bfe077967365c517c7c0eb3daded8984))




**Full Changelog**: [0.3.0...0.4.0](https://github.com/beeb/lintspec/compare/v0.3.0...v0.4.0)

## [0.3.0] - 2025-02-25

### Added

- **(config)** add `enforce-all` flag (#44) - ([7373f00](https://github.com/beeb/lintspec/commit/7373f00a2efecc4dd5a1528b6c817e77c8c993ca))


-  add option to sort results by file path (#41) - ([3ca29cc](https://github.com/beeb/lintspec/commit/3ca29cc3d7a5c2a4d0f5dbb522962c7c75686bc9))

### Changed

- **(definitions)** [**breaking**] conversion functions (#47) - ([7a5742d](https://github.com/beeb/lintspec/commit/7a5742d811fd38f2fbf8270d6f09d42a29f17f75))

- **(natspec)** parser improvements to support weird edge-cases (#39) - ([97b30c9](https://github.com/beeb/lintspec/commit/97b30c93b29262b2308441856624bc00cfa7f31a))


-  allow enforcing natspec on specific items (#42) - ([7d9a5b3](https://github.com/beeb/lintspec/commit/7d9a5b33364981a3478b47b4789f64d1740e0b2d))
-  [**breaking**] apply more lints from clippy (#45) - ([9c7dad9](https://github.com/beeb/lintspec/commit/9c7dad9cef3a1a26a3b6e4c825c88bc65e535564))
-  update changelog format (#48) - ([be7ab2b](https://github.com/beeb/lintspec/commit/be7ab2b84b9f35ad8a7544bb67a1f796a75baf85))

### Documentation


-  update readme (#43) - ([05a147a](https://github.com/beeb/lintspec/commit/05a147a5cb9207a51a619d1a05a7c909d6ad3fcd))
-  add documentation (#46) - ([353d659](https://github.com/beeb/lintspec/commit/353d659b42bedc35cae9ca08a727a05a167c20e7))

### Fixed

- **(config)** parsing of the struct-params arg (#40) - ([861f472](https://github.com/beeb/lintspec/commit/861f4724cf7d99f13d1ac1b72ecd0901e20544d3))

- **(definitions)** comments filtering (#35) - ([dc25919](https://github.com/beeb/lintspec/commit/dc25919c4186285ba46d0036ac8ada07eb0036e5))


-  natspec parser and function returns validation (#37) - ([f1c0d5f](https://github.com/beeb/lintspec/commit/f1c0d5fc7ac0488a815b6d5374cf2fb49102ef78))




**Full Changelog**: [0.2.0...0.3.0](https://github.com/beeb/lintspec/compare/v0.2.0...v0.3.0)

## [0.2.0] - 2025-02-21

### Changed

- **(cli)** [**breaking**] make documenting struct members optional (#32) - ([ee02f55](https://github.com/beeb/lintspec/commit/ee02f55410e5ea779f68e7aaf55b2274bcc5f9df))

- **(definitions)** replace macro with function (#24) - ([7b6ec13](https://github.com/beeb/lintspec/commit/7b6ec1308b66db00905ca094caaa6f3ce03e3a04))


-  [**breaking**] make most structs non exhaustive and add builders (#25) - ([f491e0d](https://github.com/beeb/lintspec/commit/f491e0d01dc83b0bb56db29eda675653d43cb421))
-  modify changelog format (#26) - ([f945663](https://github.com/beeb/lintspec/commit/f945663293ddff9f49fba413e45e06d83921a5aa))
-  typo in template (#29) - ([303bd7b](https://github.com/beeb/lintspec/commit/303bd7b55fa4b0d4077212dbf758d6c73951c384))

### Fixed

- **(definitions)** parse modifier without params (#22) - ([4a335de](https://github.com/beeb/lintspec/commit/4a335deff8057a4a80908135f921808880c17d00))

- **(definitions)** duplicate results for queries with quantifiers (#34) - ([c68040e](https://github.com/beeb/lintspec/commit/c68040e0f0c333203e631ebe5cfdebdd226cd62d))


-  fix git-cliff template (#27) - ([f2fa658](https://github.com/beeb/lintspec/commit/f2fa65827c44fa02d45476b0bba7a82458a15ec0))
-  fix template (#28) - ([ea014bc](https://github.com/beeb/lintspec/commit/ea014bcd05e47edbe5a61e4d4301c4a4c27d7d07))
-  fix tags in template (#30) - ([99a5961](https://github.com/beeb/lintspec/commit/99a5961a8c2efa6fd36e04071a778ae890e22a08))
-  various validation logic fixes and add a bunch of tests (#33) - ([2ff8f1f](https://github.com/beeb/lintspec/commit/2ff8f1fe510ff2428e2ba17769f76b78dfcced0b))




**Full Changelog**: [0.1.6...0.2.0](https://github.com/beeb/lintspec/compare/v0.1.6...v0.2.0)

## [0.1.6] - 2025-02-20

### Added

- Add github action (#15) - ([05431f6](https://github.com/beeb/lintspec/commit/05431f6ca93fa59333a927a7ccb0dc6aeb5ccb4a))
- Add tests (#21) - ([bf7e4fc](https://github.com/beeb/lintspec/commit/bf7e4fc15eff6ca32ea007fde5a0e85351b38d9f))

### Fixed

- Parent ignore files must be enabled (#17) - ([6d9663e](https://github.com/beeb/lintspec/commit/6d9663e68d00a4cbe3a734e71e87a8f140613e90))
- Return comment should not include return name (#19) - ([8be4150](https://github.com/beeb/lintspec/commit/8be4150d45039a7eda95f135ee4d34eb73bbe0a9))
- Process functions without returns (#20) - ([7fdfbda](https://github.com/beeb/lintspec/commit/7fdfbda4856eeb94ac29cca9cb4cd6b2332842d5))

## [0.1.5] - 2025-02-20

### Fixed

- Output a line return after json output (#12) - ([89f616f](https://github.com/beeb/lintspec/commit/89f616ff029229ecc49a89ea443e0dfe9bdebcb7))
- Merging of config from CLI and config file (#14) - ([bbef59a](https://github.com/beeb/lintspec/commit/bbef59ad3d68031d0258dca8ad47d11edc9c229d))

## [0.1.4] - 2025-02-20

### Documentation

- Fix help text (#9) - ([6f3025e](https://github.com/beeb/lintspec/commit/6f3025e95fc2f377ac5a7d66f157584ac9040125))
- Update readme (#11) - ([a123795](https://github.com/beeb/lintspec/commit/a12379584155c2822168962d7f64ed7af8f03048))

## [0.1.3] - 2025-02-20

### Added

- Add icon to title (#6) - ([0c0f300](https://github.com/beeb/lintspec/commit/0c0f300b717771832e6d41ae0c9a1149e70b54cb))
- Add cargo-dist (#7) - ([fe9a65e](https://github.com/beeb/lintspec/commit/fe9a65e81b37a5b50ec8c2db2cc1dbac4b03d5e3))

### Changed

- Change phrasing - ([71aa36e](https://github.com/beeb/lintspec/commit/71aa36e0421c5d83380ca41d1fe99857244e8c91))

### Fixed

- Highlighted span (#8) - ([e53840f](https://github.com/beeb/lintspec/commit/e53840f7614e018569dfc8be18701b9000709d82))

## [0.1.2] - 2025-02-19

### Added

- Add badges - ([ea6b8a6](https://github.com/beeb/lintspec/commit/ea6b8a61514466ab34ec0343d97d3b20da35da45))

### Changed

- Update benchmark with comparable output format - ([1b0bc92](https://github.com/beeb/lintspec/commit/1b0bc9291b866921bba35778fd8466459146cef8))

### Fixed

- Parsing of the `--out` CLI arg (#3) - ([b0de154](https://github.com/beeb/lintspec/commit/b0de154ed7fca881c737f54d20c80617fff5a9cd))
- Fix links - ([95d8585](https://github.com/beeb/lintspec/commit/95d85857f729c11ce68740754d6144823ed152e7))

## [0.1.1] - 2025-02-19

### Added

- Add workflows (#1) - ([e06b444](https://github.com/beeb/lintspec/commit/e06b4449649758565bc6cc5a064fb2117cf96dc1))

### Changed

- Update readme - ([2369db0](https://github.com/beeb/lintspec/commit/2369db044f00813db0685f4e1b38253d87df6c3d))

