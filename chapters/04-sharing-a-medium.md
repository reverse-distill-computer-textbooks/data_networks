# 4. Sharing one channel among many senders

A shared medium serves many queues through one physical resource. The hard part is deciding who transmits before knowing which queues are nonempty, and doing so with incomplete or delayed feedback. Compare designs by useful payload per unit time, time to first service, tail delay, and fairness. “Collisions per attempt” alone can reward a system that barely lets anyone attempt.

## 4.1 Identify where the coordination lives

An allocator can grant slots ahead of time, grant them on request, or leave senders to contend using observations. Fixed grants have predictable overhead and suit sustained flows. Contention gives a newly active sender a fast path at light load but can spend capacity on retries during a synchronized burst.

### 4.1.1 Long-delay shared links

A satellite hop illustrates the large-RTT case: a sender cannot learn what another sender did in the current short slot before deciding to use it. Treat feedback delay separately from the slot duration. For a toy RTT of 240 ms with 10 ms slots, feedback arrives 24 slots later. A controller that waits one round trip per grant may be slower than one that batches grants.

### 4.1.2 One wire, a controller, several stations

A multidrop line can be represented by a central controller polling endpoints over a shared line. Polling is simple when the coordinator reaches every participant. At low utilization, repeated visits to silent endpoints dominate; skipping them with activity hints reduces overhead but complicates recovery when an inactive endpoint becomes busy.

### 4.1.3 Several taps observing one bus

On a shared bus, a signal arrives at different taps at different times. Sensing an idle local tap cannot guarantee that no other tap is starting a transmission. Compare the maximum one-way propagation time τ with packet duration T; τ/T sets whether sensing can avoid most near-simultaneous starts.

### 4.1.4 Why local radio observations differ

In a radio model, two senders can both reach a receiver without hearing each other. Conversely, a transmitter that is loud at one station may not disrupt a different receiver. Build the model around receiver compatibility and keep sender sensing as separate information; a single global “busy” flag hides both effects.

## 4.2 Contention with or without slot boundaries

The baseline calculation treats shared transmissions as idle, successful, or undecodable. This is a useful back-of-envelope model when receivers do not separate overlapping signals. Check that the assumptions describe the intended medium: capture, multiple packet reception, feedback delay and synchronization all change the numbers.

### 4.2.1 Start from a slotted collision model

Normalize one packet transmission to one slot. If M independent contenders each transmit with probability p, then the probabilities of idle and one success are (1−p)ᴹ and Mp(1−p)ᴹ⁻¹. The remaining probability is at least two attempts. For M=3, p=1/2, both idle and collision can waste slots: idle is 1/8, exactly one is 3/8, collision is 4/8.

### 4.2.2 Evaluate the basic slotted Aloha curve

If independent attempts are modeled as Poisson with mean G per slot, throughput is Ge⁻ᴳ successes/slot, maximized at G=1 with 1/e≈0.368. Count retransmissions in G. For G=0.5 and G=2 the model predicts about 0.303 and 0.271 successes/slot, respectively. More attempts can lower useful throughput; this does not mean every real channel has the same maximum.

### 4.2.3 Stabilize the retry feedback

A large backlog increases the retry attempt load, which can lower throughput and grow the backlog further. A probabilistic controller can estimate the backlog from idle/success/collision feedback and set p roughly to 1/estimated backlog (clipped at one), targeting of order one expected attempt. That is the intuition behind pseudo-Bayesian stabilization, not an exact estimator formula. Binary exponential backoff instead expands a failed sender’s retry window; it reduces repeated overlap but can give recently successful senders an advantage. Under 30 known contenders, p=1/30 yields about 0.374 successes/slot. Delay estimates still require modeling how quickly the estimate tracks bursts and feedback delay.

### 4.2.4 Remove the timing constraint

With continuous Poisson starts and equal packet duration T, another start within T before or T after the tagged start overlaps it. For attempt load G per packet time, the baseline is Ge⁻²ᴳ, maximized at G=1/2 with throughput 1/(2e)≈0.184. The price of no slot alignment is a larger vulnerable interval, not a different packet size.

## 4.3 Resolve collisions by partitioning contenders

