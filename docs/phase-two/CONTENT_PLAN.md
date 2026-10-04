# Biofoundry next content stage plan

**Proposed chapter:** The Heartgrove

**Status:** Proposal for implementation, not implemented content

**Planning date:** 2026-10-04

**Reviewed source:** `cd01323` on `master`

Add an authored second chapter after the Colossal Worm awakens. The worm opens
a luminous fungal cavern where the player grows living resin, manages spore
pressure, and restores an ancient Heartroot. Target **45–60 additional minutes**
for a returning demo player, with the first new decision within two minutes
of entering the chapter. These are playtest targets, not measured durations.

The chapter should reward the colony the player already built. Its main new
decision is how much food, labor, and charcoal to divert into a living
production line while keeping both the warren and the grove healthy.

The reported feedback establishes a desire for more content. It does not yet
establish whether players prefer exploration, creatures, production, or combat.
The Heartgrove is the recommended design hypothesis: a visible new place,
one new economic problem, and a clear second ending. Test that promise with
returning players during the first implementation slice.

## What the demo already contains

The [Phase One specification](../phase-one/PLAYABLE_SLICE.md) describes a
30–45 minute campaign ending at Worm Awakened. The current checkout also
contains substantial optional depth. The plan must account for that content
without presenting it as a new addition.

| Existing content | Implication for this release |
| --- | --- |
| Food, mining, ingots, equipment, digging, raids, and the Worm Shrine | Preserve the first campaign and its completion payoff. |
| Capture, study, breeding, specialist creatures, charcoal, waste, morale, and local material stockpiles | Reuse relevant systems; explain them when needed rather than requiring every optional branch. |
| Outposts, cargo and crew transit, scouting, automated dispatch, and route upgrades | Preserve existing routes and saves. Basic outposts are not new release content. |
| Charter, Archive, Relay, Convoy, Muster, Wormsong gear, Concord, Circuit, Chorus, and Encore | Keep these optional. Do not put the new chapter behind the entire existing ladder. |
| One 48×32 generated world, with remote outposts represented as logistics state | A fully simulated second colony would require substantial new architecture. Use a bounded extension of the existing world. |

Runtime evidence is in [game configuration](../../assets/data/game_config.json),
[content and unlocks](../../assets/data/unlocks.json),
[outpost state](../../src/state/outposts.rs), and
[objective selection](../../src/ui/hud/objective.rs). The objective currently
retains the title “Campaign complete” after awakening while providing further
endless guidance. Worm Transit also requires 60 lifetime forged ingots, beyond
the Shrine's 20-ingot unlock. Neither is an appropriate gate for seeing the
new chapter's opening.

