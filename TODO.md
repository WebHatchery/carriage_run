# Carriage Run TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Exercise later route navigation.** Use agent-controlled pointer or touch input on the
  three-choice capture fixture to move forward and back, verify both ends are bounded, and confirm
  the selected route reaches loadout and survives reload. The first and last states are captured at
  1280×720 and 960×540, but those captures do not exercise input.
- [ ] **P1 — Show complete selected-route conditions.** Review the route detail and loadout
  views for distance, difficulty, reward, time limit, threats, hazards, and full descriptions;
  expose omitted or clipped conditions without obscuring selection or the primary action.

- [ ] **P1 — Diagnose the demo/all-features fixture mismatch.** Re-run the existing relevant
  campaign checks with demo enabled; fix full-campaign fixtures that assume content excluded from
  the demo. Retain data-integrity checks and remove assertions for discarded experimental balancing
  rather than hardcoding new results.

- [ ] **P1 — Separate expedition continuation, banking, and abandonment.** Refine
  `src/ui/journey.rs` and `src/game/action_expedition.rs` so stakes, retained rewards, losses, and
  confirmation are visible before leaving a run.

- [ ] **P1 — Reflow combat and preparation at small canvases.** In `src/ui/gameplay_hud.rs`,
  `loadout.rs`, `management.rs`, and shared widgets, keep the road, current threat, guard choices,
  prices, and primary commands readable. Give all collections explicit navigation instead of clipped
  rows.

- [ ] **P2 — Tie first-route guidance to completed actions.** Update `src/ui/gameplay_feedback.rs`
  and Help so movement, combat orders, and recovery retire their prompts after use and remain
  discoverable by tap.

- [ ] **P2 — Improve purchase and results comparisons.** Show current-versus-proposed
  equipment/guard effects before spending, and lead results with rewards, damage, and the next
  route/recovery decision; retain detailed statistics behind disclosure.

- [ ] **P2 — Finish data and localization ownership.** Move remaining guard/enemy/hazard/boss tuning
  and player copy into the existing typed registries/catalogue. Remove or connect the unused
  `assets/data/actions.json` only after checking consumers.

- [ ] **P2 — Extract large modules and migrate retained suites.** Introduce an intentional library
  boundary, move eligible source-local tests/helpers into `tests/`, and split large state/UI/capture
  functions by responsibility. Follow the current prototype testing policy.

- [ ] **P2 — Refresh local interaction evidence and status docs.** Exercise campaign, expedition,
  loadout, shop, results, pause, and save recovery with agent input; check dense route lists and
  world picking after resize. Correct README's claim that the backlog is complete.
