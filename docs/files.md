# Specialist inventory and review probes

Each row links a method and worked example to a concrete decision or edge case. This is an editorial screening of scope, examples and verification criteria. Unchanged entries are retained pending deeper domain testing. These prompts are review targets, not passing test results or independent technical certifications. Six expanded guides have executable decision models in [tests/decisions.rs](../tests/decisions.rs). The CLI entry covers a previously missing subprocess boundary.

The [master](../SKILL.md) controls selection. The [registry](../src/registry.rs) reads [catalog.json](../catalog.json). Use `ei registry stats` for domain totals and `git ls-files` for a complete checkout manifest.

| Specialist | Worked example | Decision to verify |
| --- | --- | --- |
| [agents-context-management](../skills/agents-context-management/SKILL.md) | [Guide](../skills/agents-context-management/references/guide.md) | Resume after another writer applied only the first migration. Reconfirm the schema before replay. |
| [agents-delegation](../skills/agents-delegation/SKILL.md) | [Guide](../skills/agents-delegation/references/guide.md) | Two independently valid client patches can still overwrite one generated file. Regenerate once after integration. |
| [agents-evaluation](../skills/agents-evaluation/SKILL.md) | [Guide](../skills/agents-evaluation/references/guide.md) | Compare short-task regressions within pairs. Aggregate wins can hide repeated failures in one class. |
| [agents-orchestration](../skills/agents-orchestration/SKILL.md) | [Guide](../skills/agents-orchestration/references/guide.md) | A generator exits zero with stale output. Verify contents before scheduling downstream compilation. |
| [agents-recovery](../skills/agents-recovery/SKILL.md) | [Guide](../skills/agents-recovery/references/guide.md) | An accepted job loses its reply. Reconcile operation identity before another submission. |
| [agents-tool-selection](../skills/agents-tool-selection/SKILL.md) | [Guide](../skills/agents-tool-selection/references/guide.md) | A release label exists in two remotes. Check the intended repository and actual postcondition. |
| [ai-evaluation](../skills/ai-evaluation/SKILL.md) | [Guide](../skills/ai-evaluation/references/guide.md) | Keep repeated customer records on one side of the split. Delay scoring until labels mature. |
| [ai-inference](../skills/ai-inference/SKILL.md) | [Guide](../skills/ai-inference/references/guide.md) | A single long document exhausts batch memory. Measure cancellation cleanup and tail latency together. |
| [architecture-decisions](../skills/architecture-decisions/SKILL.md) | [Guide](../skills/architecture-decisions/references/guide.md) | Separate invoicing only with measured ownership or load pressure. Include cross-boundary failure cost. |
| [architecture-evolution](../skills/architecture-evolution/SKILL.md) | [Guide](../skills/architecture-evolution/references/guide.md) | A delayed backfill overwrites newer search results. Exercise version precedence during rollback. |
| [architecture-modeling](../skills/architecture-modeling/SKILL.md) | [Guide](../skills/architecture-modeling/references/guide.md) | A returned rental can still owe money. Model the two states independently. |
| [backend-caching](../skills/backend-caching/SKILL.md) | [Guide](../skills/backend-caching/references/guide.md) | A delayed fill follows invalidation. Compare generation before installing the value. |
| [backend-capacity](../skills/backend-capacity/SKILL.md) | [Guide](../skills/backend-capacity/references/guide.md) | Simulate one tenant consuming all report slots. Measure rejection distribution as well as throughput. |
| [backend-http](../skills/backend-http/SKILL.md) | [Guide](../skills/backend-http/references/guide.md) | Two clients submit edits against one revision. Verify the second cannot silently win. |
| [data-migrations](../skills/data-migrations/SKILL.md) | [Guide](../skills/data-migrations/references/guide.md) | Ambiguous personal names cannot be safely split. Preserve the original representation. |
| [data-pipelines](../skills/data-pipelines/SKILL.md) | [Guide](../skills/data-pipelines/references/guide.md) | Changed in 1.1.0. A superseded publication needs ledger history and digest comparison. |
| [data-queries](../skills/data-queries/SKILL.md) | [Guide](../skills/data-queries/references/guide.md) | Equal timestamps straddle a page. Add a deterministic tie breaker and compare the complete sequence. |
| [data-transactions](../skills/data-transactions/SKILL.md) | [Guide](../skills/data-transactions/references/guide.md) | One remaining seat and two independent connections. Verify exactly one successful reservation. |
| [debugging-memory](../skills/debugging-memory/SKILL.md) | [Guide](../skills/debugging-memory/references/guide.md) | Repeat gallery visits through idle periods. Distinguish a bounded cache from live retained references. |
| [debugging-races](../skills/debugging-races/SKILL.md) | [Guide](../skills/debugging-races/references/guide.md) | Completion arrives after a recycled row has a new identity. Guard the update against reuse. |
| [debugging-root-cause](../skills/debugging-root-cause/SKILL.md) | [Guide](../skills/debugging-root-cause/references/guide.md) | Retry after uncertain commit doubles totals. Find the first event whose effect repeats. |
| [design-accessibility](../skills/design-accessibility/SKILL.md) | [Guide](../skills/design-accessibility/references/guide.md) | Deleting the opener removes the focus target. Inspect fallback focus with keyboard navigation. |
| [design-figma](../skills/design-figma/SKILL.md) | [Guide](../skills/design-figma/references/guide.md) | An invoice row must handle long localized currency text. Compare the matching font before measuring spacing. |
| [design-forms](../skills/design-forms/SKILL.md) | [Guide](../skills/design-forms/references/guide.md) | A stale availability result arrives after submission. Test both client cancellation and server rejection. |
| [design-motion](../skills/design-motion/SKILL.md) | [Guide](../skills/design-motion/references/guide.md) | An opposite gesture interrupts the sheet. Measure velocity continuity and reduced motion behavior. |
| [design-responsive](../skills/design-responsive/SKILL.md) | [Guide](../skills/design-responsive/references/guide.md) | Container width changes independently of viewport. Sweep adjacent widths. |
| [design-system](../skills/design-system/SKILL.md) | [Guide](../skills/design-system/references/guide.md) | Consolidating destructive actions can lose pending state. Compare keyboard behavior in both themes. |
| [design-typography](../skills/design-typography/SKILL.md) | [Guide](../skills/design-typography/references/guide.md) | Large type rounds away a distinguishing digit. Preserve the value under zoom. |
| [design-usability](../skills/design-usability/SKILL.md) | [Guide](../skills/design-usability/references/guide.md) | Export abandonment may reflect delay or discoverability. Instrument the decision point. |
| [distributed-consistency](../skills/distributed-consistency/SKILL.md) | [Guide](../skills/distributed-consistency/references/guide.md) | Profile writes reach one replica first. Define the read guarantee across failover. |
| [distributed-delivery](../skills/distributed-delivery/SKILL.md) | [Guide](../skills/distributed-delivery/references/guide.md) | A paused shipper resumes after lease expiry. Receiver identity must survive both attempts. |
| [frontend-async-state](../skills/frontend-async-state/SKILL.md) | [Guide](../skills/frontend-async-state/references/guide.md) | An old failed save rolls back newer edits. Reject stale failure paths too. |
| [frontend-hydration](../skills/frontend-hydration/SKILL.md) | [Guide](../skills/frontend-hydration/references/guide.md) | A time zone differs across server and browser. Inspect first render before applying corrections. |
| [frontend-internationalization](../skills/frontend-internationalization/SKILL.md) | [Guide](../skills/frontend-internationalization/references/guide.md) | A date-only value crosses a time zone. Preserve its calendar semantics. |
| [frontend-web-performance](../skills/frontend-web-performance/SKILL.md) | [Guide](../skills/frontend-web-performance/references/guide.md) | A smaller hero image arrives earlier but paints late. Measure render delay. |
| [game-ai](../skills/game-ai/SKILL.md) | [Guide](../skills/game-ai/references/guide.md) | Equal cover scores oscillate. Test stable tie resolution under replay. |
| [game-animation](../skills/game-animation/SKILL.md) | [Guide](../skills/game-animation/references/guide.md) | Blending reduces joint discontinuity while feet slide. Measure world-space foot displacement. |
| [game-assets](../skills/game-assets/SKILL.md) | [Guide](../skills/game-assets/references/guide.md) | Mirroring changes tangent handedness. Reimport from an empty cache before visual comparison. |
| [game-cpp-lifetime](../skills/game-cpp-lifetime/SKILL.md) | [Guide](../skills/game-cpp-lifetime/references/guide.md) | A borrowed transform outlives its actor. Exercise slot reuse with deferred rendering. |
| [game-directx](../skills/game-directx/SKILL.md) | [Guide](../skills/game-directx/references/guide.md) | An upload ring wraps while work remains in flight. Check the completing fence. |
| [game-engine-loop](../skills/game-engine-loop/SKILL.md) | [Guide](../skills/game-engine-loop/references/guide.md) | A hitch creates multiple simulation ticks. Consume edge input exactly once. |
| [game-frame-pacing](../skills/game-frame-pacing/SKILL.md) | [Guide](../skills/game-frame-pacing/references/guide.md) | Averages hide cold pipeline stalls. Count missing draws alongside display intervals. |
| [game-gameplay](../skills/game-gameplay/SKILL.md) | [Guide](../skills/game-gameplay/references/guide.md) | Interruption and healing occur on one tick. Fix deterministic event precedence. |
| [game-networking](../skills/game-networking/SKILL.md) | [Guide](../skills/game-networking/references/guide.md) | Reconciliation replays a jump. Deduplicate effects separately from simulation. |
| [game-opengl](../skills/game-opengl/SKILL.md) | [Guide](../skills/game-opengl/references/guide.md) | A thumbnail pass leaks state. Reverse pass order and compare outputs. |
| [game-physics](../skills/game-physics/SKILL.md) | [Guide](../skills/game-physics/references/guide.md) | A fast projectile traverses a thin obstacle between ticks. Test swept contact. |
| [game-rendering](../skills/game-rendering/SKILL.md) | [Guide](../skills/game-rendering/references/guide.md) | First approach misses a bridge. Verify object submission before inspecting shading. |
| [game-rust-ecs](../skills/game-rust-ecs/SKILL.md) | [Guide](../skills/game-rust-ecs/references/guide.md) | Parallel systems select the same target. Replay with changed entity insertion order. |
| [game-shaders](../skills/game-shaders/SKILL.md) | [Guide](../skills/game-shaders/references/guide.md) | Every second instance has wrong tint. Compare actual offsets and strides. |
| [game-streaming](../skills/game-streaming/SKILL.md) | [Guide](../skills/game-streaming/references/guide.md) | Traversal reverses under memory pressure. Reject obsolete residency requests. |
| [game-vulkan](../skills/game-vulkan/SKILL.md) | [Guide](../skills/game-vulkan/references/guide.md) | A present wait can outlive submit completion. Check semaphore reuse against presentation. |
| [mobile-android-state](../skills/mobile-android-state/SKILL.md) | [Guide](../skills/mobile-android-state/references/guide.md) | Rotation retains state while process death does not. Verify process identity. |
| [mobile-compose](../skills/mobile-compose/SKILL.md) | [Guide](../skills/mobile-compose/references/guide.md) | Sorted rows inherit wrong state. Exercise stable keys and composition changes. |
| [mobile-flutter](../skills/mobile-flutter/SKILL.md) | [Guide](../skills/mobile-flutter/references/guide.md) | Search finishes after navigation. Gate both stale success and stale error. |
| [mobile-ios-swift](../skills/mobile-ios-swift/SKILL.md) | [Guide](../skills/mobile-ios-swift/references/guide.md) | Two scenes edit one itinerary. Define ownership beyond view lifetime. |
| [mobile-kotlin-java](../skills/mobile-kotlin-java/SKILL.md) | [Guide](../skills/mobile-kotlin-java/references/guide.md) | The callback fires during registration. Account for cleanup before registration returns. |
| [mobile-offline-sync](../skills/mobile-offline-sync/SKILL.md) | [Guide](../skills/mobile-offline-sync/references/guide.md) | An offline close loses acknowledgement. Replay durable intent after restart. |
| [mobile-permissions](../skills/mobile-permissions/SKILL.md) | [Guide](../skills/mobile-permissions/references/guide.md) | A once-authorized receipt becomes inaccessible. Recheck access at use time. |
| [mobile-release](../skills/mobile-release/SKILL.md) | [Guide](../skills/mobile-release/references/guide.md) | An upgrade fails only under shrinking. Test the signed minified upgrade path. |
| [networking-transport](../skills/networking-transport/SKILL.md) | [Guide](../skills/networking-transport/references/guide.md) | Changed in 1.1.0. Reserve in-flight bytes and release exactly once on cancellation. |
| [ops-containers](../skills/ops-containers/SKILL.md) | [Guide](../skills/ops-containers/references/guide.md) | Slow initialization triggers restarts. Distinguish readiness from liveness. |
| [ops-disaster-recovery](../skills/ops-disaster-recovery/SKILL.md) | [Guide](../skills/ops-disaster-recovery/references/guide.md) | A backup restores cleanly but external orders disagree. Verify business reconciliation. |
| [ops-incidents](../skills/ops-incidents/SKILL.md) | [Guide](../skills/ops-incidents/references/guide.md) | Aggregate recovery hides one stranded queue. Check oldest work by cohort. |
| [ops-infrastructure](../skills/ops-infrastructure/SKILL.md) | [Guide](../skills/ops-infrastructure/references/guide.md) | A rename plans replacement. Compare resource IDs before and after migration. |
| [ops-observability](../skills/ops-observability/SKILL.md) | [Guide](../skills/ops-observability/references/guide.md) | A request can be slow and stale. Count the union once. |
| [performance-measurement](../skills/performance-measurement/SKILL.md) | [Guide](../skills/performance-measurement/references/guide.md) | Warm-up drift can reverse a speedup. Interleave paired trials. |
| [performance-profiling](../skills/performance-profiling/SKILL.md) | [Guide](../skills/performance-profiling/references/guide.md) | The slowest span is parallel to the critical path. Verify the intervention end to end. |
| [reasoning-correction](../skills/reasoning-correction/SKILL.md) | [Guide](../skills/reasoning-correction/references/guide.md) | A stale export survives a green test. Recheck the delivered artifact. |
| [reasoning-decomposition](../skills/reasoning-decomposition/SKILL.md) | [Guide](../skills/reasoning-decomposition/references/guide.md) | Resuming a partially imported batch must preserve replay identity. |
| [reasoning-framing](../skills/reasoning-framing/SKILL.md) | [Guide](../skills/reasoning-framing/references/guide.md) | One faster document may displace work to the next request. Check total cost. |
| [reasoning-investigation](../skills/reasoning-investigation/SKILL.md) | [Guide](../skills/reasoning-investigation/references/guide.md) | Cancellation may hide a committed write. Inspect durable state. |
| [reasoning-logic](../skills/reasoning-logic/SKILL.md) | [Guide](../skills/reasoning-logic/references/guide.md) | A cursor omits equal keys. Test completeness, uniqueness and order. |
| [repository-ci](../skills/repository-ci/SKILL.md) | [Guide](../skills/repository-ci/references/guide.md) | One failing matrix cell passes on retry. Preserve the original log. |
| [repository-documentation](../skills/repository-documentation/SKILL.md) | [Guide](../skills/repository-documentation/references/guide.md) | A clean checkout lacks the author's PATH defaults. Execute the published commands. |
| [repository-git](../skills/repository-git/SKILL.md) | [Guide](../skills/repository-git/references/guide.md) | A merge keeps tests green but changes a public contract. Compare the staged result. |
| [repository-maintenance](../skills/repository-maintenance/SKILL.md) | [Guide](../skills/repository-maintenance/references/guide.md) | A unit change silently scales old input. Require explicit precedence and conflict checks. |
| [repository-orientation](../skills/repository-orientation/SKILL.md) | [Guide](../skills/repository-orientation/references/guide.md) | Three endpoint implementations exist. Trace the actual build target and dispatch. |
| [repository-release](../skills/repository-release/SKILL.md) | [Guide](../skills/repository-release/references/guide.md) | Old binaries misread persisted timestamps. Rehearse rollback with new data. |
| [repository-review](../skills/repository-review/SKILL.md) | [Guide](../skills/repository-review/references/guide.md) | A boundary item disappears only on page two. Provide a minimal failing dataset. |
| [security-advisories](../skills/security-advisories/SKILL.md) | [Guide](../skills/security-advisories/references/guide.md) | Two versions resolve concurrently. Verify the shipped artifact after remediation. |
| [security-controls](../skills/security-controls/SKILL.md) | [Guide](../skills/security-controls/references/guide.md) | A valid invitation changes tenant context. Confirm scope at the decision point. |
| [security-logging](../skills/security-logging/SKILL.md) | [Guide](../skills/security-logging/references/guide.md) | Fallback formatting can reintroduce raw records. Check the final synthetic event. |
| [security-modeling](../skills/security-modeling/SKILL.md) | [Guide](../skills/security-modeling/references/guide.md) | An export expires while queued. Validate access at delivery. |
| [software-algorithms](../skills/software-algorithms/SKILL.md) | [Guide](../skills/software-algorithms/references/guide.md) | Opaque identifiers tie on score. Preserve ordering without comparing identifiers. |
| [software-cli](../skills/software-cli/SKILL.md) | [Guide](../skills/software-cli/references/guide.md) | New in 1.0.0. A descendant holding a pipe can outlive a successful child. |
| [software-compilers](../skills/software-compilers/SKILL.md) | [Guide](../skills/software-compilers/references/guide.md) | Changed in 1.1.0. Track effects after every pass even when the final value matches. |
| [software-contracts](../skills/software-contracts/SKILL.md) | [Guide](../skills/software-contracts/references/guide.md) | A timeout crosses three APIs. Verify units and resource lifetime on failure. |
| [software-cpp](../skills/software-cpp/SKILL.md) | [Guide](../skills/software-cpp/references/guide.md) | Changed in 1.1.0. Trace subobject cleanup before the enclosing constructor returns. |
| [software-graphs](../skills/software-graphs/SKILL.md) | [Guide](../skills/software-graphs/references/guide.md) | Self-loops and disconnected components complicate diagnosis. Verify the reported cycle. |
| [software-python](../skills/software-python/SKILL.md) | [Guide](../skills/software-python/references/guide.md) | CSV iteration fails before exhaustion. Check closure and subsequent reuse. |
| [software-rust](../skills/software-rust/SKILL.md) | [Guide](../skills/software-rust/references/guide.md) | Changed in 1.1.0. Compare detached ownership cost under shared and distinct allocations. |
| [software-typescript](../skills/software-typescript/SKILL.md) | [Guide](../skills/software-typescript/references/guide.md) | A typed union cannot validate foreign data. Exercise runtime decoding. |
| [systems-concurrency](../skills/systems-concurrency/SKILL.md) | [Guide](../skills/systems-concurrency/references/guide.md) | A waiting producer survives queue shutdown. Verify both blocked sides wake. |
| [systems-embedded](../skills/systems-embedded/SKILL.md) | [Guide](../skills/systems-embedded/references/guide.md) | Changed in 1.1.0. Check remaining time before borrowing a completed buffer. |
| [systems-gpu](../skills/systems-gpu/SKILL.md) | [Guide](../skills/systems-gpu/references/guide.md) | A fused kernel reads the final partial tile. Verify odd input shapes. |
| [systems-memory](../skills/systems-memory/SKILL.md) | [Guide](../skills/systems-memory/references/guide.md) | Peak usage drops but the idle floor rises. Repeat mixed-size cycles. |
| [systems-parallel](../skills/systems-parallel/SKILL.md) | [Guide](../skills/systems-parallel/references/guide.md) | Skew concentrates work in one shard. Compare against the sequential result. |
| [testing-contracts](../skills/testing-contracts/SKILL.md) | [Guide](../skills/testing-contracts/references/guide.md) | An omitted field differs from explicit null. Exercise both upgrade orders. |
| [testing-flakes](../skills/testing-flakes/SKILL.md) | [Guide](../skills/testing-flakes/references/guide.md) | A Monday-only failure depends on local time. Replay the calendar boundary. |
| [testing-properties](../skills/testing-properties/SKILL.md) | [Guide](../skills/testing-properties/references/guide.md) | Adjacent intervals preserve occupancy while violating canonical form. Check both. |
| [testing-strategy](../skills/testing-strategy/SKILL.md) | [Guide](../skills/testing-strategy/references/guide.md) | A partial import leaves side effects. Verify the complete state after injected failure. |
