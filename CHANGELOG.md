# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.7.0](https://github.com/noirbizarre/gh-ship/compare/0.6.0..0.7.0) - 2027-01-02

### 💫 Features

- **cli** Color the help and limit its width - ([43a4a0c](https://github.com/noirbizarre/gh-ship/commit/43a4a0c31e49a65e0903a746629e5db07076099a))
- **cli**  🚨 **breaking** Add --color and --no-color, and color JSON in a terminal - ([af9523d](https://github.com/noirbizarre/gh-ship/commit/af9523d844c6005e9622486a1b03291dbbfba7a8))
- **release** Retry a failed publish workflow ([#47](https://github.com/noirbizarre/gh-ship/issues/47)) - ([86523d5](https://github.com/noirbizarre/gh-ship/commit/86523d559de8c94ac8c275c119c8b65415fe69ba))

### 🏗️ Build

- **deps**  🚨 **breaking** Update all dependencies and remove the unused ones - ([16277de](https://github.com/noirbizarre/gh-ship/commit/16277de6d6f9eb9126b755c2ec2850e97e60d3eb))
- **mise** Update the task-only tools - ([ba9d004](https://github.com/noirbizarre/gh-ship/commit/ba9d00493431db712a2f734cc5aab32aed3988c4))
- **mise** Update git-tpl and the locked tools - ([978db0a](https://github.com/noirbizarre/gh-ship/commit/978db0a236e6b90a1c6266ba5decf57840048a49))

### 🔧 CI

- **ship** Streamline preparation and preserve changelog commits - ([3ad60a2](https://github.com/noirbizarre/gh-ship/commit/3ad60a2ffcda39cadab03a652842f312fe42b45c))
- **ship** Use event routing and renewable app tokens - ([0025511](https://github.com/noirbizarre/gh-ship/commit/002551126c60d24e216e7682ea4b661609b12718))

### 🧹 Chores

- **tpl** Merge the latest rust.tpl update - ([6563a79](https://github.com/noirbizarre/gh-ship/commit/6563a79548570d427fb281308f00474b9dbc06cb))
- **tpl** Migrate the template answers - ([08ea006](https://github.com/noirbizarre/gh-ship/commit/08ea0061318b9d640dd1949bb6688f0a05def11b))
- **tpl** Sync streamlined release preparation - ([68d4e0d](https://github.com/noirbizarre/gh-ship/commit/68d4e0d28de54fc797b40b62a5e20bcae00f1a1c))
- **tpl** Sync gh-ship 0.6 template update - ([832fe12](https://github.com/noirbizarre/gh-ship/commit/832fe128993f5cc3a8143584c55fee7d5f06b8d9))

### Tpl

- Render rust at main - ([2755c0c](https://github.com/noirbizarre/gh-ship/commit/2755c0c9686336889ad3355250ebe9c8e8d4d8c5))
- Render rust at main - ([e4fa67f](https://github.com/noirbizarre/gh-ship/commit/e4fa67fa7ba5d429e98bd8beccddcd8eab8ebcb3))
- Render rust at main - ([b11e398](https://github.com/noirbizarre/gh-ship/commit/b11e398da8dc2251dfbad638584ad514c2d94a56))

## [0.6.0](https://github.com/noirbizarre/gh-ship/compare/0.5.0..0.6.0) - 2026-10-28

### 💫 Features

- **auth** Mint and refresh GitHub App installation tokens ([#21](https://github.com/noirbizarre/gh-ship/issues/21)) - ([20b726b](https://github.com/noirbizarre/gh-ship/commit/20b726bb3c541e2f0862645ed293593e331c7a99))
- **release** Support opt-in ref publisher inputs ([#25](https://github.com/noirbizarre/gh-ship/issues/25)) - ([52405d9](https://github.com/noirbizarre/gh-ship/commit/52405d92a47fb71dbbda15561da90e805d61aada))
- **release** Add --no-wait to dispatch the publish workflow and return ([#19](https://github.com/noirbizarre/gh-ship/issues/19)) - ([4bd6f99](https://github.com/noirbizarre/gh-ship/commit/4bd6f9997d777702d1e738f9d536cf10830089a7))
- **run** Detect prepare or release from GitHub Actions events ([#26](https://github.com/noirbizarre/gh-ship/issues/26)) - ([aff9233](https://github.com/noirbizarre/gh-ship/commit/aff92338cb6f506c56fbe28a0d7884a7cb98c646))
- **run** Exit with code 75 when waiting for a run times out ([#18](https://github.com/noirbizarre/gh-ship/issues/18)) - ([65bec41](https://github.com/noirbizarre/gh-ship/commit/65bec416ebd517a3cf67c12a407c3aae984dfde7))

### 🐛 Bug Fixes

- **artifact** Validate protocol metadata recovered from PRs - ([a7dfcc2](https://github.com/noirbizarre/gh-ship/commit/a7dfcc29a4c967f9d905e0e7a610b673a05c623c))
- **branches** Reject mixed collisions and glob base targets - ([b8f631a](https://github.com/noirbizarre/gh-ship/commit/b8f631a60c93f44e75bcd2849791acc9196dfa7f))
- **branches** Enforce safety in lifecycle commands - ([626d9e8](https://github.com/noirbizarre/gh-ship/commit/626d9e83f412d1a0637d397716dc280e95f89bb0))
- **config** Align empty-value rules with the editor schema - ([557de8f](https://github.com/noirbizarre/gh-ship/commit/557de8fc961f6efb4c1acb71c544801e5a30d43f))
- **init** Filter workflow candidates by their release role - ([9a2febe](https://github.com/noirbizarre/gh-ship/commit/9a2febe45a34bad7c16dcea4d18ad2efc507970a))
- **prepare** Isolate staging cleanup by full line identity - ([45615c1](https://github.com/noirbizarre/gh-ship/commit/45615c1c963247170235f3ed405e188ed451eda7))
- **preview** Emit JSON for unchanged release artifacts - ([6d7481e](https://github.com/noirbizarre/gh-ship/commit/6d7481e5feb3012c873be495d052d643c7dd4794))
- **release** Apply latest preference when publishing drafts - ([5403cd4](https://github.com/noirbizarre/gh-ship/commit/5403cd44e19171ea5ae3e8f5c35de9871f660e3d))
- **release** Verify existing tag targets before publishing - ([b211991](https://github.com/noirbizarre/gh-ship/commit/b211991f0c3787d083ffe2dd14888cd0b4299f23))
- **release** Distinguish pending drafts from published releases - ([b561e9a](https://github.com/noirbizarre/gh-ship/commit/b561e9a49ebba17878be1e6f4c27655be9c34170))
- **status** Discover prepare runs on temporary staging refs - ([f584f07](https://github.com/noirbizarre/gh-ship/commit/f584f078474a2ea5e5dec4d59566bf03962b5ce9))
- **validate** Require boolean dry_run on workflow dispatch - ([0fc45e6](https://github.com/noirbizarre/gh-ship/commit/0fc45e696775d3753b16120b55f4bfcd29012f8d))

### 📚 Documentation

- **artifact** Clarify temporary refs for unchanged prepares - ([de54122](https://github.com/noirbizarre/gh-ship/commit/de5412225c01ded47eefcbf8829a0b0c7ff7c9ed))
- **auth** Distinguish durable App keys from temporary tokens - ([dd7f773](https://github.com/noirbizarre/gh-ship/commit/dd7f77365a71289fe01c8f0bcbd59b179f87eac9))
- **branches** Use collision-free release-line examples - ([5e3df52](https://github.com/noirbizarre/gh-ship/commit/5e3df5251db4013a7d3547db7fd785bed39a045f))
- **cli** Describe the implemented verbose output - ([b24c27b](https://github.com/noirbizarre/gh-ship/commit/b24c27b9b5d5e93becb4972ee1d5f506cf044052))
- **cli** Budget job time for graceful wait retries - ([5f3938c](https://github.com/noirbizarre/gh-ship/commit/5f3938ce67e9b9d32ed08f413415a0f106531e1f))
- **concurrency** Scope ref-based keys to prepare-only workflows - ([67684e7](https://github.com/noirbizarre/gh-ship/commit/67684e747f0123243e67fd32c05ff379287e748e))
- **config** Include version among required fields - ([f1babd4](https://github.com/noirbizarre/gh-ship/commit/f1babd431285d326f20fdc09ff7a08a8aff54304))
- **labels** Explain additive updates on reused PRs - ([24f5399](https://github.com/noirbizarre/gh-ship/commit/24f53998f407b8fbcb27a2e8d32b1334d24f2ee9))
- **prepare** Describe hashed staging branch names - ([c380fcf](https://github.com/noirbizarre/gh-ship/commit/c380fcf593c6a95acf703dacd79b1837e3351f81))
- **retry** Distinguish publication adoption from prepare restarts - ([48124d9](https://github.com/noirbizarre/gh-ship/commit/48124d93ad654b7b5a3e4f26e51488eee7fd2f20))
- **schema** Describe actual release content defaults - ([6f811a8](https://github.com/noirbizarre/gh-ship/commit/6f811a86770de43b1f2104bd1a3e3f62d5975692))
- **sign** Clarify GitHub-verified signature preservation - ([f378fc1](https://github.com/noirbizarre/gh-ship/commit/f378fc1136b84949fe16ec058717a75144bc8f38))
- **template** Scope offline claim to artifact validation - ([dad454c](https://github.com/noirbizarre/gh-ship/commit/dad454c15697b3c350a834bb32b537eeb7ec2457))
- **toolchain** Distinguish local and CI Rust selection - ([eb843eb](https://github.com/noirbizarre/gh-ship/commit/eb843eb2ef3f331e5d71a84169bd5ebf002d1ce1))
- **workflow** Acknowledge display-name fallback matching - ([325ae4a](https://github.com/noirbizarre/gh-ship/commit/325ae4aed457d9f9838870fa6a6350e6a953b53b))
- **workflows** Push prepared changes to the staging ref - ([a3252f2](https://github.com/noirbizarre/gh-ship/commit/a3252f2347f4d860b78f16926356ddbdfc578d63))
- **workflows** Document the 50 minute App-token wait limit ([#20](https://github.com/noirbizarre/gh-ship/issues/20)) - ([a45ad3c](https://github.com/noirbizarre/gh-ship/commit/a45ad3c517668eb18faba206c239159cadc4cdd0))
- **workflows** Warn that versioning tools read GITHUB_TOKEN, not GH_TOKEN ([#12](https://github.com/noirbizarre/gh-ship/issues/12)) - ([65ca8a7](https://github.com/noirbizarre/gh-ship/commit/65ca8a7211d3afc9e6b6f1fc6549aabe2d0c6c17))

### 🧪 Tests

- **fixtures** Keep diagnostic inputs LF on Windows - ([5a54106](https://github.com/noirbizarre/gh-ship/commit/5a541064db2ddaab87bd470040d9be1408c45e9d))
- **run** Use a collision-free release-line fixture - ([313adc8](https://github.com/noirbizarre/gh-ship/commit/313adc88c712c2ab8474745aa69242e2ebc148f2))
- **status** Cover scoped runs after staging ref cleanup - ([c58def9](https://github.com/noirbizarre/gh-ship/commit/c58def9831faffb400c584bc1f5a75557227108a))
- **templates** Refresh offline-validation wording snapshots - ([f4c24e5](https://github.com/noirbizarre/gh-ship/commit/f4c24e5ff7f4d33ece54f114172e3ee121a53df3))
- Replace the shell gh stub with a native executable - ([e292161](https://github.com/noirbizarre/gh-ship/commit/e2921611d23d76ec62ccf3e816c78cc7eaa1da04))

### 🧹 Chores

- **tpl** Adopt latest rust.tpl revision - ([909dd80](https://github.com/noirbizarre/gh-ship/commit/909dd801a8fe397dc318b502c629b3f8e3b271ed))
- **tpl** Attach the rust template - ([50d2a58](https://github.com/noirbizarre/gh-ship/commit/50d2a58d25363f795d55c6a6df77858b6ae7057c))

### Tpl

- Render rust at main - ([0134f2e](https://github.com/noirbizarre/gh-ship/commit/0134f2edfbdc84ac38fa1955df7871e388a9bb90))

## [0.5.0](https://github.com/noirbizarre/gh-ship/compare/0.4.0..0.5.0) - 2026-08-15

### 💫 Features

- **validate** Drop the squash-merge settings check - ([c9c9029](https://github.com/noirbizarre/gh-ship/commit/c9c9029e61ff343a3c55bf7166c7e88bf30dfce1))

### 🐛 Bug Fixes

- **schemas** The workflow slug matches either YAML extension - ([b3c1d76](https://github.com/noirbizarre/gh-ship/commit/b3c1d767e21b494f310056acb5e61c1da2dd2662))

### 🔨 Refactor

- **commands** Share repository resolution with `sign` - ([0bf1d86](https://github.com/noirbizarre/gh-ship/commit/0bf1d866a8aaf84343e6e843f5eccbd9a023b7b5))
- **gh** Use `logger::plural` for the retry note - ([cde5cc8](https://github.com/noirbizarre/gh-ship/commit/cde5cc8d8d642a81e02279564f5722f9809d0844))
- **gh** Single short-token generator - ([921372d](https://github.com/noirbizarre/gh-ship/commit/921372d90b58056d93760e8724a00b2d0889cf85))
- **gh** Single `LEGACY_SHIP_ID_INPUT` definition - ([22add30](https://github.com/noirbizarre/gh-ship/commit/22add309eadbf5f6744724ceb2ecb4f471cfc67c))
- **init** Carry paths as `PathBuf` in `InitError` - ([6f9fd7b](https://github.com/noirbizarre/gh-ship/commit/6f9fd7be878e9327326b44b899277ea07263ffdb))
- **templates** Merge `templates::Role` into `gh::workflow::Role` - ([fda2619](https://github.com/noirbizarre/gh-ship/commit/fda26196d9dd059a79a2d2b1bd1eb9da598a8ae7))
- Unify derive style, suggestions, env knobs and imports - ([71de5e5](https://github.com/noirbizarre/gh-ship/commit/71de5e5cef8ecd94f6ecbe62d7c2303358108c0a))

### 📚 Documentation

- **render** Correct the "single MiniJinja entry point" claim - ([7d21753](https://github.com/noirbizarre/gh-ship/commit/7d217531188059045ed303a7474fa7caa96d93a0))
- Fix CLI reference drift - ([b6c513d](https://github.com/noirbizarre/gh-ship/commit/b6c513d4afe60ace427fa8316d35b995aacc2803))
- Align the README with what `gh ship validate` actually checks - ([45c9bb8](https://github.com/noirbizarre/gh-ship/commit/45c9bb802baefdc82ac57ef80e82dbe58bdc79cb))
- Drop the removed `ship id:` line from the sample output - ([eaba759](https://github.com/noirbizarre/gh-ship/commit/eaba759f0e9c2bb52ed9b5bd32eee79002383f53))

### 🧪 Tests

- **sign** Use the shared `MINIMAL_CONFIG` fixture - ([8188d8d](https://github.com/noirbizarre/gh-ship/commit/8188d8dc2994062092e6f2d06ffa9cd9d38c96e7))
- Share `CHANGED_ARTIFACT` and report diagnostics on failed assertions - ([c4a6a79](https://github.com/noirbizarre/gh-ship/commit/c4a6a79256ba8468ffe17f304ba851c1661adf59))

### 🔧 CI

- **git-cliff** Avoid `git-cliff` GitHub integration rate limiting by using a token - ([b8b5d02](https://github.com/noirbizarre/gh-ship/commit/b8b5d02af1aba8c8a7dfa5d36b1caf9438da66c3))
- **mise** Scope resvg and cargo-insta to their tasks - ([2975b40](https://github.com/noirbizarre/gh-ship/commit/2975b409aa8513a9b051559d4dcea1b98420bac3))
- Drop the transitional ship_id bootstrap bridge - ([d649cbf](https://github.com/noirbizarre/gh-ship/commit/d649cbfc93db826ac0e3212bbe4b705eb5ce857e))

## [0.4.0](https://github.com/noirbizarre/gh-ship/compare/0.3.0..0.4.0) - 2026-08-13

### 💫 Features

- **gh** Correlate runs by ref instead of a nonce - ([a9c5619](https://github.com/noirbizarre/gh-ship/commit/a9c56192ada32ad0989e48f3e7f9f6c9c176a56d))
- **init** Ask which token the generated workflows use - ([4892aec](https://github.com/noirbizarre/gh-ship/commit/4892aec13c8b540b9f4128a2293e730fc4fc0289))
- **pr** Make the release commit a Conventional Commit - ([61827cd](https://github.com/noirbizarre/gh-ship/commit/61827cde7e87fb38c6f8da584a41afcd9e3f2d8a))
- **sign** Re-create a commit so GitHub signs it - ([368fb60](https://github.com/noirbizarre/gh-ship/commit/368fb609b39218aae6d9527ea2e9e55288949608))

### 🐛 Bug Fixes

- **gh** Stop sending --repo to gh repo view - ([50fcd6a](https://github.com/noirbizarre/gh-ship/commit/50fcd6a9070b2f1f8a03ac8fa767839705785a23))

### 🔨 Refactor

- **init** Render the workflow templates with MiniJinja - ([f5af34b](https://github.com/noirbizarre/gh-ship/commit/f5af34b21b4b97323922712188da34c6917e7978))

### 📚 Documentation

- **workflows** Stop claiming the release commit is verified - ([5c2c67d](https://github.com/noirbizarre/gh-ship/commit/5c2c67d36db73620b80553e84051343b40bdcd7f))
- Reject the empty-commit alternative to staging - ([fb4b1c3](https://github.com/noirbizarre/gh-ship/commit/fb4b1c3199eef011194497d1a1a68e51f3252b9b))
- Say why the staging branches cannot be hidden - ([d701b88](https://github.com/noirbizarre/gh-ship/commit/d701b8889e228b9bdc64ae8a94abf6169bc3c38f))
- Show how to authenticate with a GitHub App - ([ba768f7](https://github.com/noirbizarre/gh-ship/commit/ba768f779ac39a313b9bdb48ffcec7784067123a))

### 🔧 CI

- Authenticate as a GitHub App - ([b0e9324](https://github.com/noirbizarre/gh-ship/commit/b0e9324a0e3dc2d879082241a245c3e8ea7e82d7))

## [0.3.0](https://github.com/noirbizarre/gh-ship/compare/0.2.2..0.3.0) - 2026-08-12

### 💫 Features

- **config** Name the key a typo was reaching for - ([27cd835](https://github.com/noirbizarre/gh-ship/commit/27cd835094d7f43800b205937f79ce12b0827e1a))
- **config** Let a release line carry its own release branch - ([de554a0](https://github.com/noirbizarre/gh-ship/commit/de554a0b0f797bf150e775e24520991983a084ba))
- **config**  🚨 **breaking** Release from several branches at once - ([b695a90](https://github.com/noirbizarre/gh-ship/commit/b695a900ab7c60f7669fcab26745e62c580fb942))

### 🐛 Bug Fixes

- **init** Suggest branches, not the removed base_branch - ([c05a83b](https://github.com/noirbizarre/gh-ship/commit/c05a83b6e9015f012ed5797ab528e823519ffdc6))
- **templates** Let SHIP_TOKEN reach every gh invocation - ([e46a1d7](https://github.com/noirbizarre/gh-ship/commit/e46a1d79a51517092e8eff9ff596bae5e59af959))
- **templates** Keep the release notes out of the worktree - ([4bd9af0](https://github.com/noirbizarre/gh-ship/commit/4bd9af0f6e1f06ed5719e2bbbb5155735550718d))

### 🔨 Refactor

- **artifact** Move the transport errors out of the protocol module - ([dc6fa8e](https://github.com/noirbizarre/gh-ship/commit/dc6fa8e5f32808063c8bbf3e2cf01a80e8a1ebbf))
- **config** Give each default a single source of truth - ([1026d8b](https://github.com/noirbizarre/gh-ship/commit/1026d8b3d756e5aed9cc5a9a99ccdc86f4d89031))
- **gh** Say closed when closed is what is meant - ([53c5890](https://github.com/noirbizarre/gh-ship/commit/53c58904aacee0d0924f25bf05627d133efbb8c4))
- **gh** Let Gh own the repository it talks to - ([62718e8](https://github.com/noirbizarre/gh-ship/commit/62718e8f178e3fd18419c5be30130378c613de6d))
- **gh** Name the pull request arguments - ([3acc345](https://github.com/noirbizarre/gh-ship/commit/3acc345b577510ee2d8453bceb78f448bf611782))
- **gh** Centralise the stderr vocabularies and the env knobs - ([d0e6267](https://github.com/noirbizarre/gh-ship/commit/d0e626775f1f8a3d9387b538fbe56daf0cddbb0d))
- **init** Enumerate the errors instead of raising them ad hoc - ([eda6d9f](https://github.com/noirbizarre/gh-ship/commit/eda6d9f3a2236856e1dd9d93b4c0fc3be8786986))
- Settle the conventions that had drifted into variants - ([3cdc17f](https://github.com/noirbizarre/gh-ship/commit/3cdc17faaec54fffce1c00520b59b6a0fa505596))

### 📚 Documentation

- Number the branch precedence the same way everywhere - ([ca6c60c](https://github.com/noirbizarre/gh-ship/commit/ca6c60c7d447c7d92690f7ab641d4af13c0f8051))
- Show the output the commands actually print - ([410449a](https://github.com/noirbizarre/gh-ship/commit/410449afbf8c39bc4c2be03d319e762f0ccd4e31))
- Say that the staging sweep is scoped per release line - ([3962481](https://github.com/noirbizarre/gh-ship/commit/3962481931b69b31ce7a49a630347ce3f1fc37a3))
- Correct the claims that no longer match the code - ([c114165](https://github.com/noirbizarre/gh-ship/commit/c114165c45a735ff66ff8e67617f2de5fc609397))

### 🧪 Tests

- **detect** Stop the precedence tests reading CI's own environment - ([4b536fe](https://github.com/noirbizarre/gh-ship/commit/4b536fe81f6b2926ca9d741bb9481b2564650644))
- **init** Prove the commented hints survive being uncommented - ([049ead4](https://github.com/noirbizarre/gh-ship/commit/049ead4250958ea35410c3c89ec23f10c24db63d))
- Read the binary's output through one accessor - ([b716b66](https://github.com/noirbizarre/gh-ship/commit/b716b665d10249f626505e390f794056feb02e80))

### 🔧 CI

- **cliff** Force 0.x versionning until 1.0 - ([3d2c140](https://github.com/noirbizarre/gh-ship/commit/3d2c1402a5f7e21668b7a70576a5d7b7e0bcf8bb))
- **typos** Allow the near-miss proving nested key suggestions - ([5fd6fed](https://github.com/noirbizarre/gh-ship/commit/5fd6fed5f4af31e7cc2b8db41983bf91f2a24cdd))
- **typos** Allow the deliberate near-miss, fix the real typo - ([5375ad2](https://github.com/noirbizarre/gh-ship/commit/5375ad23b9c1c7edb571823c09915f0169f28cf8))
- Keep the mise pin out of mise's own namespace - ([ab9adf1](https://github.com/noirbizarre/gh-ship/commit/ab9adf1bda352d2ec75d2408333a901995b0464e))
- Stop repeating the mise pin, and say why msrv uses @master - ([9e9156b](https://github.com/noirbizarre/gh-ship/commit/9e9156b3f12ee2f741b318a5e8990d630bbbc5ea))

## [0.2.2](https://github.com/noirbizarre/gh-ship/compare/0.2.1..0.2.2) - 2026-08-03

### 🐛 Bug Fixes

- **release** Reuse an existing publish run instead of dispatching a new one - ([c375222](https://github.com/noirbizarre/gh-ship/commit/c375222ec8307725f0a68c1de8aec3a795626784))

## [0.2.1](https://github.com/noirbizarre/gh-ship/compare/0.2.0..0.2.1) - 2026-08-03

### 🐛 Bug Fixes

- **render** Stop the artifact payload closing its own HTML comment - ([2dadfeb](https://github.com/noirbizarre/gh-ship/commit/2dadfebe69a1efc7f7b76ed8dc1e1798c3828618))

### 🏗️ Build

- Harden the changelog config against delimiters and SHAs - ([8a2658a](https://github.com/noirbizarre/gh-ship/commit/8a2658ab371409c8b06dbaa731386008fdcd0d00))

### 🔧 CI

- **codecov** Wait for every matrix leg before judging coverage - ([80464eb](https://github.com/noirbizarre/gh-ship/commit/80464eb9a73471a06d7461b31c63cf89a35e425a))

## [0.2.0](https://github.com/noirbizarre/gh-ship/compare/0.1.0..0.2.0) - 2026-08-02

### 💫 Features

- **gh** Retry transient failures on read-only calls - ([93f547d](https://github.com/noirbizarre/gh-ship/commit/93f547d7bf4975abed0a90944206c33692e69567))
- **init** Use the shorter `$schema:` modeline - ([8774edf](https://github.com/noirbizarre/gh-ship/commit/8774edf3aa786119a06d511261f2f98b4cc4ab3c))

### 🐛 Bug Fixes

- **init** Resolve the picked prepare workflow instead of panicking - ([3f06f1b](https://github.com/noirbizarre/gh-ship/commit/3f06f1bc9e60e69b43f04cb128fc189009fe5e2a))
- **prepare** Skip when the published release is still the base tip - ([22e0b80](https://github.com/noirbizarre/gh-ship/commit/22e0b808989ba8e7dc749af2242208a572d4cad4))

### 🔨 Refactor

- **config** Reach settings through their sub-struct - ([5bb80b8](https://github.com/noirbizarre/gh-ship/commit/5bb80b826ef1660f992bdd3b9d8bef7b00d0e402))
- **context** Route every dispatch through one helper - ([fdec880](https://github.com/noirbizarre/gh-ship/commit/fdec8809ede5ebaf4bb9aaf7e914781e5c64bc7e))
- **errors** Enumerate the artifact and release failures - ([af68b78](https://github.com/noirbizarre/gh-ship/commit/af68b786220be095b3dafb35d2315153c2efd6a2))
- **logger** Route every user-facing line through the logger - ([a3834c6](https://github.com/noirbizarre/gh-ship/commit/a3834c6382a2ad81915e880daea0dbefa26e6143))
- **logger** Report the release identity from one place - ([bb27b00](https://github.com/noirbizarre/gh-ship/commit/bb27b001d9e1ea48fa8fffb25abc8d3c5a742a82))
- **run** Name the run timeout after the env var it reads - ([328bc3a](https://github.com/noirbizarre/gh-ship/commit/328bc3ad8c4fd0e75b0445aa2ebdfc00b47e18d4))
- **span** Name the span helpers after what they span - ([bc66a1d](https://github.com/noirbizarre/gh-ship/commit/bc66a1df73170badafb47256ca3409f99a5c3da9))
- Share the workflow label, the plural and the Path import - ([fc7bec9](https://github.com/noirbizarre/gh-ship/commit/fc7bec9fbaf54539cc482b659355fdc1dbbb048b))
- Single-source the duplicated defaults and PR state checks - ([51e6f2a](https://github.com/noirbizarre/gh-ship/commit/51e6f2a58034662d88be025a03767a4b4f6df573))

### 📚 Documentation

- **protocol** Make the artifact spec match what is enforced - ([8607027](https://github.com/noirbizarre/gh-ship/commit/860702710822e5865aacdc10b0117e76b9b44649))
- Settle on one product name, one emoji and one toolchain story - ([8586f50](https://github.com/noirbizarre/gh-ship/commit/8586f50a46e5774961f56ca06a5882e1e0a8ecc7))
- Correct the publish example, the prepare sequence and the tagline - ([f91c895](https://github.com/noirbizarre/gh-ship/commit/f91c89565be8010dd0a8ab2155e662a5be62e6ab))

### 🧪 Tests

- Cover the renderers the refactor introduced - ([6b9b02b](https://github.com/noirbizarre/gh-ship/commit/6b9b02be7a668d92de4bdbe52d1ba42538b39c52))
- Assert what the tests claim to assert - ([3e48330](https://github.com/noirbizarre/gh-ship/commit/3e48330ac818db0798819a98a1b789202605a51e))

### 🔧 CI

- **changelog** Keep the version heading out of the release notes - ([42346fa](https://github.com/noirbizarre/gh-ship/commit/42346faad366e793b79bbea7587e570b0d5368db))
- **github** Use Ship PAT when possible to avoid rate limiting - ([d388b2d](https://github.com/noirbizarre/gh-ship/commit/d388b2d507a0efcf6b8bed5175a87702463c3eb6))
- **release** Name the GitHub Release by version alone - ([52a8ae1](https://github.com/noirbizarre/gh-ship/commit/52a8ae1ca6dec7a339f8697af936770d153acec9))
- **ship** Run the published extension instead of building from source - ([74b4271](https://github.com/noirbizarre/gh-ship/commit/74b4271a60c87297c12a6a077f323e735b445f19))

## 0.1.0 - 2026-08-02

### 💫 Features

- **config** Publish a JSON Schema for .github/ship.yml - ([903ee23](https://github.com/noirbizarre/gh-ship/commit/903ee236c2bea0fe53422c534335fc2699c5b2b4))
- **ship** Release when the Release PR merges - ([6892cbd](https://github.com/noirbizarre/gh-ship/commit/6892cbdf660cb41f5927187ed72c5e2e84568e65))
- **validate** Check that the prepare workflow accepts dry_run - ([cbc1fbc](https://github.com/noirbizarre/gh-ship/commit/cbc1fbc386b36e2b4c69db7a17492416d03de8d2))
- Initial implementation of the GitHub Release Orchestrator - ([6963481](https://github.com/noirbizarre/gh-ship/commit/69634814a8921f423ac57859befd2d44ae626428))

### 🐛 Bug Fixes

- **ci** Repair prepare-release and the docs build, scope release env - ([cf77533](https://github.com/noirbizarre/gh-ship/commit/cf7753304d555bafc3a65857b6bb88d476bae1de))
- **gh** Stop sending --repo to gh api - ([dd7c215](https://github.com/noirbizarre/gh-ship/commit/dd7c2155102c9fd7cb78815b5fe3ac5f3fe422c6))
- **init** Give filesystem failures a code and help text - ([3ca350f](https://github.com/noirbizarre/gh-ship/commit/3ca350f31e0ff2d5e771b6d48c1413013f6c9e51))
- **prepare** Stage the release commit so the PR is never closed - ([4bcb0f2](https://github.com/noirbizarre/gh-ship/commit/4bcb0f2df2cd07e5d8e585492ce56b928c428a95))
- **prepare** Reset the release branch to base before dispatching - ([c118e3c](https://github.com/noirbizarre/gh-ship/commit/c118e3c8bcfd3a84c8a8ae6267653ac57cc22607))
- **release** Report progress while the publish workflow runs - ([8a414e2](https://github.com/noirbizarre/gh-ship/commit/8a414e270355fe8085423627f37f3e93e1271a93))
- **release** Diagnose a missing tag instead of panicking - ([d9bbb36](https://github.com/noirbizarre/gh-ship/commit/d9bbb36f7a11195cbe9d781139e41ea6ef1cc08c))
- **release** Apply make_latest from the artifact - ([a25bd14](https://github.com/noirbizarre/gh-ship/commit/a25bd14b35dd923371e06cf10568563c3df90d36))
- **release** Create the tag before the draft release - ([d35e1bb](https://github.com/noirbizarre/gh-ship/commit/d35e1bb99ff5d58c6c07927241c39d7eb0524c6f))
- **style** Colour the output in GitHub Actions - ([92ec441](https://github.com/noirbizarre/gh-ship/commit/92ec441cc2a6d393ff1471cadf18d0f5df159813))
- Identify workflows by slug, create missing PR labels, lint workflows - ([25d336f](https://github.com/noirbizarre/gh-ship/commit/25d336f4242333141eaba14f2e98159b1dc82b60))

### 🔨 Refactor

- **commands** Share helpers and drop dead code - ([88314bb](https://github.com/noirbizarre/gh-ship/commit/88314bb0db2098dde48b6d562b354daa4f9c7fa2))

### 📚 Documentation

- **architecture** Explain who creates the tag and the release - ([85b5961](https://github.com/noirbizarre/gh-ship/commit/85b59613129ad2dc64fe5546dafbbbece3d6cd84))
- **cli** Correct the prepare sequence and document the wait timeouts - ([8ff02dd](https://github.com/noirbizarre/gh-ship/commit/8ff02dd5d2ba3791a42771501c6e44f2265b3284))
- **config** Stop claiming the prepare workflow commits to the release branch - ([5f01893](https://github.com/noirbizarre/gh-ship/commit/5f018936febfc4ca4dad154096e6b187f6a7f461))
- **install** Document a single installation method - ([89c121a](https://github.com/noirbizarre/gh-ship/commit/89c121ade053528b9c10ca6c9069e8171f515bd9))
- **logo** Recolour to the two-colour palette and clean the SVGs - ([8782cc3](https://github.com/noirbizarre/gh-ship/commit/8782cc3cb8cf7ced6474941a2876c0764c85ab4a))
- **readme** Add logo and readme header - ([16bec6f](https://github.com/noirbizarre/gh-ship/commit/16bec6fb3633fc87d5c7f21269dddec19bf13747))
- **site** Show the logo and follow the system colour scheme - ([c354eb8](https://github.com/noirbizarre/gh-ship/commit/c354eb8e50f0516b91c5539e6cf0cc8d22d676cb))
- **token** Document the permissions SHIP_TOKEN needs - ([7a69fc2](https://github.com/noirbizarre/gh-ship/commit/7a69fc2293f6598d1d43cc020f785f9f9dd9a756))
- **workflows** Align the examples with what gh-ship actually generates - ([edc6846](https://github.com/noirbizarre/gh-ship/commit/edc6846a6a144bfe3a2e4b289d14b933e3891310))
- Fix the release description, the card icons and the product name - ([7285226](https://github.com/noirbizarre/gh-ship/commit/7285226c18bfee607d1b9b33169fc4362c6a1424))
- Correct sample output and module descriptions - ([583de82](https://github.com/noirbizarre/gh-ship/commit/583de828e74bd69b80ddd694b4aa5287abda0453))

### 🧪 Tests

- **config** Make the schema drift guard actually guard - ([4ca2906](https://github.com/noirbizarre/gh-ship/commit/4ca2906df84568ec08db11f77a624ecc67a75895))
- **gh** Stop mutating PATH to test a missing gh binary - ([a6e641b](https://github.com/noirbizarre/gh-ship/commit/a6e641bdf96f52bd00ae8ef07309063be3a100d3))
- **prepare** Cover the staging-branch sweep - ([485abf0](https://github.com/noirbizarre/gh-ship/commit/485abf07686e802dd1b37f4cc00ff7b3591e94f9))

### 🏗️ Build

- **changelog** Drop the redundant changelog normalisation - ([249e1c3](https://github.com/noirbizarre/gh-ship/commit/249e1c3675a2ff842da71a92cf20de4123b6d8e8))
- **changelog** Adopt the release-requests changelog format - ([c6f3056](https://github.com/noirbizarre/gh-ship/commit/c6f3056e40c8466c7d02cd839603d13ff353e531))
- **icons** Add a mise task to rasterize the icon - ([5458f60](https://github.com/noirbizarre/gh-ship/commit/5458f6091b921c86fe2043d46ee803af70809b90))
- **social** Generate the GitHub social preview from the logo - ([dbc493e](https://github.com/noirbizarre/gh-ship/commit/dbc493e0ba37a01764a602150ec3427c3739ba0b))
- Tag releases without a `v` prefix - ([9cda6e5](https://github.com/noirbizarre/gh-ship/commit/9cda6e5227a2116be7df6515a24bba2eb6d8685e))
- Track mise.toml and mise.lock, and install CI tools from them - ([cc8a2b0](https://github.com/noirbizarre/gh-ship/commit/cc8a2b04c3e7ced2c43e06d29dd73d5d9d2e0512))

### 🔧 CI

- **changelog** Fix first release version (no diff url) in cliff template - ([6cf8489](https://github.com/noirbizarre/gh-ship/commit/6cf8489ffc0c2f7e901dafc6b4325bd22749c3fd))
- **codecov** Add codecov config - ([a9e64e9](https://github.com/noirbizarre/gh-ship/commit/a9e64e92eded11d78aa76daef9bf9f2381a3e296))
- **lint** Install shellcheck and stop generated files from failing lint - ([9497fe9](https://github.com/noirbizarre/gh-ship/commit/9497fe9c054751a005cd95c06735c9039a64e709))
- **release** Stop publishing to crates.io - ([8ddc292](https://github.com/noirbizarre/gh-ship/commit/8ddc29298744035b2c9e73495f47050492631e8a))
- **release** Add the Ship workflow to prepare releases on every push - ([37a630e](https://github.com/noirbizarre/gh-ship/commit/37a630eaf1415c9197e3b6909459929648486d9f))
- **release** Fix `release` environment deployment - ([d275b1d](https://github.com/noirbizarre/gh-ship/commit/d275b1d0ec85835e589b84fe3b00bc438065c05c))

## ❤️ New Contributors

* @noirbizarre made their first contribution in [#4](https://github.com/noirbizarre/gh-ship/pull/4)
