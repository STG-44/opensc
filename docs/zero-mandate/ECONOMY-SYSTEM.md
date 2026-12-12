# Zero Mandate — company economy and financial management v0.1

2026-12-13. Owner approved the expanded small-company economy direction: employment, wages, bank/cash, taxes and insurance, property, vehicle trading, depreciation, maintenance, suppliers, commercial contracts, reporting, debt and insolvency risk. Preserve tactical gameplay as the primary loop, canonical campaign October 1990–March 1991, 16 districts/30 chapters, modest rented Waldbrück headquarters and peaceful CH01. This document proposes game rules, not actual German law, historical prices, financial advice or implemented behavior. Exact historical obligations, rates, contracts and balance require separate research and playtesting.

## Scope and core loop

Contract selection -> readiness and cost estimate -> team/equipment assignment -> operation -> accepted outcome -> invoice/payment/expense reconciliation -> rest, repair, treatment, supplies and next contract. Company financial decisions have consequences, but the player should manage people and resources rather than enter accounting vouchers manually. No unlimited army production, construction tycoon or mandatory repetitive contracts. The canonical VIC contract break after CH15 is unaffected by financial success or personal trust.

The first vertical slice only needs a minimal ledger, starting resources defined by authored scenario data, lease/property registration, individual equipment and personnel availability, and idempotent mission outcome. Do not impose unapproved cash or reward figures on CH01. Advanced financing and insolvency are later features, not prerequisites.

## Financial model

All money uses DM, integer pfennigs internally with checked arithmetic. One authoritative ledger, not separate balances maintained by UI screens. Proposed journal with balanced debit/credit postings, stable transaction IDs and source events. Accounts include bank, cash, receivables, payables, debt, capital, fixed assets, income and expense categories. Each payment is distinguishable from earned revenue or an incurred expense. Bank-to-cash transfer changes account balances but not revenue or profit. Book value differs from market value and usable cash. Track committed funds separately from actual balances, and never count an unpaid invoice as spendable money. No floating-point currency arithmetic.

| Category | Examples |
|---|---|
| Revenue | Earned contract fees, approved additional work, ordinary commercial services |
| Operating costs | Wages, rent, utilities, supplies, fuel, delivery, communications and repair |
| Personnel costs | Training, medical evacuation, treatment, rehabilitation, agreed compensation and insurance |
| Capital transactions | Vehicle/property acquisitions, improvements and disposal proceeds |
| Financial obligations | Supplier invoices, employee pay, rent, simplified tax obligations, loans and installments |
| Noncash accounting | Depreciation and impairment, distinct from cash spending |

Starting capital, fees, wages, taxes, asset prices, interest and insurance terms are unapproved until historical and balance review. Use explicitly labeled fictional fixtures for engineering tests. No use of modern EUR, online banking or anachronistic payment interfaces. Represent banking through period-appropriate account statements and authored settlement events; abstract paperwork rather than require manual visits for every transaction.

## Contracts and payment

Contracts reference existing faction/offer/agreement records. Terms include parties and authority, permitted scope, fixed fee or authored schedule, advance if any, expense reimbursement, deadline, deliverables, partial outcome rules, cancellation and payment due date. Negotiations follow DIALOGUE-SYSTEM.md; do not create a duplicate contract authority. Preview expected net cash effect, uncertain expenses, commitments and time before acceptance. Reserve only resources actually committed. Advances create appropriate settlement obligations; final payment reconciles advances rather than paying the full contract twice. Generate invoice or settlement event only after authorized outcome acceptance. Partial success or failure uses authored terms, not automatic full payment. No universal relationship-based discount or guaranteed payment.

Optional lawful commercial contracts may include delivery, vehicle transport, maintenance, facility repair, investigation, civilian assistance and other approved campaign activities. Use existing districts and bounded offers, schedules and actual employee/vehicle availability. Reward meaningful completion once. Avoid infinite grinding to finance compulsory story progress. Ordinary NPC services can be suppliers or customers when authorized by scenario data.

## Employment and compensation

Employment agreements specify role, base pay, pay period, permitted assignments, agreed premiums, expenses, applicable insurance/benefit coverage, notice or termination terms and outstanding obligations. Exact terms fictional until researched. Wages accrue or become due through calendar events; employee pay does not depend exclusively on whether a client has paid. Show the player upcoming payroll and cash reserve. Training, leave, injury, treatment and restricted duties affect availability; never erase earned wages or career history. Reassignment and contract amendments require valid consent and prospective effective dates. NPCs may decline new offers or leave through authored and validated processes. No forced labor or automatic dismissal of disabled employees.

## Assets, property and suppliers

Property is rented or owned under distinct rights. The original 12 x 8 m HQ stays rented at the start. Later allow authored leases for garages, workshop rooms, storage or additional office space, and limited purchase of suitable property after scenario approval. Rent/deposits, recurring costs, access, condition, capacity and repair are separate. No unlimited base expansion or forced loss of canonical HQ. If HQ becomes inaccessible by plot, preserve the approved alternative management interface.

