# Zero Mandate — communications and information management v0.1

2026-12-13. Owner approved period-appropriate communications and information management: portable/vehicle/base radios, analog telephones, fax, letters, postal delivery, maps, documents, message log, equipment and conditions, inter-group communication and headquarters analysis. This is a design supplement, not implemented functionality or verified historical equipment deployment. Preserve October 1990–March 1991, the 16 districts/30 chapters, peaceful CH01, modest rented Waldbrück HQ and legacy mode. No modern smartphones, internet services, satellite internet, live GPS tracking or omniscient command network.

## Purpose and player experience

Information has a source, a recipient, a time and a degree of uncertainty. The player can plan, communicate with employees, arrange services, collect authorized records and follow the fictional investigation without receiving an automatic copy of everything every NPC knows. Distinguish actual world state, personal observations, received reports and the company journal. Communications should support the game rather than require manual radio operation or repeated menu clicks for ordinary orders.

Preserve the approved control scheme and active pause. The player's input is not automatically an in-world message; directly controlling a character remains responsive. Remote assignments requiring contact use the communication state and clear feedback. Basic squad movement must remain usable in the first vertical slice; advanced communication restrictions are staged and tested before affecting core controls. Never use information loss to remove mandatory story alternatives.

## Period channels and equipment

| Channel | Game purpose |
|---|---|
| Face-to-face | Immediate dialogue, ordinary local instructions, personal handover of documents |
| Portable radio | Abstract local voice/message exchange between compatible equipped characters |
| Vehicle radio | Contact through an available equipped vehicle and its assigned operator |
| Fixed radio station | Authored headquarters or service contact, equipment and power availability |
| Field/analog telephone | Authored wired or public/private phone contact when service and recipient are available |
| Fax | Sending a copy of an authorized written record between supported premises |
| Letter and post | Delayed correspondence through actual authored service and delivery events |
| Courier | Physical transfer of a document or parcel using existing logistics |
| Paper map and notebook | Known places, observations, annotations and task notes |

Reuse equipment catalog EQ-05 portable radio, vehicle radio, battery, headset, field telephone, analog telephone, paper map and notebook definitions. Additional fixed-station, fax and stationery assets are proposed content, subject to period research and separate catalog review; do not silently increase approved catalog counts. Equipment instance, ownership, condition, installation, battery/power state, availability and operator role are actual persistent records. No guaranteed service at CH01 HQ until authored and implemented. Period model variants, local telephone/fax availability and licensing need historical verification.

## Abstract availability and message flow

Each communication method has authored eligibility and availability rules, with qualitative contact states such as available, intermittent, unavailable and unknown. Weather, environment, equipment condition, recipient schedule and service status can affect fictional contact outcomes. Use abstract scenario-defined links and bounded state transitions, not real-world radio frequencies, power/range calculations, antenna configurations, interception, jamming, covert communication or tactical deployment guidance. No actual networking or radio device control is required.

Message lifecycle: Draft -> Submitted -> Pending -> Delivered / Failed / Expired / Canceled. Read or acknowledged are separate recipient states; delivery does not prove comprehension or acceptance. A message carries stable ID, sender, intended recipients, time, channel, authored content or fact references, status and relevant agreement/assignment reference. A recipient must be eligible and available under channel rules. A reply is a separate event. Allow explicit retries where appropriate, deduplicate delivered messages and resulting effects. Partial multi-recipient delivery must not count as universal delivery. Do not silently backdate or retroactively share knowledge.

A direct conversation can immediately register a known fact; delayed correspondence and supplier replies use the campaign calendar. Service charges, supplies and travel use the existing ledger/inventory/logistics systems. No charge for merely viewing a journal entry. Failure states expose understandable game reasons and authored alternatives without requiring the player to troubleshoot real communication systems.

## Knowledge and investigation

Use DIALOGUE-SYSTEM.md FactId, observation provenance, source and timestamp. A report can be reported, uncertain, corroborated or contradicted; a delivered report does not automatically become true. Separate fact content from who knows it and who is permitted to receive it. A person cannot act on a private fact absent observation or an authorized report. Personal trust is not formal organizational authority; accepted agreements require the existing offer/acceptance and ledger validation. The canonical VIC break after CH15 remains unchanged.

Company records are persistent authored documents with stable document ID, title, type, origin, known date, physical item/copy reference, access and associated fact references. Distinguish original, copy and summary. Faxing a copy does not teleport the original; moving a physical document uses existing unique inventory and transit state. Annotations and comparisons are company journal entries, not edits to the source document. Track contradictory records without automatically resolving them. Evidence analysis uses authored rules and available professional competencies; no mandatory puzzle based on a high skill or trust score.

