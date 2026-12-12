# Zero Mandate — strategic travel and logistics v0.1

2026-12-13. Owner approved connecting the 16 existing districts through a persistent strategic transport network: personnel, vehicles, freight, road travel, rail and sea where appropriate, supplier deliveries, recovery, business travel and regional services. This is a proposed game design, not implemented functionality or verified historical transport geography. Preserve October 1990–March 1991, 30 canonical chapters, the rented Waldbrück headquarters, peaceful CH01, existing map IDs and legacy mode. No seamless reconstruction of all Germany is required. Exact route connections, historical services, distances, schedules, fares and access rules remain subject to research and scenario review.

## Strategic map

Represent districts as stable map nodes and connections as authored transport links. Nodes may include non-playable transfer/service points where justified, without adding mandatory maps or new plot locations. Each district retains its own terrain, local routes, NPCs, assets and persistent changes. A strategic journey advances the shared campaign calendar and changes locations; a tactical journey inside a loaded map uses the existing movement/vehicle controller. Do not confuse strategic travel with render-sector streaming or duplicate maps for later visits.

The approved district roster remains:
| ID | District | Regional reference |
|---|---|---|
| M01 | Still Water / Waldbrück | Harz, permanent hub |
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

Names follow the GDD working translations. These regional references are not exact real coordinates or an approved route topology. The initial network fixture is M01–M02–M03; exact edges and intermediate nodes are proposals pending the canonical chapter/location documents and period transport research. Rail access is a candidate for M06/M16, maritime links for coastal M10/M11, not automatic direct links or proof of actual historical schedules. M13 does not imply that an operational air service or aircraft is available to the company.

## Transport modes and route constraints

| Mode | Game-level purpose and limits |
|---|---|
| Company road vehicle | Personnel/cargo, actual seats, load, fuel, driver availability, vehicle condition and route compatibility |
| Hired road transport | Contracted service, actual capacity, quote, pickup/dropoff window, regional availability |
| Passenger rail | Scheduled transfers for people and permitted luggage; tickets and transfers where authored |
| Rail freight | Supplier shipments and eligible heavy cargo; abstract terminals, handling, lead time |
| Ferry or coastal service | Authored coastal connections, passenger/vehicle/cargo compatibility, weather and schedule constraints |
| Recovery/towing | Suitable contracted or company recovery service, damaged asset reservation and repair destination |
| Medical ground transfer | Existing evacuation and treatment rules, qualified personnel/equipment and destination availability |
| Exceptional external aviation | Only when explicitly authorized by canonical scenario and service availability; no owned helicopter or routine air network |

Every transport service uses abstract, authored game parameters. Do not model real-world restricted access, operational bypass methods or actual infrastructure vulnerabilities. Use period-appropriate travel information: paper timetables, telephone calls, tickets and freight documents. The strategic interface can display the computed plan without implying modern GPS or online booking technology.

## Route planning and execution

A proposed transport graph records LinkId, endpoints, supported modes, authored travel time/distance, schedule/window, cost model, capacity/access flags, season/weather constraints and availability revision. A deterministic bounded graph search can offer feasible alternatives optimized by estimated time, total expected cost or ordinary comfort; do not assume a simple straight line or automatically shortest route is usable. Exact algorithm and weights follow a small fixture and code review.

Plan shows departure, expected arrival, transfers, driver/passenger/cargo assignments, expected fuel and fees, rest/condition implications, availability on arrival and any deadline conflict. Clearly distinguish an estimate from a confirmed service. Validate each leg, permissions, stock, seats, capacity, driver competence/qualification, vehicle condition, funds and destination access before acceptance. No mandatory route-planning minigame for ordinary campaign transitions.

Travel lifecycle: Draft -> Reserved -> Departed -> InTransit -> Arrived, with explicit delayed, interrupted, canceled or failed outcomes. Reserve people, vehicles, cargo and funds before departure; release or reconcile reservations when a plan changes. A character or item cannot exist simultaneously in two districts or be assigned to a conflicting mission, training job, treatment or journey. While traveling use a stable TransitLocation, not an invisible duplicate at source/destination. On arrival atomically update locations, actual costs, resource usage and meaningful condition, then make the group available subject to existing medical and role constraints.

Strategic time is advanced through explicit player action or scheduled events; reading a map does not advance time. No per-frame simulation of hundreds of kilometers. Travel can be summarized on the strategic map; local drivable routes remain available where authored. A mandatory mission transition may use its canonical journey and controlled timing. Interruptions are bounded game events with clear choices, not invented combat ambushes or arbitrary delays. No mandatory surprise hazard in CH01.

## Fuel, wear and readiness