Vehicles and equipment use existing unique asset IDs, condition, configuration, ownership and location. Market offers contain actual available items, date/region, owner, agreed condition, price and delivery time. On purchase or sale, validate rights, cash, reservations, delivery and occupancy; ownership changes atomically with ledger and inventory. No sale of someone else's items, duplicate assets or sale of an occupied/committed asset without an explicit resolved transition. Official or restricted equipment is not freely available. Vehicle market and supplier rules remain abstract fictional game systems, not real-world procurement pathways.

Maintenance uses meaningful wear/condition, scheduled servicing, repairs, parts and workshop time. Model depreciation as a simplified periodic noncash valuation adjustment; do not reduce cash merely because a vehicle ages. Separate historic purchase cost, improvements, book value and condition-based market quote. Asset sales record proceeds and disposal separately. Full tax depreciation and accounting rules are outside initial scope.

Suppliers have region/date, stock, hours, delivery capacity, price offers and reputation links. Replenishment is event-based, not a national economy simulation. Local residents retain their own property and businesses. Relationship effects depend on known events and valid agreement terms; no automatic supply access for all factions. Orders can be accepted, reserved, delivered, canceled or disputed with explicit transitions.

## Taxes, insurance, debt and financial distress

Use a deliberately simplified, period-plausible fictional company policy configuration with due dates, taxable basis abstraction, contributions and insurance terms. No modern tax rates assumed, no representation of actual German tax or employment law. Historical research must distinguish region, date and company form before assigning legal terminology or numeric rates. The player receives a clear forecast and summarized obligation; bookkeeping is automated and can be reviewed. Insurance coverage, premium, deductible/limit, claim eligibility, payment timing and denial reasons are explicit fictional terms; medical care is not automatically denied because a claim is pending.

Later allow limited loans or authorized deferred payment, with principal, interest, due dates, installment schedule and disclosed consequences. Interest and rounding rules must be deterministic and tested. No hidden compounding or automatic debt creation. Financial distress starts with warnings of projected shortage, then overdue obligations and explicit recovery choices such as deferring optional purchases, negotiating a permitted payment plan, selling uncommitted company assets or accepting eligible contracts. No automatic bailout, infinite borrowing or confiscation without authored rules. A failed company can enter a clearly explained restructuring/termination outcome, subject to campaign review; do not silently rewrite the 30-chapter canon or create an unavoidable early softlock. Preserve a viable path through mandatory story tasks or an explicit authored early ending. Exact thresholds, bankruptcy outcomes and recovery design remain proposals.

## Finance interface and automation

Headquarters finance view shows bank/cash, reserved cash, available funds, overdue/upcoming obligations, receivables, net operating result, asset register and cash forecast. Contract screen shows fee, expenses and expected margin; recruitment shows pay and future obligations; vehicle screen shows ownership and total cost; debrief shows earned vs received amounts and committed expenses. Optional filters and journal detail allow audit, but ordinary transactions automatically post when game events complete. Provide alerts before payroll, lease, repair, tax or debt due dates; show forecast assumptions and uncertain receivables. No time advances from simply opening the UI. No repeated settlement on reopening a report.

## Technical integration and invariants

Proposed IDs: LedgerAccountId, TransactionId, PostingId, ObligationId, InvoiceId, PaymentId, EmploymentId, AgreementId, AssetId, LeaseId, OrderId, PolicyId, ClaimId, LoanId. Reuse canonical IDs and domain records where they exist. Every consequential transaction balances, references a valid source event and applies exactly once within a validated atomic campaign command. Rejected commands leave state unchanged. Ledger is the authority; derived reports reconcile to it. Use one campaign calendar with chronological catch-up and deterministic ordering for simultaneous obligations. Pending jobs, schedules, contracts, balances/ledger, idempotency keys and asset references survive save/load. Prevent double collection, double spend, overlapping assignments, negative stock and overflow. Explicit schema migrations preserve old saves; unknown historical transactions remain unknown instead of inventing bookkeeping. Legacy training stays isolated.

## Staged production

1. ZM-001–005: minimal campaign money/ledger and lease/mission outcome integration, no invented canon amounts. Test balanced posting and repeat debrief/save/load. Establish initial financial summary in HQ.
2. Add bounded contract receivable/payment, employee wage and lease due events, simple supplier purchase/sale and repairs with shared inventory and calendar. This is the minimal economic loop for the vertical slice and connected operations.
3. Add asset valuation, training/medical obligations, supplier delivery, property leases, automated reports and simple cash forecast as relevant domain systems arrive.
4. Add researched/fictionalized taxes, insurance, loan schedules, arrears and authored financial distress resolution only after historical review, balance testing and owner approval of campaign consequences.

Acceptance: balanced journal, correct DM arithmetic, cash transfers do not change profit, unpaid invoices are not cash, asset sale and depreciation do not duplicate money, advances reconcile, recurring obligations settle once on calendar advance/load, reservations prevent double spending, employment and insurance terms are explicit, financial distress has transparent options, mandatory story remains feasible, reports match actual state, original legacy behavior preserved. No final prices, tax rates, financial thresholds, new assets, code or tests are supplied by this specification.
