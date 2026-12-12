# Zero Mandate — personnel, skills and careers v0.1

2026-12-13. Owner agreed to continue with classless character development, practice, training, experience and career changes, including suitable voluntary non-field work after injury. Existing GDD and MasterPlan v0.9 establish the broad direction; this document proposes a more detailed game design and technical contract. Individual skills, scales, costs, progression rates and character examples are provisional, not final canon or implemented functionality. Preserve peaceful CH01, the modest rented Waldbrück headquarters and October 1990–March 1991 campaign chronology.

## Design principles

A person is not a disposable unit or permanently locked class. Employees have individual histories, strengths, weaknesses, preferences, employment obligations and agency. A specialization is a description of current competence, not an exclusive unlock tree. A driver may learn logistics; a technician may train as an instructor; a field employee may move into administration. Professional roles can require qualifications, equipment, availability and consent. Learning a game skill does not automatically grant legal authority, a formal qualification or access to restricted property.

Keep tactical gameplay primary. Development is a consequence of meaningful work, not an XP farming minigame. Peaceful tasks, investigation, maintenance and successful nonviolent resolutions are valuable. No reward merely for harming characters or repeatedly performing trivial actions. No universal combat rank that makes every skill better.

## Individual dossier and state

Separate the following records:
- Stable identity and biography: name, original authored portrait, age, languages/background, prior employment, education and qualifications, personal history and preferences. No demographic attribute implies competence or personality.
- Base attributes: proposed physical endurance, coordination, attention, reasoning, composure and social aptitude. These are relatively stable; do not conflate them with learned skills.
- Learned competencies: independently tracked skills, relevant experience, training history and actual proficiency.
- Current condition: health, fatigue, stress/morale, injury, mobility/availability, hunger/thirst/rest where relevant. Temporary condition modifies eligible activity and effective performance without rewriting the underlying skill.
- Employment: current role, contract, compensation, assignment, schedule, personal/company belongings and loyalty/relationship records.
- Career history: significant operations, services, training, completed obligations, commendations, role changes, injuries and recovery, with respectful privacy boundaries for player-facing information.

Use existing AI, relationship, inventory, medical and ledger authorities; the dossier is a view, not a second source of truth. A qualified employee can still be unavailable. Distinguish personal willingness from formal employment status.

## Proposed competency catalog (36 skills)

| Family | Skill definitions |
|---|---|
| Field competence (4) | FLD-01 field readiness; FLD-02 game combat proficiency; FLD-03 observation; FLD-04 terrain navigation |
| Medical support (4) | MED-01 first aid; MED-02 professional medical support; MED-03 casualty transport coordination; MED-04 care logistics |
| Engineering (4) | ENG-01 mechanical systems; ENG-02 electrical systems; ENG-03 facility maintenance; ENG-04 technical assessment |
| Vehicle maintenance (3) | MEC-01 vehicle servicing; MEC-02 diagnostics; MEC-03 workshop organization |
| Driving and transport (4) | DRV-01 passenger vehicles; DRV-02 utility/off-road vehicles; DRV-03 heavy vehicles; DRV-04 route and transport planning |
| Communications (3) | COM-01 radio operation; COM-02 communications maintenance; COM-03 information records |
| Investigation (3) | INV-01 document review; INV-02 interviewing; INV-03 evidence organization |
| Social and language (3) | SOC-01 communication; SOC-02 negotiation; SOC-03 language proficiency (separate per language) |
| Leadership (3) | LED-01 team leadership; LED-02 instruction; LED-03 work coordination |
| Logistics (3) | LOG-01 inventory management; LOG-02 procurement administration; LOG-03 supply planning |
| Company administration (2) | ADM-01 contract administration; ADM-02 bookkeeping |

Field, medical and technical skills use abstract game-level effects, not actionable real-world combat, medical or hazardous engineering procedures. Languages are per-language proficiency records, not one universal value. The list is extensible and does not require all 36 skills to be exposed in the first build. No automatic skill requirement for mandatory CH01 evidence.

## Progression and training

Proposed proficiency range 0–100, with readable qualitative bands: 0–19 novice, 20–39 basic, 40–59 competent, 60–79 experienced, 80–100 specialist. These boundaries are placeholders, not skill certifications. A continuous score may use fixed-point accumulation internally and display whole values; exact storage follows domain implementation. Initial competence derives from authored biography and qualifications, not randomized stereotypes.

Record experience on verified completed activities via a stable SkillExperienceEvent containing actor, activity/outcome ID, relevant skill, calendar time and source. Award only once. A repair can improve maintenance; organizing stores can develop logistics; reviewing documents can improve investigation; ordinary successful driving assignments develop the relevant vehicle skill. Do not award skill for button presses, failed repeated actions or idle time. Some meaningful unsuccessful activities may qualify through authored review, with bounded credit. Difficulty, repetition, instructor support and prior competence can influence game progression, but rates are not fixed here. Use diminishing returns and appropriate activity diversity rather than unlimited trivial grind. No passive magical bonuses or universal level-up points.

