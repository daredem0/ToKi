# Reading a ToKi scene rule

This lookup guide connects the [rule model](../../crates/toki-core/src/rules.rs) and [architecture section 5.5](../SDD_SAD.md#55-rules-model) to the [simulation requirements](03-core.sdoc) and [editor requirements](04-editor.sdoc). Use the requirement IDs to find checks and related tests. The tables describe the simulation. The [scene schema](../../crates/toki-schemas/schemas/scene.json), editor widgets and physical keyboard each have their own limits.

## When a rule runs

1. Collect start, update and held-key rules. Read the current world for all conditions and expression arguments in that batch, then apply its commands.
2. Process input and velocity, actions and shots, pickup, interaction and queued stat changes. Step AI and sample tile positions.
3. Collect the remaining events in the order below and apply that second batch. A stat change queued here waits for the next resolution pass.
4. Apply selected animations, remove pending victims, advance animation and return requests to the host.

Higher priority runs first **within one event**. Ties use ascending rule ID. A rule marked once is remembered by ID after its conditions pass. An action can be skipped even when its rule has fired. See CORE-088 through CORE-097 and the [two-step example](review.md#which-changes-are-visible-in-the-same-tick).

### Trigger context

`TriggerSelf` and `TriggerOther` correspond to expression roots `self` and `target`. A dash means the event supplies no such participant. `Player` uses the tracked player and `Entity` names an ID independently of the event. Scene rules leave `RuleOwner` unresolved.

| Trigger | When evaluated | Self | Other | Check |
|---|---|---|---|---|
| `OnStart` | First tick after rule installation | — | — | CORE-090 |
| `OnUpdate` | Every simulation tick | — | — | CORE-090 |
| `OnKey` | Each tick with the specified logical key held | — | — | CORE-090 |
| `OnPlayerMove` | The tick reports player movement | — | — | CORE-093 |
| `OnCollision` | Movement blocked, optional filter on mover | Mover | Blocking entity, if any | CORE-050, CORE-099 |
| `OnDamaged` | Negative health delta applied, optional filter on victim | Victim | Attacker, if any | CORE-073, CORE-100 |
| `OnDeath` | Resolved health reaches or remains at zero, optional filter on victim | Victim | Attacker, if any | CORE-074, CORE-100 |
| `OnInteract` | Held interact input and matching spatial mode, optional filter on object | Player | Interactable | CORE-052 through CORE-054, CORE-101 |
| `OnDialogComplete` | Exact dialog and outcome match | — | — | CORE-102 |
| `OnTileExit` | A tracked sprite center changes cells, previous coordinates match | Moving entity | — | CORE-103, CORE-104 |
| `OnTileEnter` | Immediately after exit for that entity, new coordinates match | Moving entity | — | CORE-103, CORE-104 |
| `OnTrigger` | At least one active entity overlaps a trigger tile, once per tick | — | — | CORE-105 |

A first tile sample establishes a baseline. Passing over several cells in one tick produces only the old and new coordinates. Overlap instead examines the collision box or sprite bounds. An inactive interactable can still receive an interaction.

The logical keys are `Up`, `Down`, `Left`, `Right`, `DebugToggle`, `Interact`, `AttackPrimary`, `AttackSecondary`, `Inventory` and `Pause`. In gameplay the [keyboard adapter](../../crates/toki-runtime/src/systems/game_manager.rs) supplies directional keys through WASD and Interact through E. Space queues a separate primary action. F4 directly toggles debugging. Do not assume every logical key has a physical binding. See RUN-007 and RUN-008.

## Conditions

Conditions in a list are evaluated in order until the first failure. Both operands inside a logical expression are evaluated. To guard a path to a potentially missing entity, put `TargetExists` first in the condition list.

| Condition | Passing result | Check |
|---|---|---|
| `Always` | Unconditional pass | CORE-097 |
| `EntryReason` | The first step is Start, Transition or Restore, or the step is Later, and that reason is in the selected list | CORE-258 |
| `WithinRange` | The center distance matches the inclusive circle or rectangle test and requested inside or outside state | EDIT-508 |
| `InteractionFocus` | The candidate matches the requested focus state after reach, facing, radius and nearest-ID selection | CORE-261 |
| `Expression` | Successful Boolean true | CORE-112 |
| `TargetExists` | A resolved live instance | CORE-106 |
| `KeyHeld` | Logical key in the merged held set | CORE-111 |
| `EntityActive` | Exact activity flag on the resolved entity | CORE-106 |
| `HealthBelow`, `HealthAbove` | Strict comparison with readable health | CORE-108 |
| `TriggerOtherIsPlayer` | Other ID equals the tracked player's ID | CORE-107 |
| `EntityIsKind`, `TriggerOtherIsKind` | Runtime kind matches | CORE-106, CORE-107 |
| `EntityHasTag`, `TriggerOtherHasTag` | Exact tag is present | CORE-106, CORE-107 |
| `HasInventoryItem` | Inventory exists and count meets or exceeds the minimum | CORE-109 |
| `FlagEquals` | Same type and value | CORE-110 |
| `FlagSet` | Entry exists, including false and zero | CORE-110 |
| `FlagGreaterThan` | Integer strictly greater than the threshold | CORE-110 |

## Actions

| Action | Resolution and timing | Check |
|---|---|---|
| `Lighting` | Apply an ambient fade, lamp group, entity light or environment change. Play a built-in effect or a scene timeline, or stop a channel. Owner targets use the normal rule resolver. | RENDER-097 |
| `PlaySound`, `PlayMusic` | Trim IDs and emit audio requests in order | CORE-122 |
| `PlayAnimation` | First per entity per batch, applied near the end of the tick | CORE-121 |
| `SetVelocity` | First per entity per batch, persistent pixel displacement each tick until replaced or cleared | CORE-116, CORE-117 |
| `Spawn` | Built-in PlayerLikeNpc, Npc, Item, Decoration or Trigger at a world pixel position | CORE-114 |
| `DestroySelf` | Despawn the resolved target directly | CORE-115 |
| `SwitchScene` | First complete destination, frame batch preferred | CORE-123 |
| `StartDialog` | First per batch, reactive request can replace an earlier request | CORE-124 |
| `ShowUi`, `HideUi`, `UpdateUiBinding` | Ordered requests with layout IDs, plus a key and typed value for an update | CORE-126 |
| `DamageEntity`, `HealEntity` | Queue a health change, resolved during the stat phase | CORE-094, CORE-119 |
| `AddInventoryItem`, `RemoveInventoryItem` | Adjust count in command order | CORE-120 |
| `SetEntityActive` | Change active membership | CORE-115 |
| `TeleportEntity` | Move directly to a nonnegative tile origin | CORE-118 |
| `SetFlag`, `IncrementFlag`, `ClearFlag` | Update the named entry during command application | CORE-127, CORE-128 |
| `SaveGame`, `LoadGame` | First persistence request, frame batch preferred | CORE-125 |

Use [Inspect play](../game-authoring.md#1-find-out-why-the-ferry-is-locked) to see recorded reads, skipped checks and writes associated with a rule. The scene and graph links require the recorded rule revision. A project [flag rename](../game-authoring.md#7-rename-a-project-flag) changes parsed paths and typed flag fields, leaving older slots and recorded starting conditions untouched.

## Expressions

See CORE-129 through CORE-140 and DATA-044 through DATA-046. The [path reader](../../crates/toki-core/src/value_path.rs) accepts `flags.<name>` and the entity roots `player`, `self`, `target` and `entity.<numeric ID>`. Available entity fields are `health`, `max_health`, `active`, `kind`, `center_x`, `center_y`, `stats.<name>` and `inventory.<item>`.

| Example | Interpretation |
|---|---|
| `flags.quest == "open" && player.inventory.key >= 1` | Both values must resolve. An existing inventory returns zero for a missing key. |
| `min(player.max_health, player.health + 5)` | An integer expression using current and maximum health. |
| `abs(player.center_y - entity.42.center_y) < 8` | The two sprite centers are fewer than eight vertical pixels apart. |
| `self.center_x / 16` | Horizontal tile index for a nonnegative center on a 16-pixel grid. The trigger must supply a subject. |
| `random(1, 3)` | An integer from one through three, including both endpoints. |

The [expression parser](../../crates/toki-core/src/expression.rs) recognizes integers, quoted strings, Boolean literals, grouped expressions, `min`, `max`, `abs` and `random`. In descending precedence the operators are unary `!` and `-`, then `*` and `/`, `+` and `-`, `<` `<=` `>` `>=`, `==` `!=`, `&&`, and `||`. Expression identifiers begin with an ASCII letter or underscore and can continue with ASCII letters, digits, underscores and dots.
