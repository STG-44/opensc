# Zero Mandate — dialogue, negotiation and social interaction v0.1

2026-12-13. Owner approved developing the dialogue and negotiation direction. This supplement proposes design and implementation details, not implemented mechanics, new canonical dialogue, or approved numerical tuning. Preserve campaign v0.6 §§7.2–7.3, MasterPlan v0.9 §§24.1–24.2 and MissionDesign v0.3. Reconcile with local copies before implementation.

## Purpose

People are independent characters, not interchangeable quest dispensers. Conversations allow ordinary social contact, asking questions, exchanging information, arranging services, discussing employment, resolving disagreements peacefully and negotiating fictional contracts. Tactical gameplay remains primary. Dialogue is contextual, character-specific and responsive to persistent relationships and observed events. Do not make every conversation a quest or every disagreement a fight.

## Interaction categories

| Category | Examples |
|---|---|
| Ordinary conversation | Greeting, introductions, local news, work, weather, personal concerns |
| Inquiry | Ask about a place, document, person or event already known to the speaker |
| Voluntary assistance | Offer a repair, request ordinary help, accept or decline an invitation |
| Services and trade | Ask about stock, opening hours, repair estimate, accommodation or delivery |
| Team dialogue | Discuss fatigue, injuries, morale, employment, training, preferences and concerns |
| Recruitment | Discuss duties, compensation, availability and contract terms |
| Contract negotiation | Scope, payment, expenses, deadlines, responsibilities, counteroffers and withdrawal |
| Organizational relations | Authorized communications, formal agreements, disagreements and cancellation within the authored scenario |
| Debrief | Discuss findings, unresolved questions and consequences |

An NPC may decline, postpone, lack knowledge or lack authority. A friendly employee does not automatically represent an organization. Official institutions retain neutral historical roles; lawful access is distinct from social approval. No automatic authority granted by clothing or dialogue choices. No real-world coercion or manipulation instructions.

## Conversation flow and presentation

Start from an interaction with an available NPC in range, a headquarters meeting or an explicitly supported period telephone/radio contact. Present a concise name/portrait if identity is known, spoken text, authored reply choices and exit. Use ordinary natural phrasing rather than game jargon. Conversation history is available in a journal. Show known agreement terms, cost and time before committing them; distinguish a tentative discussion from acceptance. Offer context-sensitive topics instead of repeating exhausted questions indefinitely.

Proposed UI: compact dialogue overlay over the scene for ordinary conversation; larger contract summary for decisions that create obligations. Show current speaker and interlocutor when multiple employees are present. Portraits and clothing reflect the actual persistent character. Dialogue can end naturally, be interrupted by movement, an urgent situation or loss of contact, and resume where valid. Do not silently advance the campaign calendar just because a menu is open. Time behavior during field dialogue must follow existing active pause and scene rules; use explicitly authored durations for meetings or service commitments. Test input, keyboard navigation, controller support if already available, text scaling and subtitle readability.

Author core dialogue in a stable node/choice graph with reusable conditional topics. Separate localized text keys from logic; use Russian and English first and preserve existing localization infrastructure. Historical atmosphere comes from period language, institutions, objects and original writing rather than stereotypes. German ambient greetings or voice recordings are optional later, with subtitles and provenance. No mandatory generative AI, online services or procedural plot invention. Authored ambient variants may be selected deterministically to reduce repetition. Full voice acting is not a vertical-slice prerequisite.

## Character knowledge, relationships and skills

Use the canonical RelationshipSystem: directed personal trust, district reputation, organization stance and formal agreements are separate. Conversation availability may depend on actual knowledge, past encounters, promises, relationship, speaker availability, language ability, role and author-approved story flags. Proposed character skills include communication, negotiation and domain expertise; they can provide contextual replies or improve fictional service terms, but never guarantee consent, access or a desired outcome. Exact scales are balancing decisions.