Training is an explicit assignment with participant, instructor/provider, skill, prerequisites, start/end, cost, resource reservation and outcome. External instruction is available where authored; early HQ is a modest rented space, not an academy. Reserve time and funds; staff cannot train and deploy simultaneously. Cancel or interrupt with clear partial progress and refund rules, if any. Qualification is a separate authored record; reaching a number does not create one. Instructor roles require appropriate competence, availability and willingness. No real-world instructional curricula for hazardous skills.

The six-month campaign bounds progression. Specialists remain valuable, short training may improve familiarity, and mastery or major career changes should take plausible game time. Do not force training delays that break canonical chapter dates. Optional longer career development is a future sandbox/extension decision, not a new campaign scope.

## Career and role changes

Recruitment uses original candidates with dossier, relevant skills, references/qualifications, availability, expectations and negotiated or fixed terms. Roles are editable assignments validated against skill, qualifications, current condition and consent, not locked classes. A person may fill more than one compatible role when schedule allows; a single person cannot occupy two conflicting active assignments.

Examples of suitable non-field roles include maintenance, instructor, communications, records/analysis, logistics, administration and operations coordination. After injury or rehabilitation, preserve identity, earned skills and history. Medical state and restrictions determine eligible work; offer voluntary suitable reassignment or departure, not automatic demotion or dismissal. Permanent restrictions may rule out some activities but do not erase competence. Employment terms, wages, training costs, medical obligations and dates use the existing DM/pfennig ledger and calendar. Do not duplicate compensation or silently change a signed contract. No owned hospital or extensive training compound at CH01.

## Presentation and management

Personnel screen: portrait, biography, role, availability, key attributes, current condition, skill groups, qualifications, employment terms, equipment and chronological career log. Show effective readiness separately from base proficiency, with meaningful reasons such as fatigue, injury, missing qualification or schedule conflict. Use compact summary and expandable detail. Do not expose secret NPC beliefs or private data merely because a character exists. Briefing shows actual selected employee capabilities and equipment; training/reassignment preview displays eligible skill, time, cost and availability impact. Debrief summarizes meaningful experience and developments, not arbitrary XP from casualties.

Optional training queue and role recommendations should reduce management overhead. User can delegate ordinary assignments within approved rules or cancel uncommitted plans. No mandatory micromanagement of every civilian's skill. NPCs use shared skill definitions as relevant, with coarse off-screen work outcomes; no continuous progression computation for every person.

## Technical contract

Proposed stable types: SkillDefinitionId, CharacterId, AttributeProfile, SkillState, QualificationId, EmploymentId, RoleDefinitionId, RoleAssignment, TrainingJobId, ExperienceEventId, CareerEventId. Skill catalog defines family, localization keys, activity tags, qualification gates and bounded game effect interface. Character state holds learned competencies, qualification references, current role/assignments and experience history; shared condition and inventory state stay authoritative elsewhere. Use one versioned campaign schema and stable IDs rather than Bevy Entity handles.

Read base skill and context through a pure effective-capability query; validated commands apply progress, role changes, job reservations and ledger transactions. Use checked arithmetic and caps, deterministic/reproducibly seeded outcomes where needed, and stable event IDs for idempotence. Acceptance of a training job and its completion are separate transactions. A failed validation leaves state unchanged. Persist pending jobs, progress, qualifications, meaningful career history and applied event IDs. On loading or returning to a district, catch up due training chronologically once. Do not reroll completed training or duplicate rewards on debrief reopen. Unknown legacy skill data remains explicitly unknown or uses documented migration defaults; never infer completed training or qualifications. Legacy profile readers and prototype values remain isolated.

## Baseline and staging

Existing roster.rs uses a fixed two-portrait legacy roster. MEDICAL-RU.md documents prototype use of a source Medic value and explicitly states Medic growth is not implemented in the training path. GDD already proposes individual attributes, skills and classless development. MasterPlan v0.9 A.1 and §20.3 support persistent character state, practice and bounded management. These are source/document observations, not executed tests.

1. After ZM-001–005, extend persistent character schema minimally with a small skill subset, qualification/role references, readiness and a read-only personnel view. Preserve CH01 and legacy mode.
2. Add one verified peaceful skill experience fixture linked to an existing interaction or ordinary work; test caps, duplicate event rejection, save/load and debrief reopening. No new compulsory CH01 task.
3. After ledger, calendar and recruitment foundations, implement one training job and voluntary role reassignment with reservations, costs, interruption and qualification validation.
4. Expand catalog, instructor/external training, broader career events and NPC competence integration alongside playable scenarios, after balancing and performance checks.

Acceptance: two characters can acquire different skills without class locks; skill gain follows meaningful completed work, not repetitive grinding; condition changes effective capability without erasing competence; qualification gates remain separate; training reserves time and funds once; conflicts and unauthorized role changes fail safely; voluntary suitable reassignment retains career identity and history; save/load/debrief cannot duplicate progress or costs; mandatory story alternatives and peaceful CH01 remain intact; legacy behavior preserved. No final numeric tuning, curriculum, biographies, code, assets, benchmarks or release promises in this document.
