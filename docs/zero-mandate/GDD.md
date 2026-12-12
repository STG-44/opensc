# Game design — Zero Mandate

Design baseline v0.2 (2026-12-12). Approved direction, not a list of shipped features.

## Identity and scope

Independent real-time squad tactics with active pause, direct character control, a persistent campaign and a modest private contractor management layer. Inspired by the atmosphere of Shadow Company and the interaction depth of Men of War II-era classic tactics (the owner's reference is the original Men of War / В тылу врага 2), not their assets, stories or UI layouts. Tactical play is primary; avoid turning the game into an army-production or base-building strategy.

October 1990 through March 1991, Germany and Central Europe. Four acts, 30 chapters across 16 reusable districts. No Russia/USSR-centered plot, unrelated real conflicts, or invented geographic expansion. Period-appropriate analog technology, realistic civilian communities, varied weather and daylight; not perpetual gloomy ruins. Preserve residents' agency and memory of decisions. Actual institutions are neutral historical context, not fictional conspirators. The IP Bible should record canon/proposal/rejected status and stable references.

Working player-company label: Falken Security GmbH (used in approved mockups; final legal/name clearance pending). Canonical fictional organizations: Vardenthal Industrial Consortium (VIC), Kranewald Sicherheitsdienst GmbH (KSD), Erlven Handelsgesellschaft mbH, Projekt SCHIEFERGLAS. Older mockup labels Meridian, Nordmark and ECHO are superseded by the campaign document; do not treat illustrated personnel or prices as canon. Preserve the campaign's formal relationships, directed faction trust and individual NPC trust.

## Historical authenticity

See [historical standard](HISTORICAL-STANDARD.md), extending MasterPlan A.9 and campaign §2. Apply date-, variant- and region-specific historical review to architecture, traffic, clothing, interiors, technology, documents, culture and official institutions. Preserve ordinary life and the transitional post-reunification setting; no new real-world conflict or modern anachronisms. Historical evidence and rights clearance are separate; catalog entries are not individually certified. Start with a focused M01 art/reference register.

## Approved district roster

| ID | Working English label | Geographic reference |
|---|---|---|
| M01 | Still Water / Waldbrück | Harz |
| M02 | Old Mill | Bode valley / Quedlinburg |
| M03 | Northern Pass | Brocken / Harz |
| M04 | Green River | Spreewald |
| M05 | Black Reeds | Havelland |
| M06 | Last Train | Thuringia |
| M07 | White Lake | Bavarian Forest / Šumava |
| M08 | Red Canyon | Saxon Switzerland |
| M09 | Valley Lights | Saale valley |
| M10 | Grey Lighthouse | Baltic coast |
| M11 | Quiet Bay | Rügen |
| M12 | Forgotten Mine | Ferropolis area |
| M13 | Forgotten Airfield | Fictional district |
| M14 | Provincial Town | Fictional district |
| M15 | Old Sanatorium | Fictional district |
| M16 | Factory Quarter | Fictional district |

English translations are working labels. Exact chapter names, placement, dates and objectives follow the original campaign and mission documents; geographic references do not establish exact fictional coordinates.

## First playable loop

New campaign -> CH01 briefing -> Waldbrück arrival -> lease, property inventory, archive comparison, report to team -> debrief -> persistent headquarters -> save/reload and return visit. Use existing M01 Still Water (4 x 4 km); preserve Otto's optional lamp repair and subsequent offer of a dry room. The initial headquarters is a modest rented 12 x 8 m interior, not a military compound. Initial scenario is peaceful; no scripted casualties or invented hostile encounters for the sake of illustrating a UI. Weather starts with mist/drizzle at 05:36 and transitions toward overcast; revisit at 08:00 in clear weather according to existing scene data.

## Living world and NPC simulation

The owner approved independent civilian routines, professions, personal property, social links, memory, weather reactions, local services and persistent changes across visits. See [living world](LIVING-WORLD.md) for the design and staged simulation. Named residents retain identities, belongings, wardrobes and relationships. Preserve canonical RelationshipSystem distinctions and voluntary assistance; no universal knowledge or mandatory high-trust story gate. The player is not the center of every activity. Use detailed local behavior and event-driven off-screen state, with one calendar and no change to approved plot.

## Interactive and destructible environment

The owner approved meaningful interaction with buildings, furniture, doors, windows, lighting, service infrastructure, vehicles, vegetation and physical objects. See [world interaction](WORLD-INTERACTION.md). Use consistent object affordances, authored damage and repair states, persistent district deltas and ownership/relationship consequences. Not every prop or building requires full physical destruction. Preserve peaceful CH01 and provide scenario fallbacks when meaningful objects become unavailable. Expand physical detail only after a tested vertical slice.

## Dialogue, negotiation and social interaction

The owner approved contextual conversations, negotiation and NPC interaction. See [dialogue system](DIALOGUE-SYSTEM.md) for authored branching topics, knowledge provenance, individual/faction relationships, voluntary assistance, team and service dialogue, and explicit contract terms. NPCs may decline or lack information; personal trust is not organizational authority. Preserve mandatory story alternatives and canonical plot, and prevent repeated choices from duplicating consequences. Exact dialogue, skill effects and presentation details remain subject to scenario review.

## Unified game physics

The owner approved a common physics direction for characters, interactive objects, vehicles, fictional projectile/material effects, weather-dependent surfaces, water and ragdoll. See [physics system](PHYSICS-SYSTEM.md). Use coherent collision, navigation and damage events, staged vehicle dynamics and bounded simulation. Preserve current legacy mechanics, the peaceful first chapter and existing performance targets. Exact tuning and solver selection require prototype testing.

## Spatial audio and soundscape

The owner approved 3D spatial audio, headphone and multichannel support subject to device validation, distinct vehicle/footstep sounds, acoustic environment, weather, civilian soundscape, dynamic original music and NPC hearing integration. See [audio system](AUDIO-SYSTEM.md). Audio presentation and AI hearing are separate consumers of shared abstract sound events; player volume never changes NPC awareness. Preserve peaceful CH01 and existing legacy audio. Exact backend, channel support, assets and budgets require testing.

## World and scenario editor

The owner approved a dedicated World Editor for terrain, roads, buildings/interiors, vegetation, NPCs, vehicles, weather, interaction, dialogue, objectives and scenario preview/validation. See [world editor](WORLD-EDITOR.md). Reuse a single authored map across multiple scenario visits and preserve campaign deltas separately. Internal production tooling first; eventual public data-only modding is a goal, not a release promise. Begin with existing M01 data and a minimal editor rather than delaying the playable vertical slice for a complete toolset.

## Scalable raster graphics

The owner approved PBR, dynamic lighting/shadows, fog, reflections, weather-responsive surfaces, water, seasonal vegetation, tracks, LOD/streaming and scalable quality, with an explicit restriction: **no ray tracing at present, including optional High settings**. See [graphics system](GRAPHICS-SYSTEM.md). Use raster shadows, probes/cubemaps and optional screen-space/planar effects with fallbacks. Preserve MasterPlan hardware targets; no RT-capable GPU requirement. Feature fidelity and performance require measured implementation.

## Character and organization AI

The owner approved individual initiative, bounded perception and memory, group coordination, experience, morale, fatigue, fear, withdrawal, surrender and medical assistance for game characters. See [AI system](AI-SYSTEM.md). Difficulty should primarily improve credible behavior rather than inflate health; no omniscience or hidden resource advantages. Preserve player control, voluntary cooperation, civilian routines and canonical directed relationships. The offline baseline does not depend on LLMs. Detailed behavior and balance remain subject to prototyping.

## Character animation

The owner approved smooth locomotion blending, inverse kinematics, terrain-adaptive feet, individual/condition-dependent gait, object and vehicle interactions, casualty transport, dialogue gestures and ragdoll transitions. See [animation system](ANIMATION-SYSTEM.md). Original modular skinned characters reflect their actual clothing and equipment. Animation follows authoritative movement, inventory and medical state; it cannot create duplicated effects or bypass collision. Exact assets and algorithms require prototyping.

## Personnel and inventory

Each employee has a stable identity, personal dossier, attributes separate from learned skills, individual equipment and inventory, health, fatigue, morale, experience, availability, employment terms and eventually relationships. No rigid class locks; skills develop through practice and training. A 0–100 skill scale is proposed; numerical effects are not final. Personal/company ownership is distinct from item location. Clothing changes should eventually affect the model. Containers: equipped slots, pockets, webbing, backpack, company storage, external loot and vehicle cargo. Validate capacity, mass, size, condition, proximity and access; transfer atomically, never duplicate an item. Base and field UI share the same model. Briefing shows the selected individual's equipment, not a generic group loadout.

See [personnel progression](CHARACTER-PROGRESSION.md) for the proposed 36-skill catalog, separate attributes/condition/qualifications, meaningful experience, training assignments and voluntary career changes. No class locks or reward farming; preserve the six-month campaign and career identity after injury. Numerical bands and progression are provisional.

Recruitment begins with a small set of original candidates, dossier, fixed terms and affordability checks. Later: negotiation, pay periods, premiums, compensation, insurance, independent careers, loyalty and contract termination. Avoid excessive micromanagement.

## Character needs and readiness

The owner approved food, hydration, sleep, rest, hygiene, thermal comfort, stress/morale and team relationships with minimal micromanagement. See [character needs](CHARACTER-NEEDS.md). Routine care is autonomous when supplies, schedule and permissions allow; prolonged assignments and weather make preparation meaningful. Use actual inventory, lodging, clothing, calendar and ledger state, distinguish temporary readiness from learned competence, and preserve voluntary support and career options. Short operations and peaceful CH01 remain unobtrusive. No final numeric physiology or balance.

## Arsenal and equipment

An extensive historically credible arsenal and equipment roster is an owner requirement. See [arsenal catalog](ARSENAL-CATALOG.md) for the initial proposed reference families, period gates, civilian and service equipment, ownership restrictions and historical evidence requirements. Weapon availability is date-, region- and scenario-specific; no anachronistic configurations or automatic access to official stock. Preserve peaceful CH01 and noncombat play. Use shared persistent inventory and staged original asset creation; numeric balance and exact variants require validation.

## Clothing, uniforms and equipment

The owner requires a wide variety of historically appropriate civilian clothing, uniforms and equipment. See [equipment catalog](EQUIPMENT-CATALOG.md). Layered garments, pockets and carry equipment are persistent individual items; visible character appearance follows equipped state. Named residents have recognizable wardrobes and plausible seasonal/occupational outfit changes. Period uniforms are gated by date and organization, with official identity and authorization separate from appearance. Start with civilian and working clothes in peaceful CH01; use modular original assets and validate fit, inventory and performance.

## Company and headquarters

Initial company screen: personnel, injuries, money, property and next operation. One warehouse, original item catalog, purchases and assignments. Later: suppliers, reputation, availability, repair, delivery schedules and stock. One financial ledger, balance, income, obligations and expenses in German marks (DM), integer pfennigs internally; mockup amounts not approved balance. Headquarters is the same M01 location. Start with lease, cabinet, archive and briefing desk; expand through plausible rented or acquired facilities only later, not endless construction. Calendar advances for travel, work and recovery; reading strategic UI does not silently consume time. Preserve fixed campaign events; optional contacts, evidence and consequences can vary. No repeated contract payout.

See [company economy](ECONOMY-SYSTEM.md) for the owner-approved direction of bank/cash, contracts, wages, assets and leases, maintenance, supplier services, simplified taxes/insurance, debt and transparent financial distress. Use automated bookkeeping and a single ledger; distinguish profit, cash and commitments. Advanced economy is staged after the tactical loop; exact historical rates, prices and bankruptcy outcomes remain proposals requiring review.

## Transport and medical consequences

The owner-approved [vehicle catalog](VEHICLE-CATALOG.md) defines the full civilian, commercial, medical and military-reference roster and living-world requirements. Vehicles serve independent NPC routines, regional traffic, logistics and emergency services, not merely company combat. The full roster is a staged content backlog, with historical and rights verification required per variant. Persistent named vehicles retain their history across revisits; background traffic uses bounded simulation.

Each vehicle has its own identity, ownership, seats, cargo, fuel, condition, location and configuration. Support tactical and direct control, civilian and specialist vehicles, repairs, recovery and terrain/weather effects. Later modular upgrades: protection, powertrain, wheels, communications, lighting, cargo and medical equipment, appearance and abstract compatible game combat modules. Changes affect game stats, mass, capacity, price and workshop time and eventually appearance. Do not provide real-world weapon conversion instructions. Civilian setting and scenario permissions constrain access and reactions. Mercedes G-class and VW T3 are examples, not approved starting fleet.

A medical VW T3 conversion is an approved game mechanic: at equal injury and journey conditions, suitable equipment lowers modeled risk of severe complications; a qualified available medic lowers it further. Ordinary ground transport is cheaper but riskier. External specialist transport is possible; aviation is exceptional and expensive, no owned helicopter at startup. Serious treatment happens in external facilities, not an imaginary hospital in the rented HQ. Treatment, rehabilitation and evacuation cost funds and calendar time. Severe injury can make a character unavailable for weeks/months or permanently end field duty. Provisional game ranges: minor 1–3 days, moderate 5–14 days, severe 3–8 weeks, critical months; these are not clinical guidance or approved numeric balance. Persistent limitations can permit voluntary suitable HQ roles (instructor, analyst, mechanic, logistics, communications, operations or administration) or departure. Do not equate disability with uselessness. Keep history and relationships. No guaranteed recovery; no automatic medical outcome rerolls when loading.

## Strategic travel and logistics

The owner approved a persistent transport network linking the existing 16 districts. See [logistics system](LOGISTICS-SYSTEM.md). Road journeys, appropriate external rail/sea services, personnel trips, supplier shipments, fuel/time, vehicle recovery and regional markets use the same calendar, ledger and unique asset locations. Preserve canonical dates, local tactical travel and persistent district state; no continuous 3D map of Germany. Exact connections, services and historical schedules need review. Begin with a small M01–M03 graph fixture, not mass map production.

## Communications and information

The owner approved period-appropriate radios, telephone, fax, correspondence, paper maps, document archives, message logs and headquarters analysis. See [communications system](COMMUNICATIONS-SYSTEM.md). Information has provenance, recipients, uncertainty and delivery state; no universal NPC knowledge, modern smartphones, satellite internet or GPS tracking. Use existing dialogue, evidence, inventory and logistics systems, with abstract contact availability and ordinary automated tasks. Preserve CH01 and essential story alternatives. Exact period equipment and services need review.

## UI and debrief

See [concept index](concepts/README.md). Tactical camera from above at an angle, freely rotatable/tiltable/zoomable. Bottom-left minimap, scalable horizontal roster with groups/scroll, compact contextual commands, collapsible tasks and journal. No permanent weapon/ammo panel: use individual inventory. Do not reveal undiscovered entities. Field inventory overlays scene with one roster, individual containers, nearby accessible person or external storage, weight and condition. Active pause and direct control remain. Test 2, 8 and 12+ characters (not canonical CH01 squad counts).

Debrief is generated from actual mission outcome: objectives, partial success/failure, injuries, recovery, skill changes, assets, vehicle condition, ledger, relations, evidence and next actions. CH01 stays peaceful and canonical; illustrated wounded characters and additional tasks are not approved events.