HQ can assign an available employee to review known documents, compare dates/records, organize correspondence and prepare an authored summary. The actual workload, time and source availability are checked; do not invent hidden facts or authorize autonomous plot changes. Player may inspect the underlying sources and distinguish confirmed observations from interpretations. No compulsory LLM or online inference. Keep analysis within fictional documents, not real surveillance or targeting.

## Tactical and strategic information

Separate local squad view, reported contacts, last-known information and undiscovered areas. Preserve existing radar/fog rules: the camera alone reveals nothing; hearing does not automatically create exact visual contacts. Reports may add a clearly labeled dated annotation only when authorized by gameplay and scenario. Do not continuously track unseen actors or display all NPC locations on a strategic map. Company vehicle/personnel location comes from validated known assignment and arrival state, not a modern GPS feed.

Strategic messages support ordinary tasks such as arrival confirmation, delivery status, workshop estimates, staffing, accommodation, requesting assistance and contract correspondence. Separate communications from movement and logistics: a request is not proof that a trip occurred. A remote task can remain pending until a valid recipient accepts or a previously authorized schedule executes. Avoid complex manual dispatch for routine work; present concise status and optional details.

## UI and presentation

Provide an analog-styled communications and archive view integrated with the existing journal, dossier, strategic map and dialogue. Tabs or filters for received/sent messages, pending responses, contracts, evidence, documents and ordinary notices are proposals. Show sender/recipient where known, timestamp, channel, delivery/read state, source and related task. Allow search and grouping by chapter or subject; archive does not delete an authoritative event. Paper-map view supports authored annotations and known district information. Do not expose secret NPC memories, undiscovered facts or developer-only diagnostics in normal UI.

Tactical communication uses concise text/status cues, contextual dialogue and optional original voice/radio audio and subtitles. Audio settings and captions do not change delivery or NPC knowledge. Prevent excessive notifications; important failure or deadline gets a clear reason and alternative. User can delegate routine company communications within approved authority and spending limits. No time advancement merely by reading the interface.

## Technical contract

Proposed stable records: CommunicationEndpointId, ChannelDefinitionId, MessageId, MessageDeliveryId, DocumentId, DocumentCopyId, FactId, KnowledgeReceiptId, AnalysisJobId and CommunicationEventId. Reuse CharacterId, ItemInstanceId, PlaceId, AgreementId, existing FactId/journal, DistrictState, logistics and ledger records. Do not introduce a parallel truth or relationship store. One validated command boundary handles transmission and authorized receipt; delivery alone cannot mutate quest, payment or agreement flags except via explicit validated effects. Idempotent event IDs and revision checks prevent duplicate facts, item copies, charges and rewards.

Persist pending message status per recipient, timestamps, meaningful acknowledgments, document provenance, actual item locations, known facts and assigned analysis jobs. On calendar advance/load apply due events once in stable order; expired or canceled messages cannot silently reappear. Version schemas and define migration defaults as unknown rather than inventing old correspondence. Runtime audio handles, ECS entities and transient UI state are not persistent domain keys. Use bounded queues and event-driven updates; no per-frame all-pairs communication scans. Developer diagnostics show delivery reasons and provenance without leaking hidden facts to player UI. World Editor validates endpoints, authorized effects, message references and narrative alternatives.

## Staged production and acceptance

1. After ZM-001–005 and the dialogue knowledge baseline, implement a minimal document/report and message receipt fixture using existing CH01 lease, property record, archive comparison and report to team. Preserve actual CH01 objectives and optional Otto interaction; no new mandatory radio, fax or combat task. MissionDesign v0.3 provides the canonical document IDs and report objective.
2. Add an abstract ordinary contact fixture with available/unavailable recipient, delayed reply, valid retry, persisted journal, no duplicate delivery and alternate story route. Use synthetic channel data rather than real radio parameters.
3. Integrate equipment-backed communication, external telephone/fax/post and courier messages as inventory, services, calendar and logistics become available. Validate costs, copies, permissions and historic asset metadata.
4. Extend headquarters analysis, regional dispatch and bounded group-information sharing after connected vertical slice and AI profiling. Only impose optional advanced communication restrictions after playtests verify usability.

Acceptance: message sent is not automatically delivered; receipt is not truth/acceptance; per-recipient knowledge is consistent; no undiscovered information leaks through UI or AI; document originals and copies remain distinguishable; save/reload does not duplicate delivery, payment, evidence or rewards; unavailable contacts have understandable outcomes and canonical alternatives; pause/menu behavior correct; equipment/power and actual service states matter; no modern communications or real-world operational RF simulation; legacy training and peaceful CH01 preserved. Exact equipment list, historical availability, UI layout, balancing and implementation algorithms remain open. No source changes, assets, tests or deployment supplied here.
