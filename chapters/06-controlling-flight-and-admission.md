# 6. Controlling data in flight and admitting load

Window control bounds outstanding work; rate regulation constrains how rapidly new work enters. Both organize who waits, where the waiting happens, and which flows have access when demand exceeds service. Neither a window value in packets nor a ceiling in bits per second is meaningful without the associated feedback, averaging interval and burst assumptions.

## 6.1 Choose the boundary where waiting is tolerable

If sources can inject faster than the bottleneck serves, queues grow somewhere. A good design may move excess waiting to the source, where it is visible and where pressure can be attributed to the requesting application, rather than consuming shared buffers inside the network. Distinguish controlling traffic for a single receiver's storage from managing contention for shared link resources.

### 6.1.1 Balance delay, fairness and overflow

In a toy bottleneck serving 10 packets per second, continuously accepting 13 creates backlog at 3 per second until finite buffers reject work. Larger buffers postpone overflow but cannot stabilize the offered load; eight already-queued equal-size packets add about 0.8 seconds of waiting at the stated service rate, ignoring overhead. Conversely, a policy that never permits backlog may waste capacity during short bursts. Fairness is relative to a unit such as source, route, session or agreement; per-session equality need not be per-customer equality.

## 6.2 Credit loops limit outstanding work

A sender spends credit when adding work and replenishes credit on the corresponding completion/permit. Reason by invariant: free credits plus charged outstanding transmissions equals the window capacity. The scope of the loop determines which buffers are protected and which round-trip delay limits effective rate.

### 6.2.1 End-to-end credit: the bandwidth–delay product

If a window allows W packets in flight and the effective feedback round trip is R seconds, throughput cannot sustainably exceed W/R packets per second; it is also bounded by the bottleneck. For a 100-packet/s path and base RTT 0.08 s, W=4 caps a smooth lossless stream around 50 packets/s, while W≈8 can cover the base bandwidth–delay product. Raising W far beyond 8 often fills queues rather than raises throughput. A receiver-limit or fixed window does not itself adapt to multiple concurrent sources, changing RTTs, acknowledgment bursts, or foreign bottlenecks.

### 6.2.2 Link-by-link credit on a virtual circuit

A downstream node can permit bounded outstanding work at its upstream neighbor, then return permits as buffer slots free. Feedback runs over a shorter path, and bursts can be blocked close to the overloaded hop. In a circuit with 2 slots at one hop and 3 at the next, the first hop can never consume 3 first-hop slots simply because a separate downstream permit remains. Track the occupancy of each protected resource and how the stall propagates upstream. Local buffers and credit bookkeeping grow with the number of circuits; progress requires a consistent resource dependency scheme.

### 6.2.3 Isarithmic control: share a finite population of permits

The isarithmic method bounds the aggregate number of packets in the network by associating packets with permits (“choke packets” or deliberately circulating tokens in some descriptions). Entry consumes a free permit and departure returns it to the free population. With 100 total permits and 94 attached to packets, a batch of ten requests can admit at most six before departures. This directly constrains aggregate occupancy but not distribution: the network can be below its aggregate cap while one node is congested, and a scarce free permit can be stranded far from the sender that needs it. Compare it with end-to-end windows, which usually charge an individual path rather than a shared population.

### 6.2.4 Apply credits at the user's service interface

A network-facing user can also limit open transactions instead of counting only transmitted frames. Four request permits with a mean acknowledgment or response wait of 0.2 seconds imply at most about 20 completed requests per second at full utilization and steady average conditions. The return event must match the resource being held: packet receipt is not automatically application completion. A higher-layer retry must not release capacity still occupied by the original work.

## 6.3 What early networks chose to measure

The examples in this section illustrate different protection boundaries: ARPANET evolved its host and subnet mechanisms; TYMNET and SNA illustrate the role of established logical channels and session pacing; Codex combines control with route/resource choices; X.25 illustrates windows with local link and virtual-circuit scope. Treat these as case studies, not as equivalent protocol specifications. Trace one synthetic item from entry to release: determine what acknowledgement, buffer transfer or other event permits the next item, and note which component still retains state.

## 6.4 Explicit source-rate adjustment

Instead of directly bounding how many packets remain unacknowledged, a controller can compute or approximate rates admitted at sources. An average rate constraint alone does not prevent arbitrarily large bursts; implementation usually needs a traffic envelope or pacing. Distinguish the optimizer's steady rate from the transient behavior of the feedback system that estimates and applies it.

### 6.4.1 Joint routing and admission via utility and congestion costs

A flow is worthwhile if the marginal utility of admitting it exceeds the marginal cost along its eligible route. In a model with utility U(r) and link costs Cₑ(fₑ), maximize ΣU−ΣC subject to flow conservation and applicable caps. With one link, U(r)=4r−r²/2 and C(r)=r²/2, the objective is 4r−r², maximizing at r=2; if an installed cap is 1, the constrained optimum is 1 instead. A higher offered demand is not proof that all of it should enter. Congestion prices serve as local summaries of shared constraints; price units and measurable utility both need justification.

### 6.4.2 Max–min fairness and progressive filling

[Run the max-min progressive-filling lab](../start.md#progressive-filling-lab).

A feasible allocation is max–min fair if increasing one flow requires reducing another whose current rate is no larger. With fixed routes and capacity-only constraints, increase all unfrozen equal-weight flows equally until a link saturates, freeze flows using that link, then continue with remaining capacity. Example: link X has capacity 8, Y has capacity 10; flow A uses X, B uses X and Y, C uses Y. Raise all to 4; X then freezes A/B. Y can still raise C to 6, giving (4,4,6). Max–min fairness is not simply “equalize all rates” and is not generally the same objective as maximizing total throughput.

### 6.4.3 Estimate and apply rates despite stale measurements

A practical controller measures congestion over intervals, reports it despite delay or loss, and adjusts pacing gradually. Use a short trace to see why aggressiveness matters: with capacity 8 and two controllers each jumping from 2 to 6 after the same low-load report, the next combined offer is 12, causing backlog. Then both can overreact downward because the reported backlog describes a previous offer. Assess convergence, burst size, queue excursions, feedback overhead and adaptation to disappearing flows, not only whether the target allocation is mathematically feasible.

## 6.5 Recap: rate, buffer, and fairness are not synonyms

A per-path window bounds outstanding data but proportionally penalizes slower acknowledgment loops at the same W. A permit pool guarantees an occupancy count but does not ensure that every scarce link is fairly shared. A computed rate target may be fair but need a separate burst bound for practical buffering. Use the guarantee that matches the failure to prevent: overflow, excessive delay, or starvation.

## 6.6 Reading and modeling checklist

When comparing mechanisms, list the controlled boundary, what is measured, who stores state, whether the release signal marks receipt or processing, and what happens if control information is late. Reuse Chapter 3 for average delay and Chapter 5 for feasible flows. These models do not imply a particular contemporary congestion-control implementation.

## Practice with answers

- **W=12, R=0.3 s, bottleneck capacity 25 packets/s. Which constrains steady throughput?** The bottleneck: the window bound is 40 packets/s but the link serves at most 25 packets/s.
- **Why is a fixed number of global permits not a fairness policy?** It limits total occupancy but does not specify how users obtain permits, where permits are available, or which links users share.
- **Can doubling a saturated session's window double its goodput?** The bottleneck may already be busy continuously; extra outstanding data then tends to increase queue and feedback time, not sustainable completion rate.
