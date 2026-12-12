# Carriage Run TODO

Reviewed 2026-12-12 against screen dispatch in `src/ui.rs`, the UI modules and
existing [verification images](docs/verification/). These are agent tasks.
The images are snapshots from different revisions. Check the live state before
calling a suspected overlap or missing control a bug.

## UI Simplification

Use [Routes](docs/verification/ui_map_start.png) as the reference. The player
can see the painting between choices, read one selection and act on it.
Keep mission select as it is. Exclude settings and options from this pass.

Aim to remove **50–60% of information visible by default** and **about 70% of
decorative UI** across the reviewed screens. Make most cuts in the dense views.
Keep the painted backgrounds, illustrated title, sprites, medieval type, dark
green surfaces, warm ivory text and muted gold accents. Reserve brighter green
for selection or commitment and red for danger. Leave open areas of the art
visible instead of filling the space with larger opaque panels.

For each task, compare the same state and size before and after. Count each
visible fact, instruction or repeated label once per appearance. Count purely
ornamental frames, rules, medallions and redundant badges separately. For
example, 20 facts and 10 ornaments should become roughly 8–10 facts and 3
ornaments. Record the counts and exceptions in the slice review. Exclude art,
functional controls, focus indicators and essential contrast surfaces from
decoration counts. Preserve warnings and decision costs even on sparse screens.

### P1 — Read the escort in combat

- [ ] **Actor health** (`src/ui/gameplay_actors.rs`, `src/ui/gameplay_hud.rs`).
  Both guards and enemies draw individual dark tracks over the road. Suppress
  full-health enemy strips until damage and omit empty backing for hidden bars.
  Keep injured guards readable beside their sprites, retain boss phase and
  health in the HUD and avoid a second boss meter when the HUD identifies it.
  Compare a fresh wave, five guards at low health and a boss crossing the wagon.
  Check that the first hit reveals damage without masking a hazard or shot.

### P1 — Prepare, drive and recover

- [ ] **Loadout** (`src/ui/loadout.rs`, `ui_loadout_full.png`). Start with the
  five escort positions in the full wagon. Replace the second mission briefing
  with mission, chosen road, objective and effective deadline beside Start Route.
  Put the full story, bonus, difficulty, distance, payout and threat/hazard
  lists behind a visible Brief button. Check Siege Supply Run with generous
  timers and long names. Keep the route adjustment and assist reflected.
  Select a position to show only eligible guards, then tap to assign or clear.
  Remove repeated Assign slot labels, number grids and ruled section titles.
  Keep Back and Expedition quieter than Start Route.
- [ ] **Driving** (`src/ui/gameplay_hud.rs`, `gameplay_hud_art.rs`). Give the
  road more room by dropping instrument rings, duplicate bar readouts, cruising
  text and the always-on elapsed clock on untimed trips. Show the route name
  and expedition leg/bank briefly at entry. Keep progress, carriage, cargo,
  relevant objective meter, deadlines, guard readiness, steering, Brake, Boost,
  Repair and Pause legible. Check boss health and phase, prisoner security,
  courier condition and expedition play without covering the next obstacle.
- [ ] **Road feedback** (`src/ui/gameplay_feedback.rs`). Use one instruction
  at a time. A breakout response or imminent hazard takes precedence over a
  guard bark or lesson. Keep directional threat markers. Retire movement,
  combat and recovery prompts after the matching action succeeds and make
  instructions available again by tap. Check the first road and a breakout
  during another message.
- [ ] **Route results** (`src/ui/results.rs`, `ui_results_large.png`). Lead
  with success or failure reason, total gold, bonus outcome and carriage/cargo
  condition. Keep stars without the permanent legend. Move score, payout
  arithmetic, encounter totals, timing and extra narrative into Details.
  Remove the framed bonus strip and duplicate reward explanation. Emphasize
  Map on success or Retry after failure, keeping Upgrades accessible. Check
  both outcomes at 1.6× text with the footer clear of the actions.

### P1 — Spend and equip

- [ ] **Camp header** (`src/ui/widgets.rs`, `src/ui/upgrade_visuals.rs`).
  Compare the wheel, title, rank and gold above Shop, Guards and Upgrades
  with Routes. Remove the wheel and redundant page titles where the active
  tab already names the view. Keep a title for subpages. Show rank at a
  requirement, gold at spending decisions and one active tab marker. Preserve
  visible navigation and Menu. Avoid changing Routes through shared helpers.
- [ ] **Hire Shop** (`src/ui/management.rs`). Reduce each recruit to portrait,
  name, role and one price, owned state or rank requirement. Replace paired
  Hired/Active and Rank/Locked boxes with plain status text. Show the selected
  guard's ability and hire action once. Keep the one-route kit's stock, cost
  and duration together and Carriages reachable.
- [ ] **Guard Roster** (`src/ui/management.rs`). The active guard repeats in
  the banner and grid. Use one selected portrait and a compact roster with
  stars and injury state. Show stats, next training change, treatment cost
  and specialization only for the selection. Remove six framed stat blocks.
  Check injured, locked and three-star guards.
- [ ] **Carriages** (`src/ui/carriages.rs`). Keep all wagon illustrations and
  slot counts. Replace three boxed descriptions and repeated stat labels with
  one selected comparison against the equipped wagon. Show speed, hull and
  slot changes before purchase. Keep frame tuning effects by the chosen frame
  and use one equipped marker. Verify insufficient gold and owned switching.