Use the existing vehicle condition, fuel, capacity and configuration records. Abstract consumption depends on vehicle family, journey length, load and surface/weather profile where relevant; use designer-authored estimates until historical/vehicle tuning is reviewed. Fuel is deducted from the actual vehicle tank and refueling is a validated service or inventory/ledger operation. No negative fuel, duplicate purchases or invisible replenishment between visits. If the estimate becomes invalid, stop or revise the journey through an explicit bounded outcome rather than teleporting a vehicle.

Long travel affects character readiness, sleep/rest opportunities, clothing comfort and availability using CHARACTER-NEEDS.md; do not duplicate fatigue penalties. Vehicle wear and delayed service feed existing repair jobs. Distinguish travel time from time spent resting, loading, waiting or receiving treatment. Do not promise realistic real-world consumption or medical outcomes from game values.

## Logistics and regional markets

Supplier order: quoted -> accepted -> reserved -> dispatched -> delivered -> received, with partial delivery/cancellation/dispute as authored alternatives. Shipment identifies unique items or quantities, source and destination containers, carrier/service, cost, expected arrival and ownership/transfer conditions. On dispatch, move goods into a transit container; on receipt, validate actual destination capacity and apply inventory/ledger changes once. Do not make paid but undelivered goods immediately usable. A partial delivery retains remaining obligations. Use existing suppliers, local businesses, stock schedules and regional/date gates rather than a separate economy.

Company logistics can assign deliveries and vehicle recovery to available qualified employees or external services, within authorized costs. Support personnel trips independently of company vehicles; an employee arriving by rail does not bring a car unless a separate vehicle shipment is confirmed. Distinguish personal belongings and company cargo. Recovery reserves the actual damaged vehicle and suitable service, verifies destination capacity, then updates condition/location and repair obligations. Medical transport reuses the approved evacuation model and external facilities; never treat shipment as a duplicate medical outcome. No general access to official/restricted equipment or services merely because a district has them.

Regional markets differ by authored availability, supplier schedules, date and conditions. Avoid an infinite universal shop. Trade and deliveries link to economy, dialogue and actual stock, without forcing price arbitrage or repetitive hauling to progress the story.

## Persistence and UI

Use one CampaignState and DistrictState authority. Proposed stable types: TransportNodeId, TransportLinkId, RoutePlanId, TravelJobId, ShipmentId, TransitLocation, ServiceOfferId, ReservationId and TravelEventId. Reuse CharacterId, VehicleId, ItemInstanceId, AgreementId, ObligationId and inventory/ledger authorities. A location is exactly one of district/place, transit, or another explicitly valid unavailable state. Save current leg, departure and expected completion, resources reserved/consumed, actual location, pending events and event IDs. On calendar advance/load process due events in stable chronological order; do not charge, deliver or arrive twice. Validate references and version migrations; do not invent historical journeys for legacy saves. Travel plans use immutable graph snapshots for calculation and revalidate availability on commit.

Strategic map uses the established visual direction: clear regional nodes and routes, selected team/vehicle, known services, route preview, arrival time, expected cost and conflicts. Do not expose hidden NPC locations or undiscovered routes merely because they exist in the simulation. Company asset roster displays known current district, in-transit status, next scheduled assignment and readiness. Show a delivery queue and optional filters. Provide concise alerts for significant changes, not each leg or routine refueling. User can cancel uncommitted plans and delegate ordinary logistics within authorized limits.

## Staged production

1. After ZM-001–005, define a minimal stable-ID location/transit state and a small authored graph fixture using M01/M02/M03 references. Test route feasibility, calendar and reservations without inventing canonical travel distances. Preserve existing M01 revisit behavior.
2. Integrate road journey and one delivery job with actual people, vehicle, cargo, fuel and ledger, after transport/inventory/calendar foundations. Use original data, scratch fixtures and explicit arrival/abort outcomes. Do not require building all three maps to test the domain model.
3. Connect the first playable regional scenarios after vertical-slice acceptance. Add external service/rail/ferry options only where justified by era, region and authored gameplay; review historical routes, schedules and pricing before claiming authenticity.
4. Expand regional markets, recovery, multi-leg shipments and off-screen scheduled journeys as remaining districts become playable. Profile graph queries, event catch-up, save size and streaming boundaries. A world map is a coordination layer, not a promise of an explorable continuous country.

Acceptance: no duplicated people, vehicles or cargo; validated seats/capacity/ownership/funds; no negative fuel; explicit transit and arrival state survives save/load; interrupted/canceled journeys reconcile reservations and payments; delivery completion applies once; arrival time and readiness match the campaign calendar; known information only; canonical chapter dates/alternatives and peaceful CH01 preserved; no full-country real-time simulation; legacy mode unaffected. Exact connections, fares, transport services, schedules, travel durations, UI art and algorithms remain implementation/research decisions. No code, tests, assets or deployment supplied by this design.
