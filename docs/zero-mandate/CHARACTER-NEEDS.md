# Zero Mandate — character needs, readiness and team welfare v0.1

2026-12-13. Owner approved the direction of food, water, sleep, hygiene, rest, thermal comfort, psychological condition and team relationships, without excessive micromanagement. This supplements MasterPlan v0.9 §20.3, CHARACTER-PROGRESSION.md, LIVING-WORLD.md, AI-SYSTEM.md, EQUIPMENT-CATALOG.md and ECONOMY-SYSTEM.md. All specific mechanics and balancing below are proposed game abstractions, not implemented behavior, medical guidance or new plot facts. Preserve peaceful CH01, October 1990–March 1991, the modest rented Waldbrück headquarters and legacy mode.

## Design goals

People need time, supplies, shelter and social support. Preparation and recovery are meaningful company decisions; short tactical operations must not become a survival meter management game. Use the existing campaign calendar and weather controller, with persistent condition across missions and visits. Routine needs are handled autonomously when resources and permissions allow. Surface only meaningful shortages, conflicts and choices to the player. Civilians follow their own routines and are not managed as company assets. No punishments for simply opening menus or reading dialogue.

## Condition model

| Dimension | Proposed game effect and response |
|---|---|
| Food | Prolonged shortage reduces readiness; routine meals from available supplies or authorized local services |
| Hydration | Prolonged shortage reduces sustained activity; ordinary drinking from accessible supplies |
| Sleep | Accumulated sleep deficit affects attention and effective readiness; scheduled sleep in suitable accommodation |
| Physical fatigue | Work, travel, movement, load and conditions affect current exertion; breaks and rest restore readiness within condition limits |
| Thermal comfort | Weather, clothing, wetness, exposure, activity, shelter and vehicle cabin state influence comfort; suitable clothing and shelter improve it |
| Hygiene | Extended field work and dirt affect comfort and context-sensitive social presentation; washing, clean garments and laundry when available |
| Stress and morale | Meaningful outcomes, rest, working conditions, uncertainty and team support influence willingness and effective performance; recovery opportunities and conversations |
| Social cohesion | Individual trust, promises, perceived fairness and shared experiences influence cooperation; not a global obedience score |

Use bounded normalized game values internally where useful; exact ranges, rates, thresholds and modifiers require testing. Avoid real physiological timing, dietary prescriptions or medical risk estimates. Physical fatigue differs from sleep deficit; morale differs from stress, personal trust and loyalty. Health and injury remain under the medical authority, rather than deriving clinical outcomes directly from comfort or hygiene. Temporary conditions modify effective capability, not permanently learned skills. Avoid stacked penalties that make the same cause count multiple times. No simplistic claim that mental distress causes aggression or poor character.

## Time and autonomy

Use one campaign calendar. During active play, integrate conditions from elapsed simulation time and activity changes, not rendered frames. Active pause freezes gameplay time and corresponding needs; opening the strategic interface does not advance time. Travel, scheduled work, recovery and rest advance time only through existing explicit rules. Off-screen catch-up processes meaningful schedule intervals and events chronologically, not every missed second.

Proposed policy: employees automatically use available personal or allocated company consumables at suitable ordinary breaks, within player-approved resource budgets; in urgent contexts they postpone nonurgent routines and report meaningful unmet needs. Automation can be disabled or restricted by the player, but should not require clicking each meal. Do not consume a ration while a character is unavailable, duplicate use from personal and shared stock, or charge a purchased service twice. Local services require stock, opening hours, availability and permission. If supplies are absent, record the unmet need once, offer alternatives and avoid repeated notification spam.

Short operations emphasize starting readiness and unusual conditions, with no mandatory meal/sleep interactions or unavoidable attrition from ordinary mission duration. Longer travel and field assignments expose supply and rest constraints in briefing and planning. Canonical chapter dates and mandatory task alternatives remain intact. No new mandatory hunger/sleep objective in CH01.

## Clothing, weather and shelter

Clothing reads authoritative temperature, precipitation, wind and exposure. Garment instances retain wetness, dirt, wear and fit from EQUIPMENT-CATALOG.md. Layer properties contribute to abstract insulation, weather protection and carrying burden. Use sheltered/exposed state from world geometry and service status; indoor spaces are not automatically heated. Cabins have plausible authored comfort where supported. Do not duplicate weather simulation or imply physical safety guarantees.

Wet garments dry through elapsed time, appropriate storage or ordinary shelter; change clothing through actual inventory transactions. Clothing change does not erase fatigue or injury. Visual snow/wetness, animation, voice/status and sound cues should agree with authoritative conditions. Low graphics settings must not change the underlying comfort or exposure rules.

## Accommodation and provisioning

Use actual supplies and service capacity: food rations, drinking water containers, ordinary meals, sleeping bags, blankets, beds, soap, towels and laundry services. Different items may have abstract game convenience, mass, storage and comfort properties. No mandatory detailed calorie, micronutrient, toileting or individual grooming simulation. Optional spoilage and resupply only if justified by playtests.