Represent facts as stable FactId with source, time, status (reported, corroborated, contradicted or uncertain) and authorized recipients as appropriate. Facts are not omniscient: an NPC cannot describe a private event without a plausible observation or report. A rumor is not automatically a confirmed objective. Contradictory accounts remain distinct until resolved by authored evidence. Use the existing journal/evidence system rather than duplicate truth stores. Do not expose undiscovered facts through locked-choice labels.

A meaningful promise, fulfilled obligation, voluntary assistance or witnessed action can affect a relationship through a validated event. Do not reward repeated greetings, replayed choices or repetitive gifts indefinitely. A high trust score must never be the sole route to mandatory story information; use canonical independent sources or explicit alternate outcomes. Preserve the fixed VIC break after CH15 regardless of individual trust. The epilogue reflects specific people and agreements, not a universal morality score.

## Negotiation and agreement model

A negotiation exchanges authored proposals and counteroffers with clearly stated fictional terms: parties, representative authority, scope, price in DM, time/deadline, expenses, deliverables, conditions and permitted cancellation. NPC constraints include budget, availability, professional role, existing obligations and relationship. Not every contract is negotiable; display fixed terms as fixed. Do not confuse a personal promise with a signed company agreement.

Proposed lifecycle: draft -> offered -> accepted / declined / expired; accepted -> active -> fulfilled / terminated / disputed, using explicit legal game transitions. Do not imply actual German legal advice from game rules. Offers may expire when calendar time advances or stock changes. Before acceptance, revalidate funds, capacity, authority and revision. Display changed terms and require fresh acceptance. Apply accepted obligations, ledger entries, time reservations and journal updates atomically. Prevent double payment, duplicate reward and acceptance by unauthorized actors. No automatic manipulation mechanics or real-world procurement routes.

## Technical integration

Proposed stable types: DialogueId, NodeId, ChoiceId, ConversationId, FactId, JournalEntryId, OfferId, AgreementId, PromiseId and DialogueEventId. Speaker references use existing NpcId/CharacterId; organizations use canonical faction IDs. Dialogue definitions are authored data, not executable arbitrary scripts. Nodes carry localization keys, speaker, conditions, choices and typed effects. Conditions are side-effect-free; effects are validated commands referencing authoritative campaign, relationship, inventory, calendar and ledger state. Only accepted choices mutate state. Missing keys or invalid references fail validation rather than silently skipping effects.

Conversation runtime stores current node, context, participants, available choices and revision; durable conversation history stores meaningful decisions, facts, promises and outcomes. Save stable references and reproducible state, never Bevy Entity IDs. Resume or safely close a conversation after loading if participants or conditions changed. Process consequential effects once using stable event IDs. Support cancel/rollback of uncommitted drafts. Validate graph reachability, exits, missing references, impossible conditions, duplicate payouts, unintentional cycles and localization coverage. Allow intentional ambient loops with no repeated consequential effects.

## Staged production

1. After ZM-001–003, use a small authored CH01 conversation fixture around existing arrival/lease, archive/report and Otto's optional lamp repair; preserve mission content and existing alternatives. Exact dialogue requires scenario review.
2. Add one remembered greeting or voluntary offer on the second Waldbrück visit, using canonical dry-room offer if available; test refusal, absence and independent mandatory task completion.
3. Add service dialogue for a simple shop/workshop and one fictional recruitment or contract offer with a ledger-backed acceptance, rejection, expiry and fulfillment. Integrate after relevant domain systems.
4. Expand per district and chapter with authored topics, faction negotiations, team conversations, localization and optional voice assets only as playable scenarios become ready.

Acceptance: dialogue works with active pause and input; unavailable NPC has plausible fallback; optional assistance and refusal are respected; facts do not leak across unrelated speakers; rumor differs from confirmed evidence; personal trust differs from organization stance; save/reload and repeat visits preserve meaningful choices without double rewards; contract terms are visible and acceptance is atomic; required story remains playable without high trust; CH01 remains peaceful; localization is complete for the fixture; legacy mode is unchanged. No dialogue counts, final scripts, numerical effects or voice budget are promised.