An unresolved collision tells you more than “retry later”: it identifies a particular set of senders with outstanding work. Splitting schedules smaller groups before admitting unrelated attempts, controlling the size of the next collision domain.

### 4.3.1 Walk a collision tree

At a collision, use a random bit or a suitable split rule to assign participants to children; visit each child in order, resolving collisions recursively until the queried group is empty or singleton. Example outcomes C,S,C,S,S require five probes to deliver three packets, counting no other overhead. Empty children can waste a probe; a biased split trades a smaller first probe against possible repeated collisions in the large group. Real systems must account for coordination state and ambiguous feedback.

### 4.3.2 Split by arrival order

A first-come-first-served split uses arrival-time intervals as groups. Freeze an interval while resolving its packets, then advance to later intervals. Halving is attractive because independent increments can support analysis, while old-first ordering prevents new arrivals from indefinitely overtaking old ones in the idealized protocol. Later-first rules or round-robin across independent groups make different fairness/latency tradeoffs. Delayed feedback means stations must agree which earlier probe a result describes; otherwise group membership diverges.

## 4.4 Listen before spending a full slot

Carrier sensing can reject some obviously busy starts and exploit quiet opportunities. Its benefit is greatest when the medium state changes slowly over one propagation interval. A low ratio of propagation to packet time helps; it does not cure disagreement about whose receiver can hear whom.

### 4.4.1 Carrier sensing with shared slots

A slotted sensing model starts only at permitted boundaries and treats busy periods as extending for one packet duration. If packets take ten mini-slots and sensing becomes globally consistent after one mini-slot in the toy model, many follow-on attempts can be deferred, but competing starts in the same opening still collide. A throughput calculation must include the different durations of idle, successful, and collision observations.

### 4.4.2 Adapt contention estimates when some slots are busy

In a carrier-sensing controller, idle/collision evidence is meaningful only for intervals in which users were eligible to try. Busy slots suppressed by policy are not evidence for a small backlog. Update the attempt probability using eligible opportunities, or derive explicit observation likelihoods for your chosen timing model. For instance, counting nine payload mini-slots plus one idle contention slot as ten independent idle trials would badly bias a controller.

### 4.4.3 Carrier sensing without global slot boundaries

An unslotted station listens and starts based on the local state. A model can distinguish persistent retries, immediate starts on an idle transition, and randomized waiting before resensing. Immediate starts reduce delay for a single queued sender but can make many waiting stations synchronize at the next idle edge. Model the vulnerable interval using propagation, not the full packet time if sensing works.

### 4.4.4 Combine arrival-ordered splitting with sensing

Keep the split interval as the admission rule, but use sensing to avoid sending another query or payload while a previous transmission is busy. The combination separates fairness (which arrivals are eligible) from channel efficiency (how long an opportunity occupies the medium). In a simulation, preserve ordering and elapsed time separately; a shorter abstract event trace need not imply a lower elapsed delay.

## 4.5 Make reservations to serve work reliably

Reserve future use through a request phase, circulate permission, or poll stations. Repeat transmissions are especially expensive on long links or when payloads are large. Grants amortize coordination overhead across several packets, but a new short flow can wait longer than it would under light-load contention.

### 4.5.1 Reservation with a long round trip

Use a short contention or request phase to select later payload opportunities. For a toy frame with two request slots and eight data slots, the control overhead is at least 20% of equal-duration slots. If only four reservations are filled, utilization of the entire frame is 40%. Frame design trades idle payload slots against request collisions and grant latency.

### 4.5.2 Detecting a collision on a wired LAN

Historical shared-medium Ethernet used detection during transmission to avoid sending a whole colliding packet. A station may only discover a far-end simultaneous start after roughly twice the one-way propagation time: a packet shorter than that interval can finish before the evidence arrives. Slotted and unslotted models differ in contention timing; IEEE 802 standards specify concrete behavior, whereas full-duplex switched Ethernet has no shared collision domain on the point-to-point link.

### 4.5.3 A circulating token on a ring

