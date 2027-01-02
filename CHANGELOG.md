# Changelog

## [0.47.0](https://github.com/orcher-io/protos/compare/v0.46.0...v0.47.0) (2027-01-02)


### Features

* carry the error type of a failed actor operation or update ([#143](https://github.com/orcher-io/protos/issues/143)) ([be36be6](https://github.com/orcher-io/protos/commit/be36be654de4f880148c744667ab6a6aec21eadf))
* **client:** give a failed update and a failed actor operation their own error codes ([#142](https://github.com/orcher-io/protos/issues/142)) ([576432e](https://github.com/orcher-io/protos/commit/576432e22907dde775131985afcd193a86137f27))
* **host:** let SDKs renew the API key from a file or a function ([#147](https://github.com/orcher-io/protos/issues/147)) ([28d5487](https://github.com/orcher-io/protos/commit/28d548706713e493ee59d314d31d672d68dd241b))
* warn about an actor name two services serve differently ([#145](https://github.com/orcher-io/protos/issues/145)) ([28104ce](https://github.com/orcher-io/protos/commit/28104cebab1730152286d36996e9fd8ecea65aec))

## [0.46.0](https://github.com/orcher-io/protos/compare/v0.45.0...v0.46.0) (2027-01-01)


### Features

* add DescribeTaskQueue, to tell who polls a task queue ([#138](https://github.com/orcher-io/protos/issues/138)) ([00c5325](https://github.com/orcher-io/protos/commit/00c5325d8ad445664688e7a076fe20340f715c02))
* **host:** let a connection turn off the check of a started workflow's queue ([#140](https://github.com/orcher-io/protos/issues/140)) ([6906818](https://github.com/orcher-io/protos/commit/69068186503ca70ea91bddad437796c8ada2bf0f))

## [0.45.0](https://github.com/orcher-io/protos/compare/v0.44.0...v0.45.0) (2026-12-31)


### Features

* **client:** let an update name its own id ([#136](https://github.com/orcher-io/protos/issues/136)) ([b2feb78](https://github.com/orcher-io/protos/commit/b2feb7878b6ffb6b832687683324b7be142fc4e1))
* **host:** add WireMetrics, a copy of what a worker's calls to the engine did ([#134](https://github.com/orcher-io/protos/issues/134)) ([f4cb330](https://github.com/orcher-io/protos/commit/f4cb33016a3e3984eab5b6a6b069cbd71dca88cb))

## [0.44.0](https://github.com/orcher-io/protos/compare/v0.43.0...v0.44.0) (2026-12-29)


### Features

* **actor:** let a worker name its heartbeat interval when it registers ([#132](https://github.com/orcher-io/protos/issues/132)) ([abba257](https://github.com/orcher-io/protos/commit/abba2575baccb0659a8a0b89cb9fdb679671be11))

## [0.43.0](https://github.com/orcher-io/protos/compare/v0.42.0...v0.43.0) (2026-12-27)


### Features

* **execution:** ask which runs are no longer open ([#131](https://github.com/orcher-io/protos/issues/131)) ([2397861](https://github.com/orcher-io/protos/commit/23978617e6c2631923d5ccf1cbb74a3036894d2c))
* **execution:** give each sent event its step id ([#128](https://github.com/orcher-io/protos/issues/128)) ([b38bf58](https://github.com/orcher-io/protos/commit/b38bf58d95d7f0cc118b37ab56f5e97595253db6))

## [0.42.0](https://github.com/orcher-io/protos/compare/v0.41.0...v0.42.0) (2026-12-25)


### Features

* **execution:** read an activation's journal in parts ([#124](https://github.com/orcher-io/protos/issues/124)) ([064b28e](https://github.com/orcher-io/protos/commit/064b28ec889feb099bec45b48fb6540827032969))
* **host:** describe what replaying a recorded history found ([#126](https://github.com/orcher-io/protos/issues/126)) ([13e082a](https://github.com/orcher-io/protos/commit/13e082ae89bcdfd9bac76d210c512671fb1d9ba6))

## [0.41.0](https://github.com/orcher-io/protos/compare/v0.40.0...v0.41.0) (2026-12-25)


### Features

* **host:** let a host refuse payloads that are not encrypted ([#123](https://github.com/orcher-io/protos/issues/123)) ([43814a9](https://github.com/orcher-io/protos/commit/43814a989ea5f74036f4eeec6552e29265c71b98))
* mark the parts of the API outside the stability promise ([#122](https://github.com/orcher-io/protos/issues/122)) ([d822f43](https://github.com/orcher-io/protos/commit/d822f43fbc7ee8d9abc87bc528b026d11a34c594))
* **namespace:** merge namespace settings by key ([#120](https://github.com/orcher-io/protos/issues/120)) ([4f40877](https://github.com/orcher-io/protos/commit/4f40877233663cb2971af517a52a529506a46b04))

## [0.40.0](https://github.com/orcher-io/protos/compare/v0.39.0...v0.40.0) (2026-12-25)


### Features

* **host:** add LogRecord and a payload opening budget for the language SDKs ([#118](https://github.com/orcher-io/protos/issues/118)) ([0ee25dc](https://github.com/orcher-io/protos/commit/0ee25dc01fe207f3ea2488801e7f872aa1f728ea))

## [0.39.0](https://github.com/orcher-io/protos/compare/v0.38.0...v0.39.0) (2026-12-25)


### Features

* **namespace:** add an optional retention_days that applies when set ([#116](https://github.com/orcher-io/protos/issues/116)) ([fcf31f5](https://github.com/orcher-io/protos/commit/fcf31f5b1a44e9632665f50e4115adef1a036455))

## [0.38.0](https://github.com/orcher-io/protos/compare/v0.37.0...v0.38.0) (2026-12-25)


### Features

* **client:** add reset, pending and unknown run statuses ([#113](https://github.com/orcher-io/protos/issues/113)) ([20a658a](https://github.com/orcher-io/protos/commit/20a658ab11439d92f97a362375bdc2efd4b40596))
* **worker:** name the worker instance on completions and the work a resumed session holds ([#115](https://github.com/orcher-io/protos/issues/115)) ([3e1f2bf](https://github.com/orcher-io/protos/commit/3e1f2bf55398ccc3433a376aa7744cd782a57c35))

## [0.37.0](https://github.com/orcher-io/protos/compare/v0.36.0...v0.37.0) (2026-12-23)


### Features

* **actor:** name the namespace on every actor request ([#109](https://github.com/orcher-io/protos/issues/109)) ([0a17b75](https://github.com/orcher-io/protos/commit/0a17b751c0c75906319f12b51b526e7684b39965))

## [0.36.0](https://github.com/orcher-io/protos/compare/v0.35.0...v0.36.0) (2026-12-23)


### Features

* **actor:** add DeregisterHandlers and a registration id on actor polls ([#107](https://github.com/orcher-io/protos/issues/107)) ([b9b866c](https://github.com/orcher-io/protos/commit/b9b866c08ccd673f2dab040fc20c795c9369c2ee))

## [0.35.0](https://github.com/orcher-io/protos/compare/v0.34.0...v0.35.0) (2026-12-22)


### Features

* **host:** add host and connect options and actor state messages ([#104](https://github.com/orcher-io/protos/issues/104)) ([31fac85](https://github.com/orcher-io/protos/commit/31fac8517241596103a21270b5c104903d5e0a39))

## [0.34.0](https://github.com/orcher-io/protos/compare/v0.33.0...v0.34.0) (2026-12-22)


### Features

* add WorkerSession, a stream transport that pushes work against worker credits ([#102](https://github.com/orcher-io/protos/issues/102)) ([b9f3aaa](https://github.com/orcher-io/protos/commit/b9f3aaa6d862a6fa7e33a1082dd335fc3c7a104a))

## [0.33.0](https://github.com/orcher-io/protos/compare/v0.32.0...v0.33.0) (2026-12-22)


### Features

* move open runs to the current release when its code replays them ([#100](https://github.com/orcher-io/protos/issues/100)) ([102f223](https://github.com/orcher-io/protos/commit/102f223465acc84e1915f9bf5f0bc8fdd438ef39))

## [0.32.0](https://github.com/orcher-io/protos/compare/v0.31.0...v0.32.0) (2026-12-22)


### Features

* give a task's cost a currency (TaskUsage.cost_micros, currency) ([#97](https://github.com/orcher-io/protos/issues/97)) ([2e1d7f0](https://github.com/orcher-io/protos/commit/2e1d7f024404eed118bdb3a2dcae28afd03f6ef3))
* let a language write and read streams through sdk-core ([#98](https://github.com/orcher-io/protos/issues/98)) ([09c71d6](https://github.com/orcher-io/protos/commit/09c71d6f9193eac6ac47a71dc60e2adef5336382))

## [0.31.0](https://github.com/orcher-io/protos/compare/v0.30.0...v0.31.0) (2026-12-21)


### Features

* let a task report what it used (TaskUsage) on completion and failure ([#95](https://github.com/orcher-io/protos/issues/95)) ([78c03a5](https://github.com/orcher-io/protos/commit/78c03a5644c27b40afc63e0ca3a5a41b1e8f4725))

## [0.30.0](https://github.com/orcher-io/protos/compare/v0.29.0...v0.30.0) (2026-12-21)


### Features

* carry a task's rate limit through the worker host and kernel ([#92](https://github.com/orcher-io/protos/issues/92)) ([68343f9](https://github.com/orcher-io/protos/commit/68343f90941fea6b05ff734fc5275c0dee042558))
* streams for actor instances (ActorWriter, ReadActorStream) ([#93](https://github.com/orcher-io/protos/issues/93)) ([8928e62](https://github.com/orcher-io/protos/commit/8928e62d9e54e6598d8b6e106539ba51cd46a701))

## [0.29.0](https://github.com/orcher-io/protos/compare/v0.28.0...v0.29.0) (2026-12-21)


### Features

* durable run streams: tasks append chunks, clients read from an offset ([#85](https://github.com/orcher-io/protos/issues/85)) ([7aaf677](https://github.com/orcher-io/protos/commit/7aaf6777d1e075a2985b668e45a027f5ea2ce5c2))
* let a poll say the worker renews its claims ([#91](https://github.com/orcher-io/protos/issues/91)) ([de5799c](https://github.com/orcher-io/protos/commit/de5799c845da137afdbc7c6bf2f5038ee5c82dfb)), closes [#90](https://github.com/orcher-io/protos/issues/90)
* let a task count against a rate limit, report what it used, and report a provider's refusal ([#89](https://github.com/orcher-io/protos/issues/89)) ([9301415](https://github.com/orcher-io/protos/commit/9301415441cdda67d4432f73463d8126ebad6a70))
* PayloadService for payloads stored outside the journal ([#87](https://github.com/orcher-io/protos/issues/87)) ([cf9b41c](https://github.com/orcher-io/protos/commit/cf9b41c359f1af07d3b0a7ffdb994e10b68a5541))

## [0.28.0](https://github.com/orcher-io/protos/compare/v0.27.0...v0.28.0) (2026-12-21)


### Features

* let a held-only poll also take runs whose journal is still short ([#84](https://github.com/orcher-io/protos/issues/84)) ([ee92ebd](https://github.com/orcher-io/protos/commit/ee92ebd8330df3cdaf8a689235bda03af119dd7d))
* let a worker with every live-run place taken poll only for the runs it holds ([#82](https://github.com/orcher-io/protos/issues/82)) ([d0f625d](https://github.com/orcher-io/protos/commit/d0f625da02d39c4387c31b17bf1c6043280577ee))

## [0.27.0](https://github.com/orcher-io/protos/compare/v0.26.0...v0.27.0) (2026-12-20)


### Features

* a fairness key and weight on workflow starts and child workflows ([#80](https://github.com/orcher-io/protos/issues/80)) ([85634b0](https://github.com/orcher-io/protos/commit/85634b08b30e5b71bbb23c23332e3d4613c30705))

## [0.26.0](https://github.com/orcher-io/protos/compare/v0.25.0...v0.26.0) (2026-12-20)


### Features

* carry a worker's refusal of an activation, and show it on the run ([#76](https://github.com/orcher-io/protos/issues/76)) ([6b02c42](https://github.com/orcher-io/protos/commit/6b02c4265b0989a5499ed5c04bbdb4d31006bf4d))
* let the kernel decide which live runs an SDK holds ([#77](https://github.com/orcher-io/protos/issues/77)) ([5c89fee](https://github.com/orcher-io/protos/commit/5c89fee4cd19cd37ea811f2017c9da2428d3f88d))
* priority on workflow starts, child workflows and actor operations ([#79](https://github.com/orcher-io/protos/issues/79)) ([969943a](https://github.com/orcher-io/protos/commit/969943aa1ef032c30f8fb4b60048af5e370041ce))

## [0.25.0](https://github.com/orcher-io/protos/compare/v0.24.0...v0.25.0) (2026-12-20)


### Features

* let a service offer task slots for eager tasks on a workflow completion ([#74](https://github.com/orcher-io/protos/issues/74)) ([2bb3211](https://github.com/orcher-io/protos/commit/2bb32119b379df0a6fc8ff91c15f63c1ae17e811))

## [0.24.0](https://github.com/orcher-io/protos/compare/v0.23.0...v0.24.0) (2026-12-19)


### Features

* verify activations and replay verdicts for release checks ([#72](https://github.com/orcher-io/protos/issues/72)) ([059e9d8](https://github.com/orcher-io/protos/commit/059e9d869769af231b679f0438cf9c1ee5956468))

## [0.23.0](https://github.com/orcher-io/protos/compare/v0.22.0...v0.23.0) (2026-12-19)


### Features

* continuations for runs an SDK keeps live between activations ([#70](https://github.com/orcher-io/protos/issues/70)) ([b1b24af](https://github.com/orcher-io/protos/commit/b1b24aff21e596eb368ddd04e1052906f0306865))

## [0.22.0](https://github.com/orcher-io/protos/compare/v0.21.0...v0.22.0) (2026-12-19)


### Features

* patch markers: a Patch command, the run's recorded patches and steps, and a journal entry ([#68](https://github.com/orcher-io/protos/issues/68)) ([361dbf4](https://github.com/orcher-io/protos/commit/361dbf490b9c8248838031968d6413ca7fe385d7))

## [0.21.0](https://github.com/orcher-io/protos/compare/v0.20.0...v0.21.0) (2026-12-19)


### Features

* add a read-only query for a run's replay activation ([#66](https://github.com/orcher-io/protos/issues/66)) ([2c8a9a3](https://github.com/orcher-io/protos/commit/2c8a9a300c2665a6cc2b967514a2f9fdefa4653a))

## [0.20.0](https://github.com/orcher-io/protos/compare/v0.19.0...v0.20.0) (2026-12-19)


### Features

* carry a task's priority from its schedule command to its poll ([#64](https://github.com/orcher-io/protos/issues/64)) ([425a3d3](https://github.com/orcher-io/protos/commit/425a3d3afe6e80a4ee15ea7820c08871a476dab8))

## [0.19.0](https://github.com/orcher-io/protos/compare/v0.18.0...v0.19.0) (2026-12-18)


### Features

* let a checkpoint carry the step results an activation has finished ([#62](https://github.com/orcher-io/protos/issues/62)) ([02429c2](https://github.com/orcher-io/protos/commit/02429c28d3c679bc93b56ccdb56385bd36c17ee8))

## [0.18.0](https://github.com/orcher-io/protos/compare/v0.17.0...v0.18.0) (2026-12-16)


### Features

* name the operation making an actor state write ([#60](https://github.com/orcher-io/protos/issues/60)) ([f93f5bc](https://github.com/orcher-io/protos/commit/f93f5bc414a18ed9aa7e36eb453417188b366819))

## [0.17.0](https://github.com/orcher-io/protos/compare/v0.16.0...v0.17.0) (2026-12-07)


### ⚠ BREAKING CHANGES

* ExecutionService gains a method, which every server implementation must provide.

### Features

* let a worker renew the claim on an activation it is still running ([#54](https://github.com/orcher-io/protos/issues/54)) ([31b3391](https://github.com/orcher-io/protos/commit/31b33912916f13cb5f55e8ea6ed899f8eb2d5e01))

## [0.16.0](https://github.com/orcher-io/protos/compare/v0.15.0...v0.16.0) (2026-11-16)


### Features

* name a polled run by the workflow id clients know it by ([#51](https://github.com/orcher-io/protos/issues/51)) ([ed8e586](https://github.com/orcher-io/protos/commit/ed8e5862f312ba42f63297a175cfa48926e43eec))

## [0.15.0](https://github.com/orcher-io/protos/compare/v0.14.0...v0.15.0) (2026-10-31)


### Features

* activations that carry only a run's new journal entries ([#46](https://github.com/orcher-io/protos/issues/46)) ([468186a](https://github.com/orcher-io/protos/commit/468186a033bf70d21b0702b439f7d481497e5389))

## [0.14.0](https://github.com/orcher-io/protos/compare/v0.13.0...v0.14.0) (2026-10-24)


### Features

* carry a run's step-id scheme and history lineage between engine and worker ([#44](https://github.com/orcher-io/protos/issues/44)) ([c7c9a67](https://github.com/orcher-io/protos/commit/c7c9a676f1e4870dffb78929150343ac5d0ca287))

## [0.13.0](https://github.com/orcher-io/protos/compare/v0.12.0...v0.13.0) (2026-10-24)


### Features

* add the client protocol ([#42](https://github.com/orcher-io/protos/issues/42)) ([daa3e72](https://github.com/orcher-io/protos/commit/daa3e7209a14bfde6c8326b7586e4339f41f7024))

## [0.12.0](https://github.com/orcher-io/protos/compare/v0.11.0...v0.12.0) (2026-10-21)


### ⚠ BREAKING CHANGES

* ExecutionService gains a method, which every server implementation must provide.

### Features

* send several running tasks' heartbeats in one call ([#40](https://github.com/orcher-io/protos/issues/40)) ([c3bf64a](https://github.com/orcher-io/protos/commit/c3bf64a8eb4339adf8cae4b7f56ef1c9776d629c))

## [0.11.0](https://github.com/orcher-io/protos/compare/v0.10.0...v0.11.0) (2026-10-20)


### ⚠ BREAKING CHANGES

* ExecutionService gains two methods, which every server implementation must provide.

### Features

* poll for several activations or tasks at once ([#38](https://github.com/orcher-io/protos/issues/38)) ([28f49fe](https://github.com/orcher-io/protos/commit/28f49fe60a3032971f2df6621f86139740aed795))

## [0.10.0](https://github.com/orcher-io/protos/compare/v0.9.0...v0.10.0) (2026-10-19)


### Features

* let a workflow failure carry the calls made before it ([#35](https://github.com/orcher-io/protos/issues/35)) ([6b42c29](https://github.com/orcher-io/protos/commit/6b42c29e1f209f0db88bb8b7d091dbc9dcf44d04))

## [0.9.0](https://github.com/orcher-io/protos/compare/v0.8.0...v0.9.0) (2026-10-15)


### Features

* carry a fresh run's retry policy in the kernel protocol ([#33](https://github.com/orcher-io/protos/issues/33)) ([ced87fd](https://github.com/orcher-io/protos/commit/ced87fd82ac93020e68021f31d1ed8012a043899))

## [0.8.0](https://github.com/orcher-io/protos/compare/v0.7.0...v0.8.0) (2026-10-15)


### ⚠ BREAKING CHANGES

* Resolution gains a field, so Rust code building it with a struct literal that names every field must add it.

### Features

* carry each resolution's place in the run's order ([#31](https://github.com/orcher-io/protos/issues/31)) ([0f23809](https://github.com/orcher-io/protos/commit/0f238092b172115fa1eb6b7e6d52352ffc580b73))

## [0.7.0](https://github.com/orcher-io/protos/compare/v0.6.0...v0.7.0) (2026-10-14)


### ⚠ BREAKING CHANGES

* RestartFresh gains a field, so Rust code building it with a struct literal that names every field must add it.

### Features

* carry a restart's execution timeout in the kernel protocol ([#27](https://github.com/orcher-io/protos/issues/27)) ([d041e25](https://github.com/orcher-io/protos/commit/d041e25153014f525488b9df711ebd5c7a3e5dc0))

## [0.6.0](https://github.com/orcher-io/protos/compare/v0.5.0...v0.6.0) (2026-10-13)


### ⚠ BREAKING CHANGES

* Resolution.what gains a variant, so a Rust match over it that lists every variant must handle ChildStarted.

### Features

* add a ChildStarted resolution to the kernel protocol ([#25](https://github.com/orcher-io/protos/issues/25)) ([b9a7c7f](https://github.com/orcher-io/protos/commit/b9a7c7f2b177759e5f82d073692fa2ec45affcb2))

## [0.5.0](https://github.com/orcher-io/protos/compare/v0.4.0...v0.5.0) (2026-10-13)


### Features

* carry a legacy run's step id on each command ([#21](https://github.com/orcher-io/protos/issues/21)) ([6a0744f](https://github.com/orcher-io/protos/commit/6a0744f6349ce75b0ae7695d98950188c72d54d0))

## [0.4.0](https://github.com/orcher-io/protos/compare/v0.3.0...v0.4.0) (2026-10-12)


### Features

* add the host protocol messages (orcher.host.v1) ([#18](https://github.com/orcher-io/protos/issues/18)) ([cf9c85c](https://github.com/orcher-io/protos/commit/cf9c85c012d6b358f44d0f6bd499e876eee998d1))
* list supported step-id schemes and carry the history lineage ([#19](https://github.com/orcher-io/protos/issues/19)) ([95ab651](https://github.com/orcher-io/protos/commit/95ab651c40d6df4dfb6b434c4ddd6b3962583b33)), closes [#17](https://github.com/orcher-io/protos/issues/17)

## [0.3.0](https://github.com/orcher-io/protos/compare/v0.2.0...v0.3.0) (2026-10-11)


### Features

* add the kernel protocol messages (orcher.kernel.v1) ([#15](https://github.com/orcher-io/protos/issues/15)) ([e789fa0](https://github.com/orcher-io/protos/commit/e789fa0adf8e5354d0842055165a4e691e0f3a2d)), closes [#14](https://github.com/orcher-io/protos/issues/14)

## [0.2.0](https://github.com/orcher-io/protos/compare/v0.1.3...v0.2.0) (2026-10-08)


### Bug Fixes

* release added fields as a minor version, starting with 0.2.0 ([#10](https://github.com/orcher-io/protos/issues/10)) ([9e04b4f](https://github.com/orcher-io/protos/commit/9e04b4f0682e9b57f2af743c648a26c10ea8e5fe))

## [0.1.3](https://github.com/orcher-io/protos/compare/v0.1.2...v0.1.3) (2026-10-08)


### Features

* report the worker protocol version on workflow completion and failure ([#8](https://github.com/orcher-io/protos/issues/8)) ([6064cb5](https://github.com/orcher-io/protos/commit/6064cb532074fb04af999f3d3c5ec72633cf9887))

## [0.1.2](https://github.com/orcher-io/protos/compare/v0.1.1...v0.1.2) (2026-10-08)


### Features

* add a cleanup limit to cancellation and a worker protocol version ([#6](https://github.com/orcher-io/protos/issues/6)) ([83feb6b](https://github.com/orcher-io/protos/commit/83feb6bf307c9e1c16563db3a2670e52d9c2bd55))

## [0.1.1](https://github.com/orcher-io/protos/compare/v0.1.0...v0.1.1) (2026-10-04)


### Bug Fixes

* show the README banner on the package registries ([#3](https://github.com/orcher-io/protos/issues/3)) ([4df4525](https://github.com/orcher-io/protos/commit/4df4525e03d2904aaa5791ceecf051a8da9d9a58))

## Changelog