- [ ] **Upgrades** (`src/ui/upgrades.rs`). Keep equipment slots visible.
  Replace eight bordered explanations with icon, name and level rows. Show
  next effect, price or shortfall and Buy for one selection. Mark passive
  ownership inline instead of repeating items in Owned Upgrades. Check full
  slots, removal, maximum level and passive purchases.
- [ ] **Paintshop** (`src/ui/cosmetics.rs`). Replace five prose cards with
  two labelled swatch rows for liveries and sashes. Preview the selection on
  the wagon or guard before spending. Keep name, cost and Buy or Equip once,
  distinguish equipped from preview and retain Back to Camp.

### P1 — Expedition decisions

- [ ] **Outfitter** (`src/ui/outfitter.rs`). Keep stake choices, selected
  risk and payout, balances and equipped count together. Replace six boxed
  relic descriptions with names and equipped marks. Show one selected effect
  and token cost before Unlock. Drop heading rules and separate Records from
  Begin Expedition and Daily Run. Check a full pair of relics and low funds.
- [ ] **Between legs** (`src/ui/journey.rs`, `src/game/action_expedition.rs`).
  Keep leg, health, repair price and bankable amount once. Replace the convoy
  ledger and ruled headings with road choices showing net threat and reward.
  Reveal relics and longer modifier text on inspection before commitment.
  Separate continuing from Bank & Return and Abandon. Verify the displayed
  gold, tokens and spent stake against actual outcomes.
- [ ] **Events and spoils** (`src/ui/journey.rs`). Keep one sentence of event
  context and make each choice a single labelled touch target with its exact
  cost or benefit. Remove nested Choose/Take buttons and row frames. Keep
  health visible for repairs and explain unaffordable tolls. Verify tapping
  once resolves exactly one choice.
- [ ] **Win and loss** (`src/ui/journey.rs`). Keep outcome, legs cleared and
  amount claimed or salvaged. Remove repeated completion prose and duplicate
  totals. Put seed and reward breakdown in Details. Check full completion,
  partial salvage and the return to camp.

### P2 — Reference screens and menus

- [ ] **Field Guide** (`src/ui.rs`). The Threats page shows twelve descriptions
  at once. Use a portrait and name index with one selected role and counter
  tip. Drop individual row boxes and heading rules. Apply the same pattern
  to Guards and Hazards. Verify every entry is reachable by touch and closing
  detail preserves the current tab and position.
- [ ] **Records** (`src/ui/records.rs`). Lead with recent outcomes, legs and
  gold. Collapse the five lifetime figures into a Lifetime view, remove
  flanking rules and show seeds on selection. Check empty and long histories.
- [ ] **Title, camp menu and pause** (`src/ui.rs`, `src/ui/session_menu.rs`).
  Preserve the title painting and compact menu stacks. Give Continue priority
  with a save and New Campaign without one. Reduce secondary button fills
  and surplus panel padding. Keep Resume or Back obvious and all session
  commands directly tappable. Verify returning preserves the underlying state.
- [ ] **Confirmations** (`src/ui/confirmation.rs`). Replace Keep Save on a
  chassis purchase with Cancel and name the wagon and exact gold price before
  Buy. Use one explicit loss warning for campaign overwrite and distinguish
  demo reset. Show expedition gold and tokens once with clear keep/forfeit
  actions, stake status and campaign protection. Remove decorative rules.
  Check that Bank & Return actually banks and never present it as Cancel.
- [ ] **Demo end and credits** (`src/ui/demo_end.rs`, `src/ui.rs`). Keep the
  milestone, separate-save notice and replay/title/exit choices. Drop replay
  suggestions and the future storefront notice. Use one credits heading,
  preserve attribution and put build diagnostics behind Build Info.
- [ ] **Recovery** (`src/ui.rs`). Remove the heading rules and crash-logging
  aside. State the specific error, save safety and recovery step once above
  Exit Game. Check a long missing-data message without truncating the remedy.

### Verification for each UI change

- [ ] Compare only the affected states at 1920×1080 and 960×540, including
  large text and longer localized labels where space is tight. Use the shared
  hidden capture wrapper and replace matching images in `docs/verification/`.
  Exercise selection, disclosure, dismissal and the primary action with
  agent-driven browser touch input. Check for clipping, accidental activation,
  lost selections and hover-only information. Keep controls readable at the
  original type size. Use the freed space for artwork and the current decision.

## Existing follow-up work

- [ ] **P1 — Exercise later route navigation.** Use agent-controlled pointer or touch input on the
  three-choice capture fixture to move forward and back, verify both ends are bounded, and confirm
  the selected route reaches loadout and survives reload at 1920×1080. Captures do not exercise
  input.

- [ ] **P2 — Finish data and localization ownership.** Move remaining guard/enemy/hazard/boss tuning
  and player copy into the existing typed registries/catalogue. Remove or connect the unused
  `assets/data/actions.json` only after checking consumers.

- [ ] **P2 — Extract large modules and migrate retained suites.** Introduce an intentional library
  boundary, move eligible source-local tests/helpers into `tests/`, and split large state/UI/capture
  functions by responsibility. Follow the current prototype testing policy.

- [ ] **P2 — Refresh local interaction evidence and status docs.** Exercise campaign, expedition,
  loadout, shop, results, pause, and save recovery with agent input; check dense route lists and
  world picking after resize. Correct README's claim that the backlog is complete.
