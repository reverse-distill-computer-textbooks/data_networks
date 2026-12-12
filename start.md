# Start here

Dimitri Bertsekas and Robert Gallager’s *Data Networks* (1987) connects two questions: how can neighboring nodes transfer a packet reliably, and what happens when many packet streams share resources? This guide follows the first edition from layered interfaces and acknowledgments through queueing, shared-medium access, routing, and flow control.

![Two links share three flows. The first link fixes the rates of two flows; the remaining flow can use the second link’s spare capacity.](diagrams/fair-share.svg)

## Reading path

- **Chapters 1–2:** draw the service boundary before choosing a mechanism. Ask whether reliability is guaranteed across one link or from sender to destination.
- **Chapters 3–4:** state the arrival, service, and feedback assumptions. An average delay model does not guarantee bounded delay for a specific packet.
- **Chapters 5–6:** choose a route with a stated objective first; then check which input rates are sustainable or fair on those routes.
- **Historical context:** names such as ARPANET, TYMNET, Codex, and X.25 are part of the 1987 account. Notes distinguish the enduring model from the printed case study; they do not describe these networks as current deployment advice.

## Stop-and-wait lab

When a frame arrives but its acknowledgment is lost, the receiver and sender disagree temporarily. In the example, the first attempt delivers one item but confirms none; the third attempt confirms it without a second delivery. The receiver identifies a retry by its alternating sequence bit and **acknowledges a duplicate** without forwarding the payload again. The state machine assumes one in-flight message, no reorder or delayed duplicates across completed transactions, and one synchronized opportunity for a reply per attempt. It is not an implementation over a real connection or proof for arbitrary delays.

- [Python | alternating bit](examples/python/alternating_bit.py)
- [Rust | alternating bit](examples/rust/alternating_bit.rs)
- [Independent transaction segmentation oracle | Python](tests/test_alternating_bit.py)

## Progressive filling lab

For a fixed binary flow-to-link incidence matrix, grow unfrozen rates uniformly until a link reaches capacity. Freeze the users of that link; keep growing the others. In the fixture A and B share a 4-unit link, while B and C share a 6-unit link. A and B both stop at 2. C can grow to 4 because B occupies only 2 of the second link’s 6 units. That is the max-min fair rate vector for this particular route assignment, not a rule to maximize aggregate throughput, a bandwidth estimate, or a rate controller.

- [Python | progressive filling](examples/python/progressive_filling.py)
- [Rust | progressive filling](examples/rust/progressive_filling.rs)
- [Independent exact-grid oracle | Python](tests/test_progressive_filling.py)