A token gives permission to transmit, allowing bounded service opportunities when token recovery and per-visit budgets are specified. An idle station may pass it immediately; busy stations can hold it only according to the policy. If a lightly loaded deterministic ring rotates every 20 ms, a uniform arrival sees 10 ms mean wait for the next token. Loaded rotations grow with transmissions. Slotted and register-insertion rings allocate room differently from a free-token ring.

### 4.5.4 Logical permission order on a bus

A token bus puts a logical order over a physical bus, so successor membership and lost-token recovery are protocol state. Polling replaces circulating permission with a central coordinator. An implicit-turn design does not require a visible permission message at each turn, but stations must infer turns consistently. Avoid equating every historical collision-avoidance method with one modern wireless protocol.

### 4.5.5 Increase line speed without ignoring distance

When line rate doubles at fixed distance and packet size, serialization halves but propagation does not. That doubles τ/T and can undermine a shared-bus method designed for smaller τ/T. Historical designs such as Expressnet and Homenet illustrate reorganizing access rather than simply replacing the physical link rate. Compare coordinators, spatial layout and turn overhead instead of treating the design names as modern recommendations.

### 4.5.6 Poll, then split only where contention remains

Choose the granularity of a poll as a trade-off. An individual poll resolves identity but costs one opportunity per endpoint; a group poll can skip many silent endpoints but must split a busy group. With eight endpoints in a tree and only one active, asking each endpoint uses eight probes while querying the whole group yields a singleton immediately under the ideal collision-feedback assumption. At high load, many internal-node collision probes reverse the advantage.

## 4.6 A receiver-specific view of radio links

Use a graph or compatibility relation to ask which simultaneous sender–receiver pairs can succeed. A global arbiter is an abstraction, not an assumption available to every participant. Distinguish sharing across independent parts of the graph from hidden competition at one receiver.

### 4.6.1 Schedule time where for each link it is usable

Time division can assign the same slot to compatible links rather than reserving it across an entire network. For a three-link path in a toy conflict graph, links 1 and 3 can use slot A together when only adjacent links conflict; link 2 uses B. An extra conflict between 1 and 3 would invalidate the two-slot schedule.

### 4.6.2 Resolve conflicts with delayed, local evidence

An absent confirmation can have more than one cause: competing traffic, loss, or incomplete feedback. In a simulation separate the actual outcome from each sender’s observation. Backoff tuned to a global collision flag will behave differently when outcomes are only known after receiver-specific confirmation. Compare throughput and service fairness under both observation models.

### 4.6.3 Range is a connectivity and reuse trade-off

A larger useful range can reduce hops but also makes more simultaneous transmissions incompatible. Model reception and carrier-sensing range separately. A disk-based abstraction is a first pass, not a substitute for link budgets or asymmetric conditions. In a toy line, a direct link saves one relay versus two short hops but may exclude parallel traffic in a larger neighborhood.

### 4.6.4 Add evidence around the receiver

A busy-tone idea is to advertise that a receiver is occupied rather than relying only on hearing the data sender. It can address some hidden-station cases, at the cost of signaling resources and potentially suppressing otherwise compatible sends. In compatibility models, measure newly prevented conflicts and newly denied successes separately; more deferrals are not automatically better.

## 4.7 Pick a policy for a workload, not a name

Use fixed allocation for steady demand with strict timing; randomized access for inexpensive first attempts at low load; splitting to organize a burst; reservation or polling to amortize service across active queues. Compare them under the same propagation delay, packet sizes, feedback visibility and fairness criterion. An occupancy timeline and a collision timeline are different observables.

## 4.8 Reading and testing guidance

When comparing a paper or historical standard with the analytical model, check what it means by a slot, a collision, and the unit used for throughput. For practice, simulate abstract idle/success/collision outcomes first, then add propagation or delayed observation one assumption at a time. That makes it possible to explain which assumption moved the result.

## Exam checks

**Why do fixed slots sometimes beat adaptive contention even when idle slots are visible?** Sustained predictable traffic can use assigned slots without collision or retry delay. Visibility only makes contention more informed, not free.

**Is it safe to compare the 1/e slotted limit to 0.5 payloads per variable-length access event?** No. Normalize both to the same elapsed time or airtime. A long collision event consumes more time than an idle probe.