Phase One remains a candidate with
[live acceptance evidence open](../phase-one/CANDIDATE_VERIFICATION.md#still-open).
The [current UI backlog](../../TODO.md) also records objective, food, inspector,
and dense-state issues. Planning Phase Two does not close those gates or prove
that players can discover all existing content.

## Entry and continuity

After the existing awakening spectacle, offer **Explore the Heartgrove**,
**Continue in Endless**, and **Return to Menu**. Exploration enters the same
ongoing colony; it does not reset the world, workforce, resources, or route
progress. Declining the chapter leaves a visible entry at the Worm Shrine.
Once started, **Continue the Heartgrove** resumes its current objective.

Use `worm_awake` as eligibility. Do not require 60 forged ingots, an Outpost,
an Archive claim, a captured beetle, or late equipment. A recovering colony
can preview the discovery and postpone production. No new ecological pressure
starts merely because an eligible save is loaded.

Older awakened and advanced endless saves receive the same invitation once.
Rich colonies can use their surplus to build quickly, but still learn the new
production and ecological decisions. Existing contracts continue; the player
chooses whether the primary objective follows the chapter or optional routes.
Chapter completion does not erase either branch.

## Content budget

Everything below is proposed. Counts describe the full next release, not a
promise that all components belong in the first implementation commit.

| Addition | Launch scope | New player decision |
| --- | --- | --- |
| Heartgrove biome | One connected cavern with an entrance, cultivation beds, and Heartroot clearing | Where to place production and supplies along the longer haul. |
| Materials | Nutrient Mash and Living Resin | How much food input to divert, and whether to spend resin on efficiency or restoration. |
| Production buildings | Compost Vat, Resin Nursery, Spore Filter | How to allocate workers between output and environmental control. |
| Worker role | Cultivator, available to existing reassignable goblins | How many workers can leave the home economy safely. |
| Specialist | Lantern Moth, a specialist cultivator | Whether its food upkeep is worth more efficient nursery work. |
| Local pressure | Spore Bloom with a visible forecast and recovery | Whether to expand production, run filters, or pause nurseries. |
| Practical upgrade | Resin lining for an existing mushroom Stockpile | Whether reduced raw-food spoilage is worth delaying restoration. |
| Finale | One Heartroot landmark restored in three visible steps, then one sustained bloom event | Whether the production line can support the grove without starving the colony. |

Give the biome a distinct luminous palette, fungal terrain dressing, growing
resin animations, moth silhouette, ambient sound, and a visible restoration
change. Plan art for three buildings with working/stalled states, two cargo
icons, the Cultivator job icon, moth idle/move/work states, and the Heartroot's
dormant/restoring/restored states. Register final assets and update the catalog
thumbnail when the release is ready. A new name on an unchanged route panel
does not meet the biome requirement.

Do not add a second independent simulation, a generic biome framework, a new
combat system, another full equipment tier, dialogue trees, meta-currency, or
additional route-count rewards in this release. Optional replay challenges
can follow once the chapter itself is enjoyable.

## The new production loop

`Mushrooms + wood → Compost Vat → Nutrient Mash → Resin Nursery → Living Resin`

`Charcoal + staffed Spore Filter → lower local spore pressure`

Carriers move both new goods between real building buffers and compatible
material stockpiles. New buildings use existing ore-funded construction;
none requires resin to construct the first functioning resin chain. The
Cultivator role works the new stations, with visible worker-slot requirements
and per-building pause controls. Station reservations must prevent two workers
from consuming the same input or claiming the same slot.

The Compost Vat uses renewable mushrooms and wood. Do not require waste,
starvation, a rare drop, or a captured specimen to bootstrap the chapter.
Existing janitors and waste remain useful but are not mandatory prerequisites.
Before introducing the Filter, teach **Build → Charcoal Kiln** if the colony
does not already have one. The charcoal source does not require a salamander.

Nurseries grow resin only on Heartgrove cultivation ground. Faster production
raises local spore pressure; filtration consumes charcoal and labor that could
otherwise serve the warren. This gives expansion a cost beyond construction.
All recipes, rates, capacities, thresholds, and objective quantities belong
in typed JSON, with final numbers set after the complete loop is measured.

Apply a visible food reserve policy to chapter input collection. The Vat must
stop taking mushrooms when the protected food supply is threatened, with the
reason shown at that building. Protect both cooked reserve and available raw
input for cooking; checking cooked food alone could still starve the next
cooking cycle. Default Cultivator work priority favors an enabled Filter
when pressure is high. Players can pause individual stations to change labor
allocation without learning a general automation scripting system.

The first successful resin delivery reveals a Lantern Moth at the nursery.
An optional, deterministic food lure recruits it; no random capture is needed.
It improves nursery efficiency at a higher cooked-food upkeep than a goblin.
Goblins can complete the entire chapter without it. Keep launch recruitment
to one moth per colony, with a visible way to lure a replacement after loss;
broader breeding is deferred. Lures respect food reserves.

Resin lining is a one-time, non-stacking upgrade to an individual mushroom
Stockpile. It reduces raw-food spoilage there; it does not increase every
production rate or replace existing equipment. Show the local benefit and
resin cost beside the upgrade. The finale provides enough ongoing value
through retained resin production and the restored grove, without starting
another mandatory ladder of currency payouts.

## Chapter progression

Times are cumulative from accepting the chapter. Existing wealth and prior
experience will change them; do not enforce the target with artificial timers.

| Beat and target | Player action | Completion and payoff |
| --- | --- | --- |
| 1. Follow the roots, 0–5 min | Open the cavern, inspect the Heartroot, and choose a production site | The biome is visible; the first objective names the Vat and its inputs. No production gate before the reveal. |
| 2. Feed the grove, 5–15 min | Place a Vat and Nursery, assign Cultivators, and deliver mash and resin | One complete physical production cycle; Lantern Moth recruitment and resin lining become discoverable. |
| 3. Let it breathe, 15–25 min | Diagnose rising spores, supply a Filter, and recover nursery output | A forecast practice bloom teaches pause, charcoal supply, and labor priority. |
| 4. Restore the roots, 25–40 min | Deliver chapter-made nutrients and resin to three sequential root repairs | Each repair visibly restores part of the same landmark; exact costs and remaining supplies stay inspectable. |
| 5. Wake the Heartroot, 40–60 min | Choose when to start the final bloom and sustain food, filtration, and deliveries | An authored restoration sequence, chapter summary, and visible Continue or Menu choices. |

The three repairs should emphasize different already-taught constraints:
first establish a delivery route, then sustain nursery output, then balance
that output against filtration. Do not introduce three additional currencies
or hidden rules. Make the next repair visible before the previous one ends.

Prototype the final bloom as a roughly two-minute sustained operation,
started explicitly from the Heartroot. Its operating time advances only while
cooked food stays above the displayed reserve, spores remain below the safe
threshold, and at least one enabled Filter is staffed and supplied. Completion
also requires a bounded quota of mash and resin produced after the event
started, plus physical deliveries to the Heartroot. Record these production
and delivery credits separately; an old stockpile alone cannot finish it.
Amounts and duration are tunable and visible before starting.

Progress pauses when the live conditions fail and resumes after recovery;
completed repairs, delivered materials, and earned operating time remain
credited. Passive settling provides recovery but cannot replace active
filtration and production in the finale. Save and reload preserve the active
phase and credited progress. Wealth can fund more stations without skipping
the operational demonstration.

The release ends with the grove visibly alive, the moth and resin economy
retained, and optional route play still available. It needs a proper ending,
not just an incremented ingot total. Avoid advertising an unavailable third
chapter as though it can already be entered.

## Pressure and recovery rules

Spore pressure is a single deterministic value for this cavern, not a
fluid simulation or global infection system. Active nurseries raise it;
staffed, supplied filters and natural settling lower it. The inspector shows
current pressure, trend, affected output, and the next consequence.

High pressure slows Heartgrove production and eventually pauses nurseries.
It does not kill creatures, destroy old buildings, or spread into the original
warren. Pausing resin production always permits passive recovery without
spending more resources. Do not make resin necessary to recover a resin stall.

Warn early enough for a player to inspect the affected station and act; use
30 seconds as an initial forecast target. Introduce the first practice bloom
after the player has seen the Filter and a usable recovery action. Postpone
that teaching event during an active home raid or critical food shortage.
Later overlapping pressures remain possible and must have readable warnings.

A colony with low supplies can pause chapter work, reassign goblins, harvest
renewable inputs, and resume. No new irreversible failure condition is added.
Test the finale with a minimally developed post-demo colony as well as a rich
Wormsong colony so the required path never depends on optional specialists.

## World and save implementation

Prototype a deterministic extension on the east side of the existing map,
with the original tile coordinates retained. Add only enough area for this
chapter; confirm its dimensions through layout and pathfinding measurements.
Keep the same session, workers, economy, and fixed simulation tick. A visible
passage links the two areas; no teleporting inventory or offscreen second
colony economy is introduced.

The first technical gate is proving that a useful entrance can connect from
the existing reachable cavern without moving buildings, creatures, outposts,
or deposits. Preserve original tiles except a documented, unoccupied rock
passage selected for the opening. Determine placement before mutation. If the
algorithm cannot find a safe connected passage, leave the save intact and
report the problem; do not regenerate the player's warren. Resolve this
design before producing the full biome asset set.

Map size also affects existing systems. The current crowding calculation
counts all walkable tiles. For launch, exclude unrestored Heartgrove ground
from that floor allowance; Rest Hollows keep their existing explicit benefit.
Completing restoration makes the grove's walkable ground count under the
normal rule, as a visible, earned capacity reward. Measure that reward when
choosing cavern size. Keep random Gnarl and wild-beetle spawns in the original
warren footprint so expansion does not silently move familiar threats into
the new area or lengthen their approach. Check both rules with active routes
and a crowded colony before accepting the map implementation.

Persist chapter state in a dedicated structure: eligibility/entry acknowledgement,
generation version and region bounds, objective phase, pressure, moth recruitment,
repair deliveries, finale progress, and completion/reward flags. Derive display
totals from their owned state instead of maintaining duplicate counters.
Use a separate deterministic generation seed so entering the chapter does not
arbitrarily advance the existing wildlife or raid RNG sequence.

Missing chapter fields in old saves default to unstarted. Generate the cavern
only on accepting entry, exactly once; subsequent loads use saved tiles and
state. Version and validate the new schema through the existing persistence
and toolkit facilities. Attempt a recoverable checkpoint before opening the
passage and preserve existing save-error/recovery behavior if storage rejects
the write. Never silently overwrite an incompatible save.

Validate finite, nonnegative materials and pressure, valid region bounds,
legal role/species combinations, consistent phase flags, and one-time rewards.
Require a connected entrance and usable bootstrap sites when generating the
cavern. Ordinary disconnected workstations, including those in older saves,
remain recoverable runtime stalls with a “No valid route” explanation; do
not reject otherwise valid saves just because a station is unreachable.
Review all matches on `Good`, `Job`, and `Task`,
stockpile filtering, food accounting, hauling, serialization, and UI labels.
Currently, material storage accepts mushrooms/wood/charcoal and outpost cargo
accepts ore/ingots/food; neither automatically supports new goods. Extend local
storage for the chapter deliberately. Exporting mash or resin through worm
cargo is outside this release and should remain visibly unsupported.

## Screen and touch contract

Use this as the chapter screen brief alongside [UI_STYLE.md](../../UI_STYLE.md).
Implementation must record the agreed normal **1280×720** and minimum
**800×450 actual canvas pixels** in the project README. Also check 1024×576,
1440×900, embedded browser sizing, and display scaling.

| Screen brief | Proposed composition |
| --- | --- |
| Current decision | Choose the next production adjustment or root repair while maintaining food and safe pressure. |
| Dominant focus | The visible grove and working creatures; during inspection, the selected station and its actionable blocker. |
| Primary action | Place, assign, pause, supply, repair, or start the bloom; show the relevant cost and reserve beside it. |
| Supporting information | One current objective, food reserve/trend, and an actionable local pressure warning when relevant. |
| Deferred information | Full recipes, route contracts, historical totals, and ecological explanations appear through selection or visible disclosure. Save/menu utilities remain separate. |
| Layout and camera | Frame the entrance and first work sites at useful scale. Provide visible Home and Heartgrove focus controls; compact inspection may use a dismissible full-height sheet. |
| Input and feedback | Visible tap controls for every action, explicit Close/Cancel, a persistent selection marker, cargo/work animations, and inspectable results after notices disappear. |

Before expanding these screens, complete the portions of TODO UI-01, UI-03,
UI-04, UI-05, UI-06, UI-07, and UI-08 that affect objectives, framing, placement,
Jobs/Build, first-use help, inspectors, and simultaneous warnings. UI-10 governs
fresh evidence. This is focused dependency work; the content release does not
require an unrelated menu redesign. Keep normal play to two or three strong
attention regions and avoid adding a permanent ecology dashboard.

## Ordered implementation slices

Each row is a separately reviewable change. Finish, validate, publish when
game behavior changes, and commit each useful slice before beginning the next.
The full content promise ships only after the final release gate.

| Order | Deliverable and dependencies | Acceptance |
| --- | --- | --- |
| 1. Entry and safe cavern | Chapter state, save migration, deterministic connected extension, visible entry and return framing. Confirm the concept with returning players. | Pre-awakening, newly awakened, and developed endless saves retain their colony; entry occurs once; the new area can be reached and inspected by touch. Verify capacity and spawn rules and decide map feasibility here. |
| 2. First resin delivery | Typed recipes, Cultivator work, Vat and Nursery, new goods, local storage and hauling, food protection, initial objectives. Depends on slice 1. | A basic awakened colony can produce and deliver resin without late unlocks; missing worker/input/space/route and reserve blocks are actionable. Demonstrate a short playable loop before adding more content. |
| 3. Ecological decisions | Filter, charcoal teaching, deterministic pressure, forecasts, pause/recovery, and the practice bloom. Depends on slice 2. | Overproduction creates an understandable setback; pausing or filtering restores output; home food and simultaneous raid warnings remain usable. |
| 4. Creature and useful reward | Lantern Moth lure/work/upkeep/replacement and local resin lining. Depends on slice 2; balance against slice 3. | Both additions visibly help, have a cost, and remain optional. Recruitment and upgrade effects survive saves without duplication. |
| 5. Complete chapter | Three root repairs, sustained finale, authored ending, retained endless continuation, final art/audio/copy. Depends on slices 1–4. | One save supports the complete post-demo arc; no repair or reward can be lost or claimed twice through reload. |
| 6. Candidate and release | Returning-player sessions, old-campaign regressions, dense/touch evidence, tuning, catalog copy and thumbnail. Depends on slice 5. | All release gates below pass on the same candidate revision, with limitations recorded honestly. |

Keep state in a proposed `src/state/heartgrove.rs`, chapter simulation in
cohesive named modules under `src/simulation/`, and UI drawing/intents separate
from mutation. Add chapter data definitions and semantic validation through
the existing toolkit JSON loader. Split touched responsibilities before growth:
at the reviewed revision `src/data.rs` is 750 lines, `src/game_actions.rs` 706,
and `src/state.rs` 676; two existing HUD test files are already 798 lines.
Do not grow these files beyond the 800-line hard limit or reproduce large
dispatch functions. Consider shared capability gaps in the toolkit before
adding local infrastructure; no new dependency is assumed by this plan.

Estimate calendar delivery after slice 1 resolves map/save feasibility and
slice 2 measures production work. The likely cost drivers are hauling and
role integration, compatible saves, compact inspectors, and finished biome
art. If the plan exceeds available capacity, defer resin lining first and
reduce optional moth behavior next. Preserve the visible new biome, complete
production loop, recovery, and ending; do not replace them with longer timers.

## Release evidence

Recruit at least five returning demo completers, including at least two with
advanced endless saves. At least two sessions use the browser and one uses
real touch where available. Record revision, actual canvas size, input, save
progress, interventions, completion time, and idle periods. Ask what content
they had exhausted before demonstrating the chapter; that distinguishes
missing content from difficulty finding existing content.

| Proposed player gate | Target on the release candidate |
| --- | --- |
| Discover and begin the chapter without explanation | 5/5, with a first new decision within two minutes of entry |
| Explain the food/labor/spore tradeoff and recover a stalled nursery | At least 4/5 |
| Reach the finale without developer help | At least 4/5 |
| Finish within the wider 35–75 minute acceptance window | At least 3/5; investigate fast completions and idle padding rather than forcing a minimum |
| Describe a meaningful new decision compared with the demo | At least 4/5; also record what felt repetitive |
| Perform all required actions using visible pointer/touch controls | 5/5; no required keyboard or hover action |
| Encounter a progress blocker, lost save, or unrecoverable chapter economy | 0 |

Use five focused regression groups, with a strong target of at most five
test cases per major feature and table-driven variants where appropriate:

1. Entry and saves: pre-awakening, newly awakened, advanced routes, in-transit
   crew, and partially completed chapter; generation once, preserved state,
   disconnected legacy workstations, and intentional capacity/spawn behavior.
2. Production: conservation through craft/haul/store/spend, food protection,
   deterministic worker ownership, full buffers, and disconnected paths.
3. Ecology: forecast thresholds, filtered and passive recovery, food/raid
   overlap, save/resume mid-bloom, and a minimally staffed recoverable colony.
4. Moth and lining: eligibility, reserve-safe payment, correct ongoing benefit
   and upkeep, replacement after loss, and no duplicate claims through reload.
5. Objectives and completion: ordered repairs, retained partial deliveries,
   finale operating/production/delivery predicates and pause/resume, one-time
   completion, and continuation into existing routes. Add only warranted
   UI-intent regressions for the changed controls.

Keep tests under `tests/` and preserve existing campaign regressions. These
groups are not a substitute for observing a complete first campaign on the
new build or closing the recorded Phase One acceptance gaps. Save rejection,
browser refresh, menu/resume, and packaged Windows continuation need live
checks as well as deterministic coverage. Compare the enlarged world's frame
time and pathfinding responsiveness with the current build on the same
browser/device, including a mature route network.

Capture actual supported states through the shared capture wrapper directly
into `docs/verification/`, replacing each named state in place. Plan stable
`heartgrove-entry`, `heartgrove-production`, `heartgrove-bloom`, and
`heartgrove-restored` captures with normal and compact variants. Verify the
capture process exits. Exercise entry, placement/cancel, staffing, input
delivery, filters, pause/recovery, moth lure, repairs, finale, save/load, and
return to the home colony by taps. Include dense inspectors, long labels,
food/raid/bloom overlap, and save failure; screenshots alone do not pass touch.

From the actual project checkout, run formatting, the shared-wrapper tests
(including the source-size gate), strict Clippy, and parameterless publishing:

```powershell
cargo fmt --check
..\rust_management\cargo.ps1 test --all-targets
..\rust_management\cargo.ps1 clippy --all-targets --all-features '--' -D warnings
.\publish.ps1
```

Record the Windows/WebGL results, canonical visual evidence, player findings,
and remaining limitations. Do not claim a release gate passed using an
isolated project copy or historical evidence. Public copy should describe
only the chapter and assets actually shipped.

## Planning validation

This document is based on repository design notes, current JSON, source, and
the existing verification record. No new player session, runtime change,
capture, or publish was performed for this planning pass. Names, chapter
length, recipes, and pressure behavior above are proposed work. Validate
documentation links and the patch before committing the plan; implementation
and gameplay acceptance remain future work.