Reserve beds, accommodation, transport seats and scheduled services through stable IDs. A character cannot sleep in a nonexistent room or rest and perform conflicting work. Planned rest may use available housing, rented rooms, ordinary lodging or permitted field accommodation. Initial HQ is a small rented office, not automatically a barracks, kitchen, hospital or dormitory. Otto's canonical dry-room offer is voluntary and may only become usable if an actual accessible room/service is implemented; do not convert the existing offer flag into free accommodation without validation. Purchases, lodging and laundry costs use the DM ledger. No new starting funds, prices or property rights.

## Team relationships and psychological condition

Reuse canonical directed relationship and knowledge records, separating individual colleague relationships, attitude toward company, local reputation and organization stance. Employees can appreciate support, disagree, request rest or discuss workload and future roles. Only witnessed or credibly reported events affect informed reactions. No omniscient gossip, universal personality score, hidden punishment or forced friendship.

Team cohesion may support cooperative ordinary activities and morale, but does not erase injuries, remove professional requirements or override consent. Stress and recovery use abstract game condition, not clinical diagnoses. Severe distress or persistent limitations may prompt a voluntary break, appropriate external support or suitable role change using existing personnel and medical systems. Preserve career history and earned competence. No automatic departure or violent behavior from a single low morale value. Exact individual behavior is scenario-authored and validated.

## Player interface and management

Briefing: compact readiness summary, anticipated supply needs, available reserves, planned duration and weather/clothing warnings. Personnel dossier: expandable needs and condition details, actual causes, estimated recovery conditions, schedule and available options. Tactical HUD: concise status icons or warnings only when relevant; no permanent row of eight meters. Inventory remains the place for detailed supply quantities and individual items. HQ: plan rest, meals, accommodation and resupply for groups or individuals, with optional delegation and a clear preview of time and cost. Debrief: summarize significant condition changes, consumables used, unresolved shortages and suggested recovery tasks from actual state. Avoid repetitive popups, moralizing feedback and opaque penalties. Accessibility settings can reduce notification detail; changing graphics or audio settings must not affect needs.

## Technical contract

Proposed stable types: CharacterNeedsState, NeedDefinitionId, ActivityInterval, EnvironmentExposure, ProvisionPolicy, RestJobId, AccommodationId, ConditionEventId and SupplyConsumptionEventId. Reuse CharacterId, ItemInstanceId, CompanyState, DistrictState, existing condition, relationship and calendar records. Keep one authority for each state dimension. Effective readiness is a pure bounded query over skill, current condition and activity context, with explanatory factors.

Validated consumption/rest commands reserve real resources, update condition and inventory atomically, and record consequential event IDs. Rejected commands do not consume resources or advance time. Persist last update time, pending jobs, meaningful exposure/condition, policy and applied event IDs. Handle interval splits when weather, clothing, activity or location changes; use reproducible ordering and bounded catch-up. Mid-operation saves retain enough context to resume without consuming resources twice or granting unearned rest. Do not invent a full history when migrating older saves; use documented neutral/unknown defaults. No Bevy Entity IDs in persistent state.

Use event-driven updates and staggered bounded batches for active/nearby NPCs; distant households use coarse schedule and service events. Independent calculations may use immutable snapshots, but contested supplies and beds commit in stable order. Avoid continuous per-frame evaluation of every person. Profile on established reference hardware; no new minimum requirements or RT.

## Staged production

1. After ZM-001–005, define a minimal readiness/needs record and pure update fixture for time, rest and exertion. Test pause, elapsed time, save/load and duplicate events; preserve legacy and CH01.
2. With inventory/calendar/ledger foundations, add food/water provisioning and ordinary automated rest, real supply consumption and a briefing/dossier summary. Test shortage, interrupted rest and reservations.
3. Integrate clothing wetness, thermal comfort, shelter, accommodation and hygiene with weather/world systems. Use existing peaceful M01 and repeat visit as the small integration fixture, no new compulsory task.
4. Expand team morale/cohesion, recovery scheduling and long-assignment planning after AI/personnel/medical/relationship systems and vertical slice are validated. Numeric tuning, resource prices and automatic policies need playtests and owner review.

Acceptance: equivalent elapsed simulation produces equivalent consequential condition; pause and menus do not change needs; no duplicate food, costs, beds or recovery on reload; no sleeping while deployed on conflicting tasks; wet clothing and shelter produce consistent abstract comfort; short operations remain unobtrusive; shortages are understandable and recoverable; condition and earned skills remain separate; relationships use known events, respect consent and preserve career options; graphics settings do not change rules; canonical CH01 and legacy mode remain intact; CPU and save budgets measured. No new code, assets, physiological models, final balance or verified runtime behavior supplied here.
