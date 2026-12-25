# Proposed changes for owner review

All numbered proposals below remain **open**. The [requirements](README.md) describe the current implementation. Each decision below is independent. Record approval, deferral or rejection by proposal ID, with a date and any change to the proposed wording. Verification is separate from the decision to change behavior.

## Feature decision outside the numbered proposals

On 24 December 2026 the owner approved the [weather and daylight design](../SDD_SAD.md#scene-atmosphere) and its implementation. It covers scene-local settings and rules, fixed times, independent weather effects, player preferences and shared preview semantics. A continuous clock and spatial wind field remain future work. This decision leaves the numbered proposals and frozen baseline unchanged.

On 24 December 2026 the owner requested an opt-in layout with 1 and 2 for attacks and a short directional dodge on Space for One Fare Short. After playing the first slice, the owner chose a backstep opposite Kit’s facing, including from rest (CORE-275). Other projects retain directional dodge by default. The owner also approved an optional forward launch distance in the entity editor, preserving the existing projectile default. See [player actions](../game-authoring.md#player-actions). A separate collision switch for bridge barriers remains open for discussion.

On 24 December 2026 the owner requested a fix for accelerated play after switching windows. SYS-190, RUN-084, RUN-085 and RUN-188 replace unlimited catch-up with bounded recovery in both timing modes. Ordinary games pause on focus loss or occlusion. Editor-controlled sessions retain their own controls. The eleven-interval threshold reuses the previous per-pass limit.

On 24 December 2026 the owner requested implementation of the [sound cue design](../SDD_SAD.md#54-audio-model) for combat, weather and reusable effects. SYS-298, CORE-276–277, EDIT-526–527, RUN-189–190 and DATA-151 record the draft behavior. DATA-096 and DATA-126 describe cue-only actor definitions. The legacy movement sound question in A12 remains open. Silent device fallback implements the behavior proposed in A49 without recording separate approval of that numbered proposal. Existing raw channels and scene music remain available.

## Working draft evidence

These observations reflect work on 23 and 24 December 2026. **No decisions on the numbered proposals have been recorded.** The original cases below retain the rationale for each proposal. See the [editor and game checks](verification.md#editor-refactoring-and-workflow-checks) for the scope of the runs.

| Proposals | Current implementation and limits |
| --- | --- |
| A01 | Editor and runtime discovery agree on mapped scenes and conventional fallbacks in the checked cases. A changed destination or ambiguous deletion stops the edit. The editor requires scene JSON files under `scenes/`. Mapping repairs remain manual. |
| A05, A30, A38 | The scan separates file, JSON, schema, decode and supported reference failures. All four example projects’ scenes round-trip. DATA-145 records stricter authoring checks for save upgrades. The scan still covers five asset kinds. |
| A20, A94, A105 | Rule edits preserve detached work and check compiled origins. The rule view distinguishes trigger priority from list order and the graph asks which rules to change when a step has multiple affected consumers. |
| A40 | EDIT-205, EDIT-206 and EDIT-499 through EDIT-501 cover explicit operations, reference previews, rejection of referenced deletion and undo across documents. Existing slots and routes keep the old flag names. |
| A41, A43, A44 | Both example bundles launched after relocation. The working reader uses the same 8 MiB bound for project settings and the scene index under RUN-056. Older builds can still refuse runtime settings over 1 MiB. The root .toki directory and route files are excluded. Export stops on pending recovery. This does not guarantee rollback of every possible late bundle error or provide a complete package allowlist. |
| A54 | Ashfall exposed the missing ground beneath foreground trunks. RENDER-052 now records separate geometry ranges. The shared-atlas GPU test checks both submission orders, and the clearing was visible in the editor and runtime. The full indexed and animated chunk matrix remains open. |
| A69 through A71, A73 | Layer edits keep completed strokes. Map history restores entries and affected cells together. Dirty New Map requests stop with a reminder. Modified differently named shared tilesets get private copies when available. |
| A77 | Quick and detailed inspector edits now share conversion and avoid negative stats for large health values. The separate entity editor’s Max HP policy still needs review. |
| A91 through A93 | Project switches offer Save, Discard and Cancel. A failed switch keeps the previous session. Conversation and layout ID edits save copies and reject collisions. A full reference-aware document rename remains open. |
| A57 and A103 | The shared shaper supplies a fallback when its database is empty. The separate proposal to load registered project fonts on every named-scene path remains open. |
| A96 through A98 | SYS-291 through SYS-294 cover independent interaction copies, Inspect play, Replay and room entry reasons. The examples exercised the tools together. See EDIT-502 through EDIT-510 for the detailed checks. |
| A106 | The optional link document and project commands maintain shared gameplay settings. Search and play remain available without links. |
| A100 | Both generated hierarchy helper pages link to the `ToolboxTab` enum. The documentation build completed without warnings. |

## Suggested first discussion

These incidents were reproduced with temporary data in the initial review. Consider the working evidence above when reviewing the original recommendations.

| First decisions | What happened | Proposed outcome |
|---|---|---|
| [A91](#a91--bind-each-draft-to-its-own-project) | Saving in project B wrote a map or layout from A. | Every draft stays bound to its project. |
| [A79](#a79--preserve-shared-animation-assets-on-save), [A83](#a83--preserve-sprite-metadata-during-pixel-edits) | A timing edit removed another character's frames. Saving an unchanged pond sheet dropped 12 animations. | Save only the edited properties and retain unrelated metadata. |
| [A69](#a69--keep-map-paint-through-layer-edits) | Adding a layer discarded a brush change before save. | Paint and layer tools operate on the same pending map. |
| [A74](#a74--preserve-definition-identity-on-rename-and-delete) | Giving two definitions the same name let deletion reach the wrong file. | Require an unambiguous target and check name conflicts before writing. |
| [A22](#a22--keep-the-last-readable-save) | A successful overwrite left a slot too large for the reader. | Preserve the previous slot until the replacement passes the reader's checks. |
| [A41](#a41--keep-gameplay-and-presentation-defaults-in-an-exported-game) | Relocated exports lost initial flag declarations, themes or the policy for revisiting rooms. | Preserve project defaults through export and keep player overrides at their declared precedence. |

For a release discussion I would also cover [A43](#a43--preserve-the-last-successful-export), [A44](#a44--show-what-will-ship-in-a-bundle), [A62](#a62--open-projects-from-an-installed-editor), [A64](#a64--make-release-identities-and-artifacts-unambiguous) and [A65](#a65--keep-local-release-execution-local). The main risks are overwriting a good bundle, including unintended files, missing installed resources and publishing an unintended build.

## Find the relevant decision

| Topic | Proposals |
|---|---|
| Scene paths, animation, validation, terrain, entity definitions and movement | [A01](#a01--use-one-scene-resolver-for-editing-and-play)–[A17](#a17--apply-health-bounds-across-an-entire-batch) |
| Rule graphs, expressions, saves, transitions and conversations | [A18](#a18--show-which-rule-targets-can-resolve)–[A30](#a30--check-scenes-against-the-same-examples-in-both-readers) |
| Menus, authored interfaces and event routing | [A31](#a31--confirm-the-highlighted-menu-button)–[A40](#a40--propagate-flag-renames-by-identity) |
| Launch, export, settings and audio | [A41](#a41--keep-gameplay-and-presentation-defaults-in-an-exported-game)–[A52](#a52--preserve-audio-on-a-failed-replacement) |
| Rendering, editor lifecycle, release tooling and file checks | [A53](#a53--make-equal-depth-sprite-ordering-repeatable)–[A68](#a68--explain-invalid-map-and-palette-data-before-use) |
| Map editing, shared tilesets and definition files | [A69](#a69--keep-map-paint-through-layer-edits)–[A78](#a78--identify-project-palette-overrides-in-the-browser) |
| Animation and sprite tools | [A79](#a79--preserve-shared-animation-assets-on-save)–[A90](#a90--bound-sprite-memory-before-allocation) |
| Project switching, drafts, graphs and deletion | [A91](#a91--bind-each-draft-to-its-own-project)–[A95](#a95--include-anchors-and-player-entries-in-scene-deletion-checks) |
| Additional authoring tools and documentation | [A96](#a96--explain-one-tick-of-rule-execution)–[A100](#a100--repair-the-toolbox-links-in-rustdoc) |
| Recovery and per-user settings | [A101](#a101--recover-a-group-of-project-writes) and [A102](#a102--keep-personal-views-out-of-project-changes) |
| Text rendering without fonts | [A103](#a103--provide-a-fallback-for-an-empty-font-database) |

High priority means a plausible loss of work, broken gameplay or incorrect delivery. Medium priority covers narrower behavior differences, visibility and workflow changes. Low priority covers documentation repairs. Priority describes impact. The evidence varies from reading a single code path to measuring a running game. See the [review record](verification.md) for limits.

## A01 · Use one scene resolver for editing and play

**High priority · SYS-018, DATA-010, DATA-011, EDIT-008, EDIT-009.** In the initial review, two files for Town allowed the editor to save a map the game never used. See the [three-case comparison](review.md#which-scene-does-the-project-mean).

**Recommendation.** Prefer a valid explicit mapping for discovery, editing, saving, play and export. Keep the conventional fallback for older projects, warn on stale mappings and let the creator confirm repairs. Leave shadowed files untouched.

**Acceptance check.** Save a change to the nested Town, launch the source project and start a relocated export. All three must show the same map. Verify the shadowed file remains byte-identical and repeat with a missing target.

## A02 · Match the ping-pong preview during play

**Medium priority · SYS-037, CORE-002, CORE-005.** The entity controller wraps to frame zero where the preview reverses. See the [frame samples](review.md#which-animation-should-repeat).

**Recommendation.** Reuse the preview's endpoint and reversal rules for entity clips. Flag the visual change for projects that selected ping-pong but rely on looping.

**Acceptance check.** Step two-, three- and single-frame clips in preview and simulation, including a delta that crosses an endpoint. Check matching frame indices and elapsed time.

## A03 · Give completed one-shot clips a valid pose

**High priority · CORE-006, DATA-022.** A completed one-shot can expose an index one past its last frame. A name lookup then fails.

**Recommendation.** Hold the final valid frame while reporting completion once. Let an explicit action or locomotion change select the next clip.

**Acceptance check.** Run a one-shot attack through its last hold. Verify a valid pose, one completion signal and a successful return to idle, including after a long tick.

## A04 · Reject clips that cannot advance

**High priority · DATA-021, DATA-022, CORE-001, CORE-005, EDIT-076.** The [entity schema](../../crates/toki-schemas/schemas/entity.json) permits zero milliseconds. The [playback loops](../../crates/toki-core/src/animation.rs) subtract the duration until the remaining time is insufficient. A repeating sequence of zero durations cannot consume elapsed time. This finding comes from source inspection.

**Recommendation.** Require positive finite frame holds in the entity loader and schema, including overrides. Guard playback against malformed in-memory clips. Identify the entity, clip and frame in the diagnostic.

**Acceptance check.** Reject a zero default and an all-zero override sequence before playback. Exercise bad in-memory clips with a bounded test and verify that a positive fractional duration still advances.

## A05 · Distinguish a completed scan from a valid project

**High priority · SYS-012, SYS-013, EDIT-020, EDIT-021, DATA-012.** The [validation command](review.md#what-did-validation-actually-check) can complete successfully after logging file errors. Some registered formats are outside its scan.

**Recommendation.** Report counts of valid, invalid, skipped and unreadable files. Show a distinct outcome for a completed scan with findings. Include the remaining registered schemas and use the dialog loader for dialog checks. Keep incomplete drafts editable. Decide separately whether unresolved launch dependencies should prevent export.

**Acceptance check.** Include one bad file of each supported type. Verify per-file feedback and totals, then compare a clean scan, a cancelled scan and a worker failure.

## A06 · Expose collision participation per map layer

**Medium priority · SYS-045, SYS-053, SYS-054.** Newly created empty layers have collision disabled. The editor offers placement stamps, but the [resolver](../../crates/toki-core/src/assets/tileset.rs) skips disabled layers entirely.

**Recommendation.** Add a visible collision toggle and explain when a stamp has no effect. Preserve the defaults of existing maps. Keep visibility and collision independent so invisible barriers remain possible.

**Acceptance check.** Paint the same solid cell on a new layer with collision off and on. Hide the layer and verify that only the collision choice affects movement.

## A07 · Start terrain animation on the first map

**Medium priority · SYS-052, CORE-014, CORE-015, RUN-006, RUN-183.** On [direct entry into First Light](review.md#when-does-terrain-animation-start), the wave tiles held one image for all 11 samples. Retrying or arriving by ferry showed all four frames. The [runtime constructor](../../crates/toki-runtime/src/app.rs) supplies an empty clock. Registration occurs on [scene change and restore](../../crates/toki-runtime/src/app_scene_runtime.rs).

**Recommendation.** Register the initial map's animations before building its first batches. Scope playback by atlas and animation name so that two sources can both name a sequence “water” without sharing timing.

**Acceptance check.** Start directly on a map with two such sources and different frame counts. Stand still, cross a scene boundary and reload a save. Verify both sequences against the editor and their own timing at each stage.

## A08 · Preserve settings when duplicating a definition

**Medium priority · SYS-060, EDIT-103, EDIT-104.** [Duplicate](../../crates/toki-editor/src/ui/entity_editor/dialogs.rs) fills in names and category. The [creation path](../../crates/toki-editor/src/ui/panels/entity_editor/io.rs) builds a fresh definition. A creature that took time to configure loses its clips, stats, tags and collision settings in the copy.

**Recommendation.** Copy the selected saved definition with new names. If a modified source is open, offer to copy the pending edits or the saved file. Keep the existing new-definition flow for a blank template.

**Acceptance check.** Duplicate a creature with custom grounding, clips, audio and AI. Compare all fields except the chosen identity fields, edit the copy and confirm the source file is unchanged.

## A09 · Keep references valid through a spawn point edit

**High priority · SYS-072, SYS-073, SYS-077, EDIT-134, CORE-037.** An [anchor edit](../../crates/toki-editor/src/ui/inspector/domain_inspectors/scene_anchor.rs) replaces or removes the anchor alone. The entry and incoming scene-switch actions can retain the old name. The next load can then fail.

**Recommendation.** List affected entry and rule references before renaming or deleting a point. Offer a single reversible rename across affected scenes. Require a replacement or explicit confirmation for deletion of a referenced point. Include graph drafts when searching for references.

**Acceptance check.** Use two incoming rules, including a parked draft, and a local player entry. Rename, save, reopen and traverse both routes. Undo and check all original names. Verify cancellation leaves every scene intact.

## A10 · Make the player entry decision visible

**Medium priority · SYS-074, CORE-031, EDIT-137.** The [editor overlay](../../crates/toki-editor/src/scene/overlays.rs) suppresses the extra entry sprite when a placed player exists. The [loader](../../crates/toki-core/src/game/transition.rs) skips that placed player and instantiates the entry. The current warning mentions only preview suppression.

**Recommendation.** Keep load precedence for existing scenes and identify which player will actually enter play. Offer to keep the entry or the placed player when creating a conflict. Make the selection reversible.

**Acceptance check.** Use visibly different definitions and positions. Compare the warning, preview world and launched game for each choice, then undo and reopen the pre-existing scene.

## A11 · Prevent scene name collisions after deletion

**High priority · SYS-064, EDIT-009, EDIT-115.** [Add Scene](../../crates/toki-editor/src/ui/editor_ui_hierarchy_panel.rs) uses the scene count plus one. With Scene 1 and Scene 3 remaining after a deletion, that produces a second Scene 3. Name-based lookup and the conventional save destination can become ambiguous.

**Recommendation.** Choose the first unused scene name at or above the suggestion. Check registered names, resolved files and pending unsaved scenes. Surface any existing duplicates before writing.

**Acceptance check.** Delete the middle scene, add two scenes and save. Check unique names and file paths, preserved contents of the old Scene 3 and an unambiguous active selection after reopening.

## A12 · Align the entity schema and reader

**High priority · DATA-012, DATA-033, DATA-096, DATA-124 through DATA-131, SYS-012.** The [entity schema](../../crates/toki-schemas/schemas/entity.json) leaves description and tags optional. The [reader](../../crates/toki-core/src/entity/definition.rs) requires both. It also accepts the older entity_type spelling where the schema expects category. The [file comparison](formats.md) also found that a missing or null movement sound passes the schema and fails decoding. An unknown profile string or negative hearing radius can pass through the same gap.

**Recommendation.** Default missing descriptions and tags to empty on read. Treat omitted or null movement cues as silence and check enum names and integer ranges. Recognize supported legacy spellings in the import check and write the current spelling on save. Add shared positive and negative fixtures at the schema and reader boundaries.

**Acceptance check.** Omit each optional field individually and together, then use a legacy category. Repeat with an omitted cue, invalid profile and negative radius. Check validation, instantiation and round trip. A genuinely missing category or required rendering block should still fail.

## A13 · Define what Can Move controls

**High priority · SYS-080, CORE-042, EDIT-106.** Disabling the field still allowed WASD movement in the [one-step comparison](review.md#what-does-one-movement-step-mean).

**Recommendation.** Apply the field to ordinary input and AI movement. Keep deliberately scripted teleports possible. Decide whether scripted velocity represents forced displacement or voluntary movement. Warn on older definitions that combine a movement profile or AI with the disabled field.

**Acceptance check.** Toggle the field during an input sequence and an AI pursuit. Verify stopping and resumption, no stale fractional step, and the agreed behavior for a teleport and scripted velocity.

## A14 · Use a playable default movement speed

**High priority · EDIT-105, CORE-043.** The current new-actor speed of 100 is measured per standard step. The [one-step comparison](review.md#what-does-one-movement-step-mean) illustrates the resulting travel. Existing content often uses much smaller values.

**Recommendation.** Initialize newly authored moving actors at 2 pixels per standard step and label the units in both editors. Show the approximate pixels per second alongside the field. Preserve existing file values.

**Acceptance check.** Create a character, apply one second of cardinal input and compare its travel to the displayed rate on an open map. Reopen an existing definition with speed 100 and check the stored rate is unchanged.

## A15 · Prevent crossing thin obstacles in a long step

**High priority · SYS-083, SYS-084, SYS-092, CORE-049.** The [one-step comparison](review.md#what-does-one-movement-step-mean) crossed an intervening solid prop. The [projectile path](../../crates/toki-core/src/game/combat.rs) also tests the endpoint for a hit. Long frame delays can produce large steps at ordinary speeds.

**Recommendation.** Check the path up to first contact for ordinary travel and projectile hits. Retain the explicit teleport path. Document the stopping position and tie-breaking for simultaneous contacts.

**Acceptance check.** Cross one-tile walls, thin actors and diagonal corners at several speeds and frame deltas. Compare with short steps and confirm one collision onset or projectile hit per contact.

## A16 · Keep new AI actors on traversable ground

**Medium priority · SYS-099, CORE-085.** [RunAndMultiply](../../crates/toki-core/src/ai/run_and_multiply.rs) searches 16 pixels from each parent and checks other entities and the lower coordinate bounds. The candidate search can accept a location in solid terrain or beyond a map's right or bottom edge.

**Recommendation.** Derive offsets from the map's cell dimensions, check the candidate's actual grounded footprint and terrain before accepting it, and cancel the spawn if every candidate fails. Begin parent separation only after a successful spawn.

**Acceptance check.** Place pairs against each edge on a non-square grid. Block the first candidate with terrain and the second with a prop. Verify a later legal location wins, then close every opening and confirm the pair stays eligible for a later attempt.

## A17 · Apply health bounds across an entire batch

**High priority · SYS-093, SYS-094, CORE-071 through CORE-074.** [Queued healing](../../crates/toki-core/src/game/stat_effects.rs) caps each request against the value before resolution. Two heals that would each fill the missing health can together exceed base health. Multiple lethal changes can also record multiple death events even though despawn IDs are deduplicated.

**Recommendation.** Resolve bounded healing against the running value. Trigger death once on crossing from positive health to zero. Decide explicitly whether healing later in the same step can revive a defeated actor before removing it.

**Acceptance check.** From health 8 of 10 queue two heals of 5 and check for 10. Deal two lethal hits in one step and count death-rule rewards. Repeat with a heal between hits and compare with the agreed revival rule.

## A18 · Show which rule targets can resolve

**Medium priority · CORE-098 through CORE-102, EDIT-156.** The [target editor](../../crates/toki-editor/src/ui/inspector/rules_graph/shared_editors.rs) offers RuleOwner for scene rules. The [engine](../../crates/toki-core/src/game/rules/engine.rs) has no owner for them. The model also classifies dialog completion as contextual while the collector supplies only the dialog and outcome.

**Recommendation.** Derive target hints from the [actual participants](rules.md#trigger-context). Disable choices that can never resolve for the selected trigger. Explain optional participants such as a missing attacker and preserve unsupported values when loading older scenes.

**Acceptance check.** Compare options on start, terrain collision, interaction, death, tile entry and dialog completion. Export, reopen and inspect a scene containing an older RuleOwner selection.

## A19 · Explain which inputs reach a key rule

**Medium priority · RUN-007, RUN-008, CORE-090, CORE-111.** The rule model lists AttackPrimary, but [pressing Space](../../crates/toki-runtime/src/systems/game_manager.rs) creates a profile action. A key rule expecting AttackPrimary can remain silent while the attack plays.

**Recommendation.** Display physical bindings, held versus press behavior and unmapped logical keys in both rule editors. Provide a distinct way to react to a successful primary action. Keep direct core key injection and existing held-key rules compatible.

**Acceptance check.** Press, hold and release Space with and without a valid attack clip. Check action count, held key state, editor labels and rule output separately.

## A20 · Make graph execution order visible

**Medium priority · EDIT-148 through EDIT-153, EDIT-471, CORE-097.** A chain can pass through an action, another trigger and a condition. [Conversion](../../crates/toki-editor/src/ui/rule_graph.rs) keeps the first trigger and groups conditions ahead of all actions for that rule. A creator can read a different sequence from the drawn connections.

**Recommendation.** Preview the resulting ordered rule beside the graph. Warn on trigger crossings and on a condition downstream from an action. Show which rules share the selected node and which will change before editing a shared tail. The [shared-action experiment](review.md#which-graph-node-changes) demonstrates the current choice.

**Acceptance check.** Draw a cross-trigger path and a condition after an action. Compare the preview against exported JSON and recorded effects. Check a shared tail with two different priorities.

## A21 · Handle exceptional integer values in expressions

**High priority · CORE-132, CORE-136 through CORE-138.** [Integer division and absolute value](../../crates/toki-core/src/expression.rs) use ordinary signed operations. The minimum signed value divided by minus one has no representable result. The absolute value of that minimum is also outside the positive range. Inventory counts above the signed limit can appear negative in [value paths](../../crates/toki-core/src/value_path.rs).

**Recommendation.** Return an evaluation error with the failing operation and expression span for unrepresentable division, absolute value and inventory conversion. Keep documented saturation for the other arithmetic operators.

**Acceptance check.** Construct the minimum integer by subtraction, pass it through each boundary operation and read a count above the signed maximum. Verify a diagnostic and normal processing of subsequent rules in debug and release builds.

## A22 · Keep the last readable save

**High priority · SYS-125, SYS-126, DATA-053 through DATA-055.** An [overwrite in a temporary directory](review.md#can-a-successful-save-be-loaded) succeeded and left a slot too large for the same build to open. Writing directly to the file also exposes an existing slot to interruption.

**Recommendation.** Check the serialized byte size against the reader limit before replacing anything. Write and verify a temporary file in the save directory, then replace the slot atomically where the host permits. Report the reason for a rejected save to the player. Keep unrelated slots selectable if one has a metadata error.

**Acceptance check.** Start with a readable save. Attempt an oversized save and simulate an interrupted write. Confirm the original remains readable in both cases. Test a valid replacement and a separate corrupt slot.

**Implementation evidence.** DATA-053 now checks the encoded byte length and stages a complete synced file before replacement. The A22 recommendation for player-facing failure messages and the aggregate metadata API remains open.

## A23 · Make unsuccessful loads leave play intact

**High priority · CORE-144 through CORE-148, RUN-025, RUN-026.** A [failed load](review.md#can-a-successful-save-be-loaded) can update the scene registry before finding that the active room is unavailable. The player can encounter those changes after leaving the current room.

**Recommendation.** Build and validate the saved world in temporary state before replacing the current one. Include snapshots, tracked removals, camera, entity definitions and the entry point. Keep the existing visit and room templates available for recovery.

**Acceptance check.** Try a missing active scene, a missing entry definition and a bad spawn point. Compare all stored scenes, tracked keys, active entities, progress and current player before and after each failure. Verify a later valid load works.

**Implementation evidence.** CORE-146 now stages scene changes before activation. Regression tests compare the registry, tracked IDs and live state after missing room, missing definition, missing anchor and legacy restore failures. Owner review remains open.

## A24 · Separate projects with the same folder name

**High priority · SYS-132, RUN-022, DATA-057.** The [save root resolver](../../crates/toki-runtime/src/app_lifecycle.rs) uses only the last component of the project path under a given base. Two games named Demo under different parent directories share slots and preferences. Renaming a folder can also hide existing saves.

**Recommendation.** Assign a persistent identifier at project creation, preserve it in exports and offer a distinct identifier for a fork. Keep the existing directory readable for legacy projects and offer a copy when upgrading an existing save. Ask the owner to resolve conflicting origins.

**Acceptance check.** Create two projects named Demo, save to the same number in both, move one game and launch an export. Verify that each still sees its own progress and settings. Exercise an old directory with an ambiguous owner.

## A25 · Validate destination resources before activating a room

**High priority · SYS-079, SYS-120, RUN-016, RUN-017.** The [runtime scene coordinator](../../crates/toki-runtime/src/app_scene_runtime.rs) can accept a new simulation scene before loading its map. A resource error leaves the previous terrain in place while the new entities and rules are active. This follows the error path in the source.

**Recommendation.** Resolve required terrain and textures before activating the destination. On failure keep the current scene and its resources together, fade back and identify the missing destination asset. Apply the same rule to restored visits.

**Acceptance check.** Remove a required destination map and attempt a switch and a load. Check the visible map, player, rules, collision surface and camera together. Restore the asset and try again.

## A26 · Finish a scene switch when audio fails

**High priority · SYS-120 through SYS-122, RUN-021.** A [failing audio sink](review.md#what-if-music-cannot-start-at-the-swap) left the transition active and requested the same swap repeatedly. Simulation stays gated while the controller is active.

**Recommendation.** Commit the outcome of the scene change independently of music startup. Complete the fade in silence if necessary, release the simulation gate and report the track error once. Keep any later audio retry separate from scene activation.

**Acceptance check.** Inject failure on every play attempt, then on the first attempt only. In each case verify one swap, a visible scene, resumed input and no repeated entry effects. Also test a rejected scene switch with failing fallback music.

## A27 · Enforce authored reply conditions

**High priority · SYS-136 through SYS-139, EDIT-164, CORE-158.** An [option requiring a missing flag](review.md#which-conversation-conditions-take-effect) could still reach its named ending. Creators can attach a cost or quest prerequisite to the reply and reasonably expect it to work.

**Recommendation.** Derive displayed choices and input targets from one evaluation of their conditions and recheck on activation when simulation can continue. Hide failing choices by default. Require a fallback or allow dismissal when no choice passes. Warn on imported choice or branch node predicates until their own semantics are defined. Flag existing conversations that will behave differently.

**Acceptance check.** Gate the first of three choices by an item. Verify keyboard and pointer select the correct remaining options. Gain or spend the item while a non-gating dialog is open, then test a conversation with no permitted choice and cancellation disabled.

## A28 · Make Back consistent with Cancel

**Medium priority · SYS-140, SYS-142, CORE-163.** On a cancellable end, [Back can emit the end's outcome](review.md#which-conversation-conditions-take-effect) and run a gameplay rule. Selecting Cancel closes without the outcome.

**Recommendation.** Use Back to cancel without an outcome on every cancellable narrative node. Keep Back inert when cancellation is disabled. Document the change for games that rely on dismissal to grant rewards.

**Acceptance check.** Attach a reward to an end. Confirm it once, use Back in a fresh run and then select Cancel. Only the explicit primary confirmation should grant the reward.

## A29 · Diagnose automatic dialog paths that never display a message

**Medium priority · SYS-134, CORE-151, CORE-159.** A valid conversation can close when a long automatic path reaches the [iteration limit](review.md#which-conversation-conditions-take-effect). The current validator also permits a reachable branch cycle with no visible node.

**Recommendation.** Keep bounded traversal, warn on unconditional cycles and paths reaching the bound during authoring, and identify the dialog and last node when the runtime stops for that reason. Allow cycles that pause for player input.

**Acceptance check.** Compare 63 and 64 automatic branches, a self-loop, a flag-dependent escape and a player-controlled repeat conversation. Check the warning locations and runtime diagnostics.

## A30 · Check scenes against the same examples in both readers

**High priority · SYS-012, DATA-064 through DATA-067, DATA-132 through DATA-136, DATA-141.** The [sample comparison](review.md#does-a-validated-scene-load) found playable scene shapes that fail the schema and flag writes that pass validation but fail decoding.

**Recommendation.** Reuse fixtures covering every rule variant, optional entity fields, current editor output and older supported spellings in both the schema and Rust reader tests. Retain the recently added support for omitted collision boxes. Cover null animation controllers, drop shadows, duplicate kind aliases and unknown kinds. Specify whether bare flag literals should be migrated or rejected. Identify intentional import-only forms in diagnostics.

**Acceptance check.** Decode, validate and round-trip every shipped example scene plus all positive and negative fixtures. Compare the exact field and reason for each expected rejection. Include new cases in both checks when a rule variant is added.

## A31 · Confirm the highlighted menu button

**High priority · CORE-167 through CORE-170, SYS-150.** On a [freshly opened default inventory](review.md#which-menu-button-will-confirm-use), the displayed Back button and the item addressed by Confirm differ until selection moves.

**Recommendation.** Use one resolved selectable item for drawing, navigation and confirmation. Fall back to the first button when the remembered index is unavailable and leave buttonless screens without a selection.

**Acceptance check.** Enter the default inventory and press Confirm immediately. Check that it returns to pause with empty and nonempty lists. Repeat with labels before the first button and compare keyboard and pointer activation.

## A32 · Keep every menu action reachable

**Medium priority · CORE-175 through CORE-177, RUN-040.** The [content height calculation](review.md#which-menu-button-will-confirm-use) can place buttons below the presented viewport. Expanded inventories and many dialog choices can exceed available height even when the height request is small.

**Recommendation.** Constrain panels to the presented viewport, allow scrolling through long content and bring the active button into view. Use the same scrolled coordinates for pointer targets and preview. Preserve authored spacing on displays where it fits.

**Acceptance check.** Resize during an open menu with a long inventory and a dialog with ten choices. Reach the final entry by keyboard and pointer in a small window. Verify each hitbox stays aligned.

## A33 · Check surface names and the pause root

**Medium priority · EDIT-179, EDIT-180, CORE-164, CORE-165.** A confirmation and screen can share a target ID. The [runtime](../../crates/toki-core/src/menu/controller.rs) prefers the confirmation. Deleting the final screen can leave an empty root whose stack gates play while no menu view is available.

**Recommendation.** Validate screen and confirmation names as one namespace on create, rename and import. Offer an explicit option to disable pausing or require a valid root. Leave gameplay usable if a project has no usable pause screen.

**Acceptance check.** Attempt cross-kind duplicates and a conflicting normalized rename. Import an empty screen list and an unknown root. Verify an actionable diagnostic and that Escape cannot leave the player behind an invisible pause menu.

## A34 · Focus and activate the frontmost enabled widget

**High priority · SYS-165, CORE-196 through CORE-199.** [Keyboard activation](review.md#which-widget-receives-the-action) can emit a disabled button's event or target an older focused layout behind the current one. The pointer path checks enabled state and drawing order.

**Recommendation.** Skip disabled entries during focus traversal and recheck visibility, enabled state and stacking order at activation. Keep a single active keyboard target and make returning focus to a lower layout explicit when an overlay closes.

**Acceptance check.** Disable a focused control between Tab and Enter. Show and hide two overlapping layouts in both ID orders. Verify the same actionable control is targeted by click and confirmation.

## A35 · Map authored UI clicks once

**High priority · RUN-036, RUN-046.** The [coordinate comparison](review.md#which-widget-receives-the-action) shows the viewport origin being subtracted twice on the way from a window click to an authored widget. A visible control at the edge can be unreachable.

**Recommendation.** Pass the original surface point to the authored UI conversion and reserve viewport-local points for menu hit testing. Keep rejection of clicks in the margins.

**Acceptance check.** Verify logical points (8, 8) and (50, 50) in the 800 by 600 example. Repeat after resize, with top and side margins, fractional fit and window fill. Hit the visible buttons and reject clicks outside them.

## A36 · Give named UI events a destination

**High priority · SYS-152, SYS-166, RUN-047.** Both authored widget events and menu commands reach a [pending list](../../crates/toki-runtime/src/runtime_menu.rs). I found no drain into gameplay in the runtime. An authored EmitEvent can therefore accumulate without changing the game.

**Recommendation.** Add a documented rule trigger for declared UI event IDs. Drain each event once in order at a defined simulation boundary. Decide how non-resuming menus should handle events while play is gated. Limit pending events and report dropped or unhandled IDs.

**Acceptance check.** Emit the same ID twice from a widget and once from a menu. Verify the intended rule count and order, no duplicates next tick and bounded queue behavior during an extended pause.

## A37 · Keep slider steps inside the track

**Medium priority · CORE-191, EDIT-199.** A legal step can produce [120 percent](review.md#what-values-can-a-slider-show) and extend the fill past the end. Clicking a layout slider emits its event but does not itself assign a new bound value.

**Recommendation.** Constrain the quantized result to the unit interval and make both endpoints reachable for steps that do not divide 100. Describe the existing event-only behavior in the inspector. Decide separately whether to support direct adjustment.

**Acceptance check.** Test steps 0, 5, 30, 60 and 100 at zero, intermediate values and full scale. Verify the fill and label agree, never exceed the track and can reach both ends.

## A38 · Make saved UI layouts loadable and checkable by the same tools

**High priority · SYS-157, DATA-080, DATA-137 through DATA-139, DATA-142, EDIT-202 through EDIT-204.** The [schema and UI reader](review.md#what-values-can-a-slider-show) support different widget kinds and optional fields. The [draft writer for project save and play](../../crates/toki-editor/src/editor_app/runtime.rs) goes directly to disk, bypassing the explicit layout save checks.

**Recommendation.** Align schema fields with the runtime types and serializer, and share the semantic checks across explicit save, project save and play. Preserve invalid work in a separate editable draft without overwriting the last valid playable layout.

**Acceptance check.** Create each editor widget, save, validate and load it in play. Try duplicate IDs and invalid gates through all three save paths. Check the original playable file, recovery of the draft and the reported widget ID.

## A39 · Assign unique IDs to duplicated widget subtrees

**Medium priority · EDIT-196, EDIT-202.** The [duplicate operation](../../crates/toki-editor/src/ui/panels/ui_editor.rs) assigns an ID to the copied container but retains child IDs. Duplicating a populated grid can immediately violate the editor's uniqueness check.

**Recommendation.** Allocate new IDs throughout the copied subtree against all IDs in the layout. Preserve binding keys and event IDs because they can intentionally be shared.

**Acceptance check.** Duplicate a grid with nested children twice. Verify unique widget IDs across both copies and unrelated parents, independent selection and a clean explicit save.

## A40 · Propagate flag renames by identity

**High priority · SYS-168, EDIT-206, CORE-201.** The [project inspector](../../crates/toki-editor/src/ui/inspector/project/mod.rs) pairs the old and new declaration lists by position. Removing the first declaration can look like several renames. Only direct fields in loaded scene rules and the current conversation draft are visited.

**Recommendation.** Apply reference updates only to an explicit rename. Report references affected by deletion separately. Check expressions, UI bindings, rule drafts and unopened conversation files. Preview changes and group them into one undoable operation.

**Acceptance check.** Define flags A, B and C, remove A and verify B and C keep their original meaning. Then rename B and check typed fields, expressions, unopened content and undo. Leave string literals containing the same letters untouched.

## A41 · Keep gameplay and presentation defaults in an exported game

**High priority · SYS-174, SYS-184, EDIT-218, RUN-056 through RUN-058.** In the [relocated export comparison](review.md#what-changes-in-a-relocated-export), Starfall Ferry lost the default retries flag and changed fade duration and menu typography. Bellwake lost all 24 initial declarations and its conversation theme override. NewProject changed from remembering visits to resetting rooms.

**Recommendation.** Read the mounted project's runtime settings before constructing the world and presentation systems. Define field precedence for explicit bundle overrides and local player settings. Keep version 1 bundles readable. Include the chosen startup map if export is intended to reproduce editor play on multi-map scenes.

**Acceptance check.** Export, relocate and start a project with nondefault flags, persistence, UI theme, dialog override, transition duration and a selected second map. Compare with direct play before any saved preferences, then repeat with a player override. Check the first rule evaluation as well as serialized values.

## A42 · Resolve launch paths before changing directory

**High priority · SYS-171 through SYS-175, RUN-059.** The [relative project test](review.md#what-changes-in-a-relocated-export) resolved metadata, changed directory and then searched for the same relative project under itself.

**Recommendation.** Resolve project and pack arguments relative to the original launch directory. Keep an absolute content root throughout startup and subsequent scene changes. Continue resolving bundled relative paths from the configuration location.

**Acceptance check.** Compare relative and absolute project arguments, paths containing spaces, an explicit relative pack and a relocated executable. Verify identical scene discovery, map, audio and texture selection.

## A43 · Preserve the last successful export

**High priority · SYS-181, EDIT-214, EDIT-215.** The [exporter](../../crates/toki-editor/src/project/export.rs) removes the destination tree before copying the executable and notices or building the new archive. A later error can leave a partial replacement. The notice lookup also depends on the compile-time source directory being present.

**Recommendation.** Build and validate a sibling staging directory first. Replace only a recognized previous export, preserving other files and requiring a deliberate choice for an unrelated directory. Resolve notices from installed application data or embedded resources so exporting works away from the build machine.

**Acceptance check.** Export twice, interrupt the second attempt at each output phase and compare the earlier working bundle. Verify a foreign directory survives. Repeat a clean export on an installation without a source checkout.

## A44 · Show what will ship in a bundle

**High priority · SYS-182, EDIT-216.** The [file collector](../../crates/toki-editor/src/project/export.rs) includes regular project files regardless of their role. Scratch notes, previous exports elsewhere under the project and unrelated content can become part of a distributed game.

**Recommendation.** Provide a reviewable file list and documented inclusion rules for runtime content plus explicit additional files. Exclude local project tooling and other exports by default. Keep a way to include game-specific assets unknown to the engine.

**Acceptance check.** Add a scratch note, a previous bundle, an unreferenced art source and an explicitly included custom file. Compare the preview with the final manifest and check that all game dependencies still resolve.

## A45 · Make launch failures actionable

**High priority · SYS-176, SYS-177, RUN-063 through RUN-066.** A bad file can replace its whole preload group with an empty list in loose play. An invalid scene request can lead to the fallback world. In the [failed window test](review.md#what-does-a-failed-window-launch-report), the runtime logged a fatal error and exited successfully.

**Recommendation.** Identify the failed file and affected group. Reserve sample actors for an explicit demo launch. Keep unaffected groups available to diagnostics, return a failure status on a failed game launch and show a useful message in the editor.

**Acceptance check.** Try a nonexistent scene, one invalid dialog among two valid ones, missing terrain and a failed window initialization. Verify the cause, process result and editor feedback. Check that a valid playerless scene stays playerless.

## A46 · Show the effective startup duration

**Medium priority · SYS-188, EDIT-220, RUN-050, RUN-075.** The [project inspector](../../crates/toki-editor/src/ui/inspector/project/splash.rs) accepts zero through the full unsigned range. The [community runtime](../../crates/toki-runtime/src/app_splash.rs) clamps these values to 3 through 10 seconds and warns when asked to suppress branding.

**Recommendation.** Keep the community policy. Show the effective duration and permitted range in the inspector and document the result of the legacy branding argument. Preserve a stored out-of-range value until the creator deliberately edits it.

**Acceptance check.** Open projects containing 0, 4,500 and 12,000 ms. Compare the displayed effective duration with the launched and exported games. Check that opening and closing an unchanged project preserves its stored request.

## A47 · Keep player overrides separate from untouched defaults

**High priority · SYS-131, RUN-027, RUN-108, RUN-116, DATA-057.** The [settings snapshot](../../crates/toki-runtime/src/app_runtime_persistence.rs) saves and restores the entire mixer and display. Changing just the volume also preserves the old project resolution, timing mode and display effects. Later project edits can appear to have no effect on a familiar game.

**Recommendation.** Persist only settings the player changed. Provide a visible way to reset one section or all settings to project defaults. Treat an old full snapshot as a legacy override and offer reset without changing slots.

**Acceptance check.** Change only music volume and close the game. Update the project's resolution and simulation mode. The next launch should pick up both project changes and the chosen volume. Exercise reset and migration from a version 1 file.

## A48 · Make viewport controls predict the result

**Medium priority · EDIT-223, DATA-093, RENDER-018, RUN-105 through RUN-107.** The [inspector](../../crates/toki-editor/src/ui/inspector/project/display.rs) accepts fit values up to 500 percent. [Layout](../../crates/toki-runtime/src/viewport/layout.rs) stops at 100. Scale and fill ranges also differ between the editor and the [player menu](../../crates/toki-runtime/src/app_runtime_display_settings.rs). Cycling modes in play discards a previously adjusted value.

**Recommendation.** Limit the fit control to its effective range. Show the effective scale and visible world dimensions for the selected window. Preserve custom project values while a player explores other modes and avoid silently rewriting old projects.

**Acceptance check.** Compare an old 180 percent fit, a 12x fixed scale and a 250 percent fill zoom in the inspector and runtime. Revisit each mode after a temporary change and verify the displayed and effective values.

## A49 · Allow a game to run without an audio device

**High priority · SYS-219, RUN-117.** An [unavailable output](review.md#which-music-is-playing) produces a construction error. The app builder expects successful audio initialization even for a game with no audio assets.

**Recommendation.** Continue with a silent audio backend after reporting the device failure. Keep the same timing and transition semantics for games with and without sound. Distinguish device failure from invalid content.

**Acceptance check.** Launch an audio-free and a music-enabled game with no output device. Reach the world, cross scenes, adjust volume and save. Repeat with a valid device and verify that music starts.

## A50 · Use one audio inventory for authoring and play

**High priority · SYS-214, EDIT-228 through EDIT-231, RUN-118 through RUN-121.** The [audio comparison](review.md#which-music-is-playing) shows how a selected nested cue can disappear and how two files can occupy the same sound ID.

**Recommendation.** Use a shared discovery function for all pickers, runtime and export checks. Preserve unique top-level IDs and represent nested entries with relative paths. Diagnose duplicate stems and retain an unambiguous legacy reference when possible.

**Acceptance check.** Compare all inventories with a nested clip, equal stems under different subdirectories and an OGG and WAV sharing a stem. Launch directly and from an export. Verify that every offered ID resolves to the same file or carries an explicit diagnostic.

## A51 · Decide which track a music rule replaces

**Medium priority · SYS-122, SYS-222, RUN-018, RUN-019, RUN-127 through RUN-129.** [Scene music and a rule track](review.md#which-music-is-playing) can continue simultaneously. The fallback track uses a negative linear amplitude.

**Recommendation.** Route PlayMusic through the scene music controller as an override lasting until a later music request or scene change. Allow deliberate layering only through an explicit control. Retire the silent fallback request or give the demo a documented positive gain. Flag projects already relying on the two streams.

**Acceptance check.** Start a scene track, trigger a rule twice and visit rooms with the same, different and absent tracks. Verify active handles through the fades and check the demo separately.

## A52 · Preserve audio on a failed replacement

**High priority · SYS-225, RUN-021, RUN-125, RUN-130.** An unknown replacement can [clear an exclusive channel](review.md#which-music-is-playing) and still report success. The transition controller can then remember a track that never started.

**Recommendation.** Resolve and prepare a replacement before stopping the previous track. Return distinct outcomes for a missing ID, a decode error and a successful start. Coordinate the scene fallback with A26 so a failed sound never strands the player in a fade.

**Acceptance check.** Try an unknown ID and a corrupt supported file on an active exclusive channel. Verify the current track survives a failed rule request. Try both while entering a scene and verify the resulting scene, fade, active track record and log.

## A53 · Make equal-depth sprite ordering repeatable

**Medium priority · SYS-227, RENDER-032, RENDER-033.** The [two-actor comparison](review.md#how-are-equal-depth-sprites-ordered) produced both possible drawing orders with the same positions and layers.

**Recommendation.** Keep ground contact and layer as the first two keys. Use an explicit, stable final key such as the entity ID shared by both hosts. Document how creators can force an order and review scenes relying on ambiguous overlap.

**Acceptance check.** Reconstruct, save, reopen and switch into a scene with overlapping static, animated and projectile artwork. Verify the same order in every run and check that changing render layer still works.

## A54 · Preserve both sides of a shared terrain texture

**High priority · SYS-046, SYS-233, RENDER-006, RENDER-052.** With the same texture on both sides of the sprite pass, the [GPU readback](review.md#can-one-texture-draw-on-both-sides-of-the-player) lost the first batch of geometry.

**Recommendation.** Keep geometry ranges separate from texture identity. Reuse the image while retaining distinct lower and upper vertices, including repeated uses of the same key within one pass. Preserve painter order when combining ranges.

**Acceptance check.** Add a pixel test using one atlas for ground and canopy with an actor between them. Compare direct and indexed textures, alternating orders, chunk changes and animated frames. Require the correct visible pixels in both hosts.

## A55 · Define the reference for palette effects

**Medium priority · SYS-241, RENDER-073, RENDER-077, RENDER-078.** [Pixel readback](review.md#which-colors-does-quantize-4-use) shows that the CPU color helper and the GPU path can select different colors from the same input. A larger palette introduces a second difference in RGB-distance mode.

**Recommendation.** Define Quantize 4 as the first four swatches and show those swatches in the selector. Make a CPU comparison account for the configured texture transfer function. Review any intended change to existing rendered colors using representative projects.

**Acceptance check.** Compare a reference ramp, saturated primaries, exact palette hits and an eight-slot palette on each supported target format. Read shader output and allow for rounding in the selected color space. Include the editor's final presentation blit.

## A56 · Refresh previews when their content changes

**Medium priority · SYS-242, RENDER-079, EDIT-234.** I compared keys from the [preview helper](../../crates/toki-core/src/indexed_presentation.rs). Vignette strengths 0 and 95 returned identical keys. A mode change produced a different key. The [file preview cache](../../crates/toki-editor/src/rendering/preview.rs) can also return a prior result for an updated image at the same path.

**Recommendation.** Include all rendered effect parameters and the active palette colors in preview identity, and invalidate cached file previews when their sources are saved or reloaded. Retire obsolete preview registrations to bound the number of GPU resources retained while editing.

**Acceptance check.** Keep one preview open while changing vignette strength, editing a palette in place and replacing source pixels. Compare repeated changes with a clean reopen and record texture counts over a long editing session.

## A57 · Register project fonts for named scenes

**Medium priority · SYS-243, RUN-141, EDIT-236.** The [runtime resume path](../../crates/toki-runtime/src/app_lifecycle.rs) uses a scene-specific texture reload when a scene is active. The [conventional project loader](../../crates/toki-runtime/src/systems/rendering.rs) registers project fonts in the other branch. The editor registers families on a project path change. This finding comes from source inspection.

**Recommendation.** Register project fonts at content-root initialization independently of the selected scene, with clear fallback diagnostics for unreadable fonts. Refresh editor registration on an asset reload.

**Acceptance check.** Use a distinctive font absent from the system. Compare editor preview, direct named-scene launch, scene change, reload and a relocated bundle. Remove the font in a disposable copy and verify legible fallback.

## A58 · Protect unsaved work on exit

**High priority · SYS-253, EDIT-029, EDIT-250, EDIT-251.** In the [window handler](../../crates/toki-editor/src/editor_app.rs) and [File menu](../../crates/toki-editor/src/ui/menus.rs), window close and File Exit can end the session directly. Escape can ask for confirmation, but Yes also skips project save. A creator can have work in a parked tool as well as a dirty project.

**Recommendation.** Collect dirty documents across tools on all exit routes and before replacing the project. Offer Save, Discard and Cancel. Leave the session open on a cancelled file chooser or any failed save and identify which documents still need attention. Preserve Escape's existing tool-specific cancellation behavior.

**Acceptance check.** Leave a changed project, map and sprite in different tabs. Exercise each quit route, project replacement, Cancel, a failed write and a successful save followed by reopen. Verify that clean projects can close immediately.

## A59 · Keep editing shortcuts out of text entry

**Medium priority · EDIT-026, EDIT-257.** The [editor event path](../../crates/toki-editor/src/editor_app.rs) uses the UI integration's repaint response and continues dispatching keyboard events. A recognized key in a focused text field can also reach the viewport or a command handler. The dispatch order is visible in source. The impact depends on the active tool and focus.

**Recommendation.** Reserve editing and navigation keys for the focused text control or modal dialog first. Define which window shortcuts work globally. Keep ordinary tool shortcuts available when the canvas has focus.

**Acceptance check.** Use Delete, Ctrl+Z, Ctrl+V, Escape, plus and minus in a text box while a scene object is selected. Compare selection, history, viewport and exit state with the same keys on the canvas.

## A60 · Refresh a stationary scene after a debug toggle

**Medium priority · EDIT-279, EDIT-282.** [The F4 state check](review.md#when-does-the-editor-preview-follow-input) changed the debug flag without scheduling a new scene image. On a static map the creator can have to move the camera to see the result.

**Recommendation.** Request a scene render on a debug change. Use the same lightweight refresh after inserting test entities. Retain the prepared terrain when only the overlay changes.

**Acceptance check.** Let a map with no animated tiles become idle. Toggle F4 twice, waiting for the next presentation each time. Verify the immediate appearance and disappearance of debug geometry without moving the camera. Verify that terrain buffers remain reusable.

## A61 · Keep the scene point under the drag cursor

**Medium priority · SYS-258, EDIT-263.** [The camera tests](review.md#when-does-the-editor-preview-follow-input) reproduced displacement errors with a scaled panel and lost movements from small pointer deltas.

**Recommendation.** Convert drag positions through the viewport display transform. Accumulate fractional motion or measure from the start of the drag before rounding. Retain the configurable speed multiplier and the existing zoom steps.

**Acceptance check.** At unit pan speed, drag from a marked point in a native, enlarged and letterboxed view. Compare many small updates with a single displacement at the same endpoint, including negative movement. Expect agreement within one world pixel.

## A62 · Open projects from an installed editor

**High priority · SYS-272, CORE-225, EDIT-283, EDIT-284.** The [working-directory comparison](review.md#which-files-does-a-fresh-editor-need) found that Starfall Ferry reached the editor's scene list only with three sample asset files alongside the launch directory. This can prevent a new installation from opening a working game.

**Recommendation.** Initialize empty preview targets independently of sample content. Resolve project assets relative to the opened project and keep the sample loader available to callers that explicitly request it. Report partial activation in the UI and retain the prior project on failure. Coordinate installed runtime and notice lookup with A43.

**Acceptance check.** Start a portable build and an installed build from clean directories without the source tree. Create an empty game, open Starfall Ferry, switch scenes, edit a map and launch and export the game. Repeat after moving the installation and the project independently.

## A63 · Release the worker slot after an unexpected stop

**Medium priority · SYS-270, EDIT-287.** [The stopped-worker test](review.md#what-ends-a-background-operation) left the task running indefinitely from the UI's perspective. The user could no longer start a validation or export.

**Recommendation.** Treat a disconnected channel without a terminal result as a failed operation, collect the worker and make the slot available again. Ensure the UI polls until a terminal update even on an otherwise idle screen.

**Acceptance check.** Stop a worker after one progress message, withhold further pointer and keyboard input and observe a single failure report. Start another job successfully. Compare normal completion and cancellation to guard against duplicate messages.

## A64 · Make release identities and artifacts unambiguous

**High priority · SYS-277, SYS-282, SYS-283, RUN-169, RUN-170, RUN-175.** [The packaging checks](review.md#what-identifies-the-packaged-build) found a missing branch version and no mode correction in the portable tar step. Windows strips a character even from a bare version tag accepted by the version check. Staging debug and release executables under the same name leaves one version per platform.

**Recommendation.** Derive a single checked version for all platforms. Set and verify executable modes in the Linux staging directory. Decide whether to distribute debug builds separately with recognizable names or only ship release builds.

**Acceptance check.** Exercise a branch, a v-prefixed tag, a bare matching tag and a mismatch without publishing. Extract the packages in a fresh directory, check version fields and modes and compare the final release file list with the chosen policy.

## A65 · Keep local release execution local

**High priority · SYS-275, SYS-277, RUN-177.** [The local release recipes](../../Justfile) describe local execution without pushing. The [workspace release configuration](../../Cargo.toml) sets push to true. The execute recipe passes --no-publish and supplies no explicit push override. I inspected the settings without invoking an actual release.

**Recommendation.** Make the local execution recipe explicitly disable pushing, and keep remote publication a separate deliberate step. Distinguish Git operations from publishing crates in the recipe descriptions.

**Acceptance check.** In an isolated clone with a disposable local remote, inspect the dry-run plan and then exercise local execution. Verify the local commit and tag and compare remote references before and after the operation.

## A66 · Honor the chosen palette size policy

**Medium priority · SYS-287, RUN-179, RENDER-002, RENDER-094.** [The indexed image comparison](review.md#does-a-palette-size-preference-affect-recoloring) gave identical validation failures for Lenient and Interpolate. The creator can save a setting whose stated effect is absent in this path.

**Recommendation.** Validate indices against the source size, then apply the selected policy to mismatched ramps in a single shared path. For Interpolate, use the existing resampler. For Lenient, keep the canonical gray of a slot that has no target entry. Include both size and policy in the cache key.

**Acceptance check.** Use four-slot art with an eight-slot palette and the reverse. Compare all opaque and transparent pixels across preview, play and export. Verify that same-size artwork is unchanged.

## A67 · Keep saved sprite metadata valid

**High priority · DATA-115, DATA-118, DATA-140.** In the [codec comparison](formats.md) 17 of 23 atlas outputs and all 10 object sheet outputs failed their schema. A default truecolor atlas acquired a null palette. Object sheets acquired color fields outside their schema.

**Recommendation.** Continue reading both missing and null palette references. Omit a missing reference when saving. Describe the same mode, size and optional palette fields for both sheet types. Keep strict checks on unknown object fields so spelling mistakes remain visible.

**Acceptance check.** Save a legacy atlas, an indexed atlas with a named palette and both sorts of object sheet in the sprite editor. Reopen, validate and compare pixels, effective colors and metadata. Repeat for the starter content.

## A68 · Explain invalid map and palette data before use

**Medium priority · DATA-016, DATA-024 through DATA-026, DATA-032, DATA-113, DATA-119 through DATA-123.** [Direct checks](formats.md) accepted short cell arrays, arbitrary collision override keys and unsupported color counts at different stages. A legacy map can be readable yet fail the current format check.

**Recommendation.** Include a reader pass and semantic checks for dimensions, counts, collision indices, source names and palette cardinality. Identify supported legacy map imports separately. Resolve any legacy object migration before a converted map replaces the original.

**Acceptance check.** Diagnose a five-color palette, a one-cell map with no tiles and indices -1, 100 and oops. Verify legacy maps still open with unchanged placements and give an explicit migration result when saved.

## A69 · Keep map paint through layer edits

**High priority · SYS-041, EDIT-083, EDIT-089, EDIT-313, EDIT-320.** In a [disposable copy of Harbor](review.md#which-map-changes-reach-disk), adding a layer after painting replaced the new cell with the previous value. Saving then wrote the old tile. Resizing or hiding a layer produced the same replacement in a smaller fixture.

**Recommendation.** Keep one authoritative working map for paint, fill, layer edits, resize and save. If both copies are still needed, synchronize the cells and overrides together when finishing a stroke, before another operation reads the draft.

**Acceptance check.** Paint, fill and change a collision override. Add a layer, toggle visibility, resize to the east, save and reopen. Check cells and overrides after each operation, then repeat with undo and redo between edits.

## A70 · Choose how to edit a shared tileset

**High priority · SYS-041, SYS-048, EDIT-323 through EDIT-325.** The [shared tileset check](review.md#which-map-changes-reach-disk) wrote changed data to a new file beside the shared tileset but left the map pointing to the original. A later write failure can leave only half the change on disk.

**Recommendation.** Preserve the reference for an unchanged tileset. When the creator edits a shared set, offer an explicit choice between updating all users and making a private copy. Default to the private copy and update the reference with it. Validate both files before replacing either and preserve a recoverable pair on failure.

**Acceptance check.** Point two maps at one set. Rename a brush in one, choose each save option in separate runs and reopen both maps. Check names and references. Inject a failure between writes and retry with another map already using the proposed copy name.

## A71 · Undo an autotile removal as one change

**High priority · EDIT-095, EDIT-321, EDIT-322.** [Undo restored tile IDs](review.md#which-map-changes-reach-disk) that the edited tileset could no longer resolve.

**Recommendation.** Record the entry, occupied cells and affected selection together. Restore the tileset and map in the same history operation, then refresh both previews.

**Acceptance check.** Use one autotile in two layers. Remove it with clearing enabled, undo, render and save. Reload and verify all restored IDs resolve. Repeat with redo and with a cancelled removal.

## A72 · Sample the selected map layer

**Medium priority · SYS-044, EDIT-314 through EDIT-316.** Pick Tile reads layer zero even when the creator is working above it. The inspector can display a different layer's solidity beside that ID. The collision stamp control also appears in Fill even though only Brush uses it.

**Recommendation.** Pick from the active layer and identify that layer in the inspector. Label combined collision separately. Keep the current brush on an empty sample and show a short explanation. Hide the collision stamp control in Fill unless fill behavior is changed explicitly.

**Acceptance check.** Select two different IDs at the same coordinate, then an empty upper cell over a trigger. Compare the chosen brush, source layer, combined flags and available stamp control.

## A73 · Protect a map when starting another

**High priority · SYS-040, SYS-058, EDIT-307, EDIT-310, EDIT-323.** The [map selector](../../crates/toki-editor/src/ui/panels/map_editor.rs) guards dirty maps. The New Map button stays available and a successful new draft replaces the old one. An existing name can also reach the ordinary save path.

**Recommendation.** Offer Save, Discard and Cancel before replacing a changed draft. Check both asset filenames before creating a new pair and require an explicit choice to replace existing content.

**Acceptance check.** Start another map with a pending brush edit. Test all three choices, an existing map name and a preexisting tileset without a corresponding map. Compare the live draft and original files in each case.

## A74 · Preserve definition identity on rename and delete

**High priority · SYS-060, EDIT-102, EDIT-113, EDIT-333, EDIT-334.** [The two-file check](review.md#which-definition-does-the-editor-change) reproduced deletion of an existing definition after another definition was given the same name. The selection, filename and stored name can disagree.

**Recommendation.** Keep the ID fixed during ordinary editing. Provide a separate rename operation that checks for conflicts, shows affected references and updates the filename, stored ID, selection and dependent references together. Resolve deletion from the selected record's path. Refuse ambiguous deletion and show the conflicting files.

**Acceptance check.** Attempt to rename a to b with b already present and compare both files byte for byte. Then rename a to a free name used by a player entry, reload, place the definition and delete the renamed copy. Check that the other record and unrelated references survive.

## A75 · Make newly created actors available for placement

**Medium priority · CORE-018, EDIT-295, EDIT-330.** The [category comparison](review.md#which-definition-does-the-editor-change) found the suggested npc absent from the toolbox and prop under Decorations with runtime kind Npc.

**Recommendation.** Derive the available suggestions and placement groups from one category table. Show npc under Creatures. Preserve the existing meaning of prop in old games and ask whether new Prop should mean a static decoration. Clearly mark categories intended for runtime use only.

**Acceptance check.** Create one definition for every suggestion. Check its toolbox location or explicit reason for exclusion. Compare defaults, collision behavior and runtime kind for newly created and older projects.

## A76 · Protect definition drafts across editor views

**High priority · EDIT-301, EDIT-304, EDIT-331, EDIT-352, EDIT-356, EDIT-379.** Selecting another [browser row](../../crates/toki-editor/src/ui/panels/entity_editor/browser.rs) replaces the edit. The inspector can also write directly to the file while the definition editor has an older draft. Switching definitions in the animation panel can replace unsaved clips, and a stale definition save can overwrite a newer animation edit.

**Recommendation.** Route edits of the same file through a shared draft. Preserve pending work when switching rows or offer Save, Discard and Cancel. Detect an intervening disk update before writing a stale draft.

**Acceptance check.** Change a description, switch definitions and return. Change a sound from the inspector, save the original description and verify both fields survive. Repeat with an animation edit, an external edit and a write failure.

## A77 · Define a single health editing policy

**High priority · EDIT-302, EDIT-303, EDIT-337, EDIT-350.** The [three editing paths](review.md#three-ways-to-change-health) treat the legacy health value, base and current maps differently. An unrelated property edit can change the actor's current state. An unsigned value above the signed limit can also become a negative stat.

**Recommendation.** Use explicit maximum and initial health fields backed by the named stats. Import legacy health when needed. Preserve existing stat values and unrelated stats unless the corresponding field is edited. Check representable bounds before conversion. Decide separately whether reducing maximum health should clamp initial health.

**Acceptance check.** Start with maximum 10, current 6 and an unrelated stat. Change visibility alone in each view, then set the maximum to 15 and compare saved, reloaded and spawned values. Include legacy-only, stats-only and out-of-range records.

## A78 · Identify project palette overrides in the browser

**Medium priority · EDIT-298, EDIT-299.** A project palette that shares a built-in ID can appear under the built-in size while its own colors appear in the [inspector](../../crates/toki-editor/src/ui/inspector/domain_inspectors/palette.rs) with a built-in label.

**Recommendation.** Use the same resolved palette and source label in the browser, inspector and preview. Mark a project override explicitly and make its removal restore the built-in entry.

**Acceptance check.** Override a four-color built-in ID with eight colors. Compare the group, source, swatches and preview, remove the override and repeat.

## A79 · Preserve shared animation assets on save

**High priority · EDIT-359, EDIT-376 through EDIT-379, DATA-127.** Saving a timing change can delete another actor's frame names, reset tile properties and leave a clean draft with broken references. See the [three save experiments](review.md#what-happens-to-a-shared-animation-atlas).

**Recommendation.** Keep existing names and properties for unchanged cells. Allocate fresh, unique names for new cells, preserve aliases and leave unrelated entries alone. Validate both files before replacing either and restore the old pair on failure. Keep the draft dirty until both files are consistent.

**Acceptance check.** Change the player's idle duration in a copy of the starter. Reopen the player and villager and compare every position and tile property. Repeat with 27 distinct frames, a missing atlas and a failed second write. Check that the last good pair is recoverable.

## A80 · Check clips before saving a definition

**High priority · CORE-254 through CORE-256, EDIT-359, EDIT-360, EDIT-363, EDIT-378, EDIT-380.** The [authoring model](../../crates/toki-editor/src/ui/editor_ui_animation_authoring.rs) can accept names such as swim or both idle and Idle. The [instance loader](../../crates/toki-core/src/entity/definition.rs) recognizes 15 states without regard to case. A removed default, empty state or missing object origin can also leave no drawable pose.

**Recommendation.** Use the engine state parser for creation and save. Flag duplicate states, unrecognized names, missing defaults, unresolved frame names and invalid origins, with a choice to repair or keep editing. Preserve original values on import so the creator can fix an older project. Include the timing checks in A04.

**Acceptance check.** Try each mismatch on an actor and a decoration. Verify that errors identify the clip and frame and leave the previous files intact. After repair, instantiate each saved definition and compare its opening pose with the preview.

## A81 · Apply the animation display controls

**Medium priority · EDIT-373, EDIT-374.** The [toolbox](../../crates/toki-editor/src/ui/inspector/animation_editor.rs) stores preview zoom and grid visibility. The [preview](../../crates/toki-editor/src/ui/panels/animation_editor/preview.rs) fits the frame to its area and the [atlas](../../crates/toki-editor/src/ui/panels/animation_editor/atlas_grid.rs) draws the grid on every loaded image.

**Recommendation.** Offer fit and manual scale separately and honor the atlas grid switch. Label the destination of each control.

**Acceptance check.** Open a small frame, compare fit with 1× and 2× and toggle grid visibility twice. Check the image dimensions and overlay lines without changing frame coordinates or dirtying the clip.

## A82 · Keep separators safe in small panels

**Medium priority · EDIT-381, EDIT-494.** Inspection of the [layout](../../crates/toki-editor/src/ui/panels/animation_editor/mod.rs) found that dragging the list or sequence separator with less than 300 or 375 points of available width respectively can pass inverted bounds to a floating-point clamp. The preview has the same risk below 250 points of height. The [definition browser](../../crates/toki-editor/src/ui/panels/entity_editor/mod.rs) has the same width constraint at 375 points. Reachability depends on the surrounding panels.

**Recommendation.** Use a compact scrollable layout when minimum sizes cannot fit. Suspend resizing while the range is empty and retain the user's last usable split.

**Acceptance check.** Drag each separator just above, at and below its limit in an isolated panel. Resize back to a normal window and check that all controls remain reachable and the draft survives.

## A83 · Preserve sprite metadata during pixel edits

**High priority · SYS-030, EDIT-065, EDIT-439 through EDIT-443, DATA-017.** An unchanged image can lose animation definitions, imported group records, object aliases and palette size information. See the [sprite save comparisons](review.md#what-survives-a-sprite-save).

**Recommendation.** Update a copy of the loaded metadata. Keep all entries unrelated to the edit, including unoccupied cells, object spans, aliases, palette size, custom variants and previews. Require an explicit decision about dependent entries when a structural edit removes their positions.

**Acceptance check.** Round-trip pond, terrain, a sparse indexed sheet and an object sheet with aliases. Compare semantic metadata and play the animated terrain. Change one pixel and repeat. Remove a referenced cell and check the warning and recovery path.

## A84 · Separate sheet dimensions from grid visibility

**High priority · EDIT-426, EDIT-433, EDIT-434, EDIT-440.** Hiding the grid of a two-cell atlas produced a single entry on save. A single named entry can also hide the grid on load even if the image contains several cells.

**Recommendation.** Make the grid switch visual only. Track sheet geometry explicitly for naming, selection, paint bounds and save. Preview the effect of cell-size changes and flag incomplete cells before writing.

**Acceptance check.** Hide and restore the grid on one-name and multi-name sheets. Save after each toggle and compare dimensions, aliases, properties and selection. Check that intentionally flattening a sheet requires a separate action.

## A85 · Keep asset settings on their own canvas

**High priority · EDIT-032, EDIT-385, EDIT-433, EDIT-442.** Switching back to an indexed sheet after loading truecolor on the other side removed its mode and palette on save. The same shared state supplies terrain group information.

**Recommendation.** Keep authored mode, palette, expected size and terrain metadata per asset. Keep the tool and clipboard shared. Initialize a fresh asset's settings independently and mark metadata changes as unsaved.

**Acceptance check.** Open unlike assets, change one setting on each and repeatedly swap sides and layouts. Save in both orders. Reopen, inspect colors and groups and compare the other file after each write.

## A86 · Save a consistent sprite image

**High priority · EDIT-411, EDIT-416, EDIT-437, EDIT-438.** Saving a lift can persist the hole beneath the selection. A failed JSON write can also leave a new PNG paired with old metadata.

**Recommendation.** Resolve floating edits explicitly before save, export or replacement. Prepare and validate the PNG and JSON together and restore the old files if either replacement fails. Explain which file failed and keep pending work recoverable.

**Acceptance check.** Lift, move and save a pixel. Test commit, cancellation and keeping the draft open. Repeat with a paste and a failed metadata write. Compare disk and in-memory pixels, names and the modified indicator.

## A87 · Maintain sprite references across rename and removal

**High priority · EDIT-066, EDIT-436, EDIT-444, EDIT-445.** Renaming the files can leave the old image path inside the metadata. Saving after the rename can recreate the original filename.

**Recommendation.** Resolve all related paths, check both destinations and preview affected users before a rename or removal. Update metadata, open drafts and dependent references together. Keep shared or explicitly mapped images intact unless the creator chooses to move them.

**Acceptance check.** Rename an atlas in use by two entities. Reopen and save through the browser, then play. Verify the old filename remains absent. Repeat with a conflicting metadata destination, an interrupted rename and an image shared by two definitions.

## A88 · Restore complete sprite edits

**High priority · EDIT-058, EDIT-404, EDIT-422, EDIT-427, EDIT-428.** Single clicks can bypass history, and undoing a cell swap can restore the old pixels under the wrong names. Undoing after save can leave the modified indicator clear.

**Recommendation.** Record one transaction for each effective click, stroke or sheet edit. Include affected geometry, aliases, properties and selection. Track cleanliness relative to the last saved revision, including undo and redo.

**Acceptance check.** Undo and redo a brush click, erase, drag, exchange, collapse, rotation and column insertion on a named multi-row sheet. Save halfway and return to that point. Inspect pixels, names, properties, geometry and the modified indicator on both sides.

## A89 · Give each sprite command a single dispatch path

**Medium priority · EDIT-026, EDIT-257, EDIT-395, EDIT-418 through EDIT-423.** A window undo followed by the same canvas key event reversed two edits. Clipboard handling depends on the adapter's event kind. See the [input exercises](review.md#which-sprite-actions-reach-history).

**Recommendation.** Route keyboard, menu and semantic clipboard actions through one contextual handler. Prefer the active side for copy and a visibly indicated destination for paste. Make keyboard and toolbox changes resolve pending selections the same way. Apply the focus rules in A59.

**Acceptance check.** Exercise Control and platform Command shortcuts in a desktop window, including cut, copy, paste, undo and redo. Compare a hovered inactive side, a text field and a floating selection. Check one command per press with no incidental tool change.

## A90 · Bound sprite memory before allocation

**Medium priority · EDIT-031, EDIT-422, EDIT-425, EDIT-429.** The [new sheet dialog](../../crates/toki-editor/src/ui/panels/sprite_editor/dialogs.rs) permits a 64 by 64 grid of 512-pixel cells. One such [RGBA buffer](../../crates/toki-editor/src/ui/sprite_editor/canvas.rs) needs 4 GiB before copies, textures and history. Some size calculations use 32-bit multiplication. This estimate comes from inspection. No oversized allocation was attempted.

**Recommendation.** Check products before allocating and show an estimated memory cost for new, merged and resized canvases. Use a byte budget for history and report an unsupported size while retaining the current image.

**Acceptance check.** Test the size calculator just below and above the chosen memory limit and at integer overflow boundaries. Confirm that rejection leaves the canvas, selection and history unchanged without allocating those large images.

## A91 · Bind each draft to its own project

**High priority · SYS-290, EDIT-007, EDIT-204, EDIT-490 through EDIT-493.** I reproduced [two cross-project writes](review.md#which-project-owns-a-draft). Saving a second project overwrote its layout with the first project's unsaved one. An explicit map save wrote a first-project brush edit into the second project.

**Recommendation.** Keep an owning project identity with every draft. Resolve unsaved work before switching, reset all project-specific tools, caches, selections and histories together on success, and check the owner again before every write, including automatic saves for play and export. A failed switch should leave the old session usable.

**Acceptance check.** Use two projects with identical asset IDs and distinct content. Leave changes in every authoring tab, switch and exercise project save, asset save, play and export. Compare each directory against its original contents and the explicitly chosen edits. Repeat with a cancelled switch, failed load and failed save.

## A92 · Protect conversation and layout drafts

**High priority · EDIT-161, EDIT-171, EDIT-187, EDIT-195, EDIT-487, EDIT-488, EDIT-492.** Choosing a document can replace an unsaved draft. New Dialog and New UI Layout can also remove other assets' view records on the next metadata copy. Save Project handles pending conversation and layout content differently.

**Recommendation.** Keep view state per asset for the whole project session. Before changing the active document, preserve its edits or offer Save, Discard and Cancel. Include pending conversation content in the project save summary and keep validation failures visible.

**Acceptance check.** Position nodes and zoom two layouts, edit a conversation and create a third document. Cancel once, then save and reopen the project. Verify content, old views and selection on every document and no write on validation failure.

## A93 · Distinguish renaming from saving a copy

**High priority · EDIT-163, EDIT-188, EDIT-489.** Saving a changed conversation or layout ID leaves the old asset registered. A new ID that is already in use can overwrite another file. See [the writer experiment](review.md#switching-and-naming-individual-documents).

**Recommendation.** Validate proposed IDs against the project registry before changing cache or view keys. Offer rename with reference updates and Save As with the original retained. Preview the affected rules and keep the original files recoverable on failure.

**Acceptance check.** Try an existing ID, a fresh ID and a cancelled rename on a layout and on a conversation referenced by a rule. Reopen, inspect old and new names, exercise the rule and compare views and graph links.

## A94 · Retain unconnected work when editing rules

**High priority · EDIT-149, EDIT-153, EDIT-159, EDIT-470 through EDIT-472.** Adding a trigger [reused the number of a detached condition](review.md#which-graph-node-changes). A creator can lose a prepared node and see another node at its former position.

**Recommendation.** Preserve draft elements and stable node identity when changing the executable part of a graph. Keep detached elements out of play and report them until connected or removed. For a shared edit, identify which rule is being changed, as in A20.

**Acceptance check.** Create two detached nodes at distinctive positions. Add a trigger, change logging and edit a connected parameter. Save, reopen and undo or redo each operation in a separate run. Check IDs, labels, selected node, positions and the ordered rule lists.

## A95 · Include anchors and player entries in scene deletion checks

**Medium priority · EDIT-118, EDIT-447.** The [scene inspector](../../crates/toki-editor/src/ui/inspector/domain_inspectors/scene_helpers.rs) treats a scene with anchors or a player entry but no map, entities or rules as empty for deletion. This can skip the confirmation for a referenced destination.

**Recommendation.** Include all authored content and incoming scene references in the deletion summary. Surface broken destinations before confirmation and keep the existing undo operation.

**Acceptance check.** Delete an anchor-only scene referenced by a switch rule. Verify the warning, cancel, then confirm and undo. Compare scene order, mapping, anchors, references and saved content.

## A96 · Explain one tick of rule execution

**Medium priority · SYS-104 through SYS-110, CORE-090 through CORE-097, EDIT-148.** The [two-step example](review.md#which-changes-are-visible-in-the-same-tick) shows that the state used for a condition can differ from the state shown at the end of the tick. The [game authoring notes](../game-authoring-feedback.md) describe the same problem while tuning a cooldown. A20 addresses conversion of the graph itself.

**Recommendation.** Add an optional paused view of one simulation step. Show trigger participants, values read, the first failed condition, rule ID, command order and any deferred change. Let the creator find the responsible graph node. Keep recording bounded and disabled by default.

**Acceptance check.** Reproduce the start and update example and an OnDeath rule. Identify the earlier value, next-tick damage and victim before despawn. Compare the resulting state with tracing off.

## A97 · Reuse authored interactions safely

**Medium priority · SYS-060, SYS-066, SYS-100, SYS-107.** [Starfall Ferry and Bellwake](examples.md) repeat patterns across rooms. Reusing an actor definition alone leaves the surrounding scene rules, tile coordinates and linked instance IDs to be copied by hand.

**Recommendation.** Start with a copy operation for a selected entity group and its rules. Allocate fresh IDs, rebind internal references and ask the creator to resolve external destinations. Show the resulting ordinary scene data before inserting it. This keeps existing game files readable.

**Acceptance check.** Copy a sinking pad and its rule to two new locations. Cross each independently, inspect the tile and target references, undo the last copy and reload. Check the original and the first copy again.

## A98 · Replay a short playtest from the editor

**Medium priority · SYS-169, SYS-190, RUN-007, RUN-008, RUN-035.** The [playthrough suites](examples.md) can reproduce a sequence of precise inputs, but each route currently requires a Rust test.

**Recommendation.** Record an opt-in sequence of logical inputs and conversation choices against a named starting scene and fixed-step settings. Keep the recording outside game exports. Record random choices or identify cases the replay cannot reproduce. Report the first divergent checkpoint.

**Acceptance check.** Replay a whirlpool move and a purchase. Compare the arrival tile, conversation outcome and item counts. Change a rule and confirm that a mismatch identifies the failing step without writing any player save.

## A99 · Check requirement links in CI

**Medium priority · NEED-045, SYS-278, SYS-281.** The [workflow](../../.github/workflows/ci.yml) generates Rust documentation. The [offline check](../../scripts/check_requirements.py) and StrictDoc export can also detect stale links when a function moves or a test is renamed.

**Recommendation.** Once the baseline has been reviewed, run the link check in CI. Build a separate StrictDoc artifact for review. Decide independently whether the draft belongs on public Pages or in releases.

**Acceptance check.** Verify that a missing test, an orphan and a bad source path each fail the check. Restore the links, build all seven documents and navigate from a need to a detail entry and back in the downloaded artifact.

## A100 · Repair the toolbox links in rustdoc

**Low priority · RUN-154, EDIT-295.** The workspace documentation build warned twice about unresolved `ToolboxTab` links in the [hierarchy helpers](../../crates/toki-editor/src/ui/hierarchy.rs). The type lives in the adjacent [editor UI module](../../crates/toki-editor/src/ui/editor_ui.rs).

**Recommendation.** Keep the short label and link it to `super::editor_ui::ToolboxTab` in both comments. This resolved both warnings in a disposable copy.

**Acceptance check.** Run `just quality-docs`. Follow the links from `toolbox_tab_for_category` and `collect_entity_definitions_for_toolbox` to the same enum. Check the build output for unresolved links.

## A101 · Recover a group of project writes

**High priority · SYS-006, EDIT-011, EDIT-118, EDIT-497, EDIT-498.** A failed second replacement used to leave a new layout and an earlier scene on disk while the last scene remained old. The current editor stages changed files and keeps a locked before-and-after journal until publication completes.

**Recommendation.** Keep the journal format readable during rollout and require recovery of interrupted saves before downgrading an editor. Retain the block on unresolved conflicting content.

**Acceptance check.** Inject failure between replacements and during restoration. Start another editor while the journal is locked. Reopen twice after an interruption, check every original byte and repeat on Windows.

## A102 · Keep personal views out of project changes

**Medium priority · SYS-008, EDIT-012, EDIT-013, EDIT-159.** Inspecting a graph previously added a draft to the project. Recent paths could appear inside the checkout. The editor now stores personal view state and preferences under the user's configuration directory.

**Recommendation.** Keep authored graph content in the project and personal navigation in a per-user profile. Preserve existing project drafts and allow one-time import of a legacy configuration when the user has no settings.

**Acceptance check.** Open a project, pan and zoom two graphs, save, play and inspect. Compare unedited files byte for byte. Reopen with another profile, move an authored node and verify the original profile sees the new position.

## A103 · Provide a fallback for an empty font database

**Medium priority · SYS-243, SYS-244, RENDER-095, EDIT-509.** With no host or project fonts, opening a conversation preview stopped inside the text shaper. The working implementation registers the editor's existing Ubuntu Light font in the shared renderer when the database is empty.

**Recommendation.** Keep the fallback confined to that case so it leaves configured fonts alone. Additional script coverage and named-scene font registration require their own checks.

**Acceptance check.** Shape plain ASCII and a line with a typographic apostrophe in an empty profile. Check visible glyphs, wrapping and dialogue fit. Repeat with a named font and confirm the registered face still wins.

## A104 · Opt into world lighting and tick-based effects

**Owner direction.** Implement the lighting and effects plan with test-first development. The working requirements add RENDER-096 and RENDER-097 and clarify the direct path in RENDER-069. Release review remains open.

**Recommendation.** Keep lighting opt-in and protect the gameplay interface from world effects. Allow an independent player preference for graphics quality and visual comfort.

**Acceptance check.** Place a lamp and paint an unlit region. Undo and redo, save, reopen and move an export. Compare original and lit output. Check that the player can suppress temporary flashes while the combat warning, damage timing and HUD stay intact.

## A105 · Navigate large rooms and choose the scope of a graph edit

**Owner direction.** Implement the scene rules roadmap using test-first development. The working proposal covers SYS-295, EDIT-157, EDIT-471, EDIT-472 and EDIT-511 through EDIT-516. The earlier graph editor could change the first consumer even when another rule was being inspected.

**Recommendation.** Keep the compact navigator, explicit scope choice and focused chain. Retain the older forms until a creator unfamiliar with the example rooms has tried both workflows.

**Acceptance check.** Find what restores pad 16 in Rebloom. Explain why manual retry and splash share an action. Change just one splash and return from a trace jump. Compare time, wrong turns and unintended edits in each workflow. Check Back, Undo and saved scene bytes separately.

## A106 · Share gameplay settings without losing local exceptions

**Owner direction.** Implement opt-in project behaviours and adoption of existing copies under SYS-296, EDIT-517 through EDIT-524 and DATA-147 through DATA-149. Independent copies under SYS-291 remain useful for one-off changes.

**Recommendation.** Keep version 1 authoring data under `.toki/behaviours-v1.json` in source control. Use concrete rules and components for runtime, export and recovery when the link file is absent. Require review of explicit matches and shared changes. Keep structural changes local after detachment.

**Acceptance check.** Adopt the 217 verified pads without changing any executable scene. Override one, change the shared penalty and verify both outcomes through undo, save, reopen and play. Compare the loose game and relocated pack. Repeat with Bellwake's sprout and pickup while leaving the victory threshold independent.

## A107 · Author wind and weather per scene

**Owner direction.** Implement the wind and atmosphere plan with test-first development and port the Watchtower motion from Difficile. The working draft adds SYS-297, CORE-262, CORE-263, EDIT-525, RUN-187, RENDER-098 and DATA-150 and clarifies daylight drawing in RENDER-069. Release review remains open.

**Recommendation.** Keep legacy weather for scenes without an explicit conversion or atmosphere action. Resolve each layer from scene defaults, then rule changes for this visit, then the player's limits.

**Acceptance check.** Ring the bell in the Hushport copy and compare the short drops and falling leaves with Wind off. Walk through Ashfall, trigger a gust and compare the fog, sparks and cinders. Hide Embers and check that trails and glints disappear. Preview, undo, save, reopen, replay and compare the same ticks after export.

## A108 · Stage live presentations and return to play

**Owner direction.** On 24 December 2026 the owner requested a live opening with skip, pause, replay and editor-accessible shared capabilities where needed. SYS-299, CORE-278–279, EDIT-528, RUN-191–192, RENDER-099 and DATA-152 describe the proposed implementation. The fixed-cut format and save policy await review.

**Recommendation.** Keep presentation data optional. Use the existing visit clock and frame rules. Reserve a direct cut for the presentation continuation and keep ordinary fades under SYS-120 and RUN-010–012. Block saves during playback so a partial set cannot overwrite a playable checkpoint.

**Acceptance check.** Author two cuts, save and reopen. Compare completed, skipped, paused and recorded runs. Hold Enter across handoff and press F5 halfway through. Verify unchanged slot contents, a fresh dialogue confirmation and identical player placement.

## A109 · Choose how to start a voyage

**Owner direction.** On 25 December 2026 the owner requested New Game, Load Game, Settings and Quit before the cinematic. This extends proposal A108 in SYS-299, CORE-279, EDIT-528, RUN-191 and DATA-152. The proposed optional presentation screen, placement and use of slot 1 in the example await review.

**Recommendation.** Keep the menu in the project menu editor and reference its screen ID from the presentation inspector. Hold frame zero once per visit and reserve Back for navigation within that screen stack.

**Acceptance check.** Save and reopen a title sequence. Check focus, Settings, an empty slot, a populated slot, New Game, Quit and re-entry after an ending.

## A110 · Exercise saved projects through the developer CLI

**Owner direction.** On 25 December 2026 the owner requested the developer commands and explicitly asked to avoid duplicating editor mechanisms. SYS-300 and RUN-193 through RUN-195 record the proposed behavior for review. EDIT-020 extends validation coverage to both hosts and EDIT-022 includes a shared check for nonblocking warnings.

**Recommendation.** Keep project discovery, validation and inspection in a shared library. Drive the existing runtime playtest session and offer a separate, opt-in read-only connection for unsaved editor state.

**Acceptance check.** Verify the Two Bells route in both hosts, perturb one rule, restore it, capture two lighting variants, measure the same workload and reject a stale live query.
