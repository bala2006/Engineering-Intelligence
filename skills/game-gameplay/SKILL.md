---
name: game-gameplay
description: "Specify gameplay rules, state transitions and event ownership. Use when adding combat, inventory, quests, cooldowns or game mechanics with competing actions."
metadata:
  domain: "game"
  triggers: "gameplay|game mechanics|combat system|inventory system|quest system|gameplay ability|ability system|cooldown|combat mechanics|save game|game state machine|damage system"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Turn player intent into verifiable game rules

1. Describe a single playable interaction with initial state, input, acceptance condition, visible feedback and resulting world changes. Include denied actions, interruptions and recovery. Identify the authoritative simulation owner.
2. Represent mutually exclusive modes as explicit states. Model independent properties separately to avoid multiplying combinations. For simultaneous inputs, define priority, cancellation windows and which costs are refundable.
3. Validate the command against the current state, commit the intended effects once and publish presentation events from the committed result. Keep cosmetic animation and interface timing separate from the rules unless an authored marker is deliberately authoritative.
4. Decide which state survives save, reload, respawn and scene transfer. Use stable identities for persistent references. Define how pending actions resume or roll back.
5. Replay a scripted interaction at boundary ticks and with reordered inputs. Compare resource totals, event count, player feedback and final state. Fix the first illegal transition and add its shortest reproduction as a permanent test.

[Worked example and verification](references/guide.md)
