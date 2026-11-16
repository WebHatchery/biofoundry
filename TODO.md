# Biofoundry TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Make audio/settings failures observable.** `src/audio.rs` discards sound-load and
  settings-write results and accepts only successful preference loads. Distinguish a missing file
  from corrupt/unreadable settings, report the affected asset/operation, and keep the game usable
  with audio unavailable.

- [ ] **P1 — Finish the agent-run Phase One critical path.** Follow
  `docs/phase-one/PRODUCTION_PLAN.md` from New Warren through food, ore, equipment, Worm Awakened,
  save/reload, and Endless. Record beat times and fix concrete dead ends using visible controls;
  this task has no participant-study dependency.

- [ ] **P1 — Verify placement and drawer input ownership.** Exercise Build & Dig, cancellation,
  switching drawers while armed, workstation inspection, and route selection in
  `src/game_actions.rs` and `src/ui/hud/`. Fix reproduced world clicks beneath overlays and retain a
  clear active-tool indicator.

- [ ] **P1 — Finish dense inspector reflow.** Check Blacksmith, breeding, Shrine, Stockpile,
  Outpost, and route details at the documented 800x450 minimum. Keep costs, shortages, job changes,
  and Close/Back reachable; page optional history before shrinking action text.

- [ ] **P2 — Extract the action dispatcher and large HUD functions.** Split `src/game_actions.rs`
  and the inspector/panel drawing responsibilities into cohesive handlers. Preserve the existing
  state/action boundary and the 800-line source gate.

- [ ] **P2 — Finish typed text resources.** Move remaining notifications and labels in
  `src/game/messages.rs`, `src/game/persistence.rs`, `src/ui/menu.rs`, and HUD modules into
  validated JSON; derive quoted amounts from the same rules used by actions.

- [ ] **P2 — Remove obsolete outpost plumbing.** Remove the unused `data` parameter/suppression from
  `src/simulation/outposts.rs::tick_transit` and update callers. Keep transit, supply, and
  route-failure responsibilities separate.

- [ ] **P2 — Reconcile Phase One documentation.** Preserve already implemented objective,
  food-trend, help, and touch-target work when updating the production plan. Replace outdated
  mandatory-publish/test instructions with the current local validation policy and keep outstanding
  engineering work separate from participant studies.
