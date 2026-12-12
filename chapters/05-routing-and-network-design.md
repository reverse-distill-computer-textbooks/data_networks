# 5. Choosing routes and designing the network

Routing decides where packets go given an installed network; topology design decides which links to install and how much capacity to give them. Both concerns can change the apparent meaning of “shortest.” An empty three-hop path may beat a busy two-hop path. A lightly used backup link can be valuable even though it looks wasteful in the normal traffic matrix.

## 5.1 Separate the path from its forwarding implementation

A routing method collects or estimates state, decides which paths to use, and gives forwarders a compact instruction such as a next hop. Think about each activity on its own timescale: packet forwarding is fast, control messages and reconvergence are slower, and changing a physical topology is slower still. For example, an offline route computed in less than a millisecond may still be unsuitable if its link-state inputs are older than the underlying changes.

### 5.1.1 Objectives and state costs

Reasons to route include reachability, low delay, economical capacity use, predictable service, and recovery after failures. These can conflict. A backup with longer delay but different failure dependencies is preferable to a backup that traverses the same conduit. Compare control overhead, responsiveness, transient forwarding consistency and steady-state quality rather than judging solely by shortest-path length.

### 5.1.2 Early choices: datagrams, labels and sessions

The ARPANET case shows datagram forwarding driven by changing routing tables. TYMNET and SNA illustrate routing with more session/path state: a path is set up and forwarding can refer to established state rather than make a new path choice for every datagram. With two paths and a changing load, per-datagram changes can affect packet order, whereas a fixed session path can preserve ordering but still become congested. Neither usage alone implies a reliable transport service. The historical examples are not current deployment instructions.

## 5.2 Compute routes from weighted graphs

Represent switching points by vertices and feasible transmissions by edges. State the meaning of an edge's weight before minimizing anything: hop count, static delay, administrative preference and marginal congestion cost are not interchangeable. A shortest-path calculation is a snapshot; it cannot establish that measurements used as inputs will remain valid after traffic moves.

### 5.2.1 Reading an undirected graph

Undirected edges model links only when the connectivity and relevant cost are symmetric. A path is a sequence of neighboring vertices; without negative weights, a repeated vertex can be removed without increasing path cost. Use directed edges if available rates, delay, or admission differ by direction. For example, a forward cost of 1 and return cost of 10 cannot be represented faithfully by the average 5.5.

### 5.2.2 Connect everyone without paying for all edges

A minimum spanning tree minimizes total selected edge cost while connecting the vertices of a connected undirected graph. One greedy route is to add edges by increasing weight, skipping any that join vertices already in the same component. Cut reasoning establishes safety: a cheapest edge crossing a cut can be exchanged into some optimal tree. On a triangle with edge weights 3,4,5 the minimum tree costs 7; the endpoints of the omitted edge are now distance 7 rather than 5. An economical tree need not preserve shortest paths and loses connectivity if any one edge fails.

### 5.2.3 Relax distances rather than enumerate walks

Relaxing u→v checks whether the best currently known cost to u plus the edge cost improves the label at v. Bellman–Ford's synchronous recurrence is exact for walks of at most k edges after k rounds; a shortest simple path has at most V−1 edges. Improvements after that can indicate reachable negative cycles. Dijkstra finalizes the minimum tentative label under nonnegative edge costs. Floyd–Warshall builds all-pairs distances by allowing one more potential internal vertex per iteration; update d(i,j) with min(d(i,j),d(i,k)+d(k,j)). Pick by weight assumptions and how many sources need answers. A→B cost 5, A→C cost 2, C→B cost 1 gives A→B cost 3; “choose the outgoing edge with the lowest cost” alone is not a general shortest-path algorithm.

### 5.2.4 Improve labels with asynchronous neighbor information

For destination t, use dᵢ(t) = minⱼ(cᵢⱼ + dⱼ(t)) with dₜ(t)=0. Each vertex can update after receiving a neighbor's latest estimate rather than wait for a global round. In the fixed connected positive-cost setting with sufficiently fair updates and delivery, converged labels solve the shortest-path problem. After a cost increase, stale neighbors may temporarily cite routes through each other. Distinguish that distributed transient from a running priority queue in a single process. Verify both a converged snapshot and what can happen while information is traveling.

### 5.2.5 Feedback may destabilize adaptive routes

When a path measure includes queueing dependent on traffic, choosing the current cheapest route changes the next measured costs. In a toy two-path network with 8 units of demand, moving all 8 on every update can make the previously empty route appear cheap on alternate steps. Split, damp or slow decisions and evaluate the feedback delay. Datagrams can move in bursts in response to updates; virtual circuits often shift load as sessions arrive and leave, changing the time constants rather than eliminating instability.

## 5.3 Distribute topology observations without treating stale reports as current

If every vertex computes paths from the same topology database, a change report must reach participants and supersede old reports. Duplicate suppression, freshness, restoration after a loss, and consistent endpoint identity are separate properties. Measure how long it takes to rebuild a coherent view, not just how fast a single notification crosses one edge.

### 5.3.1 Bounded flooding in the ARPANET example

The chapter uses ARPANET to explain transmitting newer topology observations onward while recognizing duplicates and older versions. On a triangle, without duplicate suppression a report can circulate after everyone has learned the event. Version information and bounded lifetime give a receiver a basis for distinguishing repeated observations from new ones; they do not make distinct sources' reports arrive simultaneously.

### 5.3.2 Recover missed updates without depending on repeated announcements everywhere

Event-triggered dissemination avoids repeatedly broadcasting unchanged state but requires mechanisms to survive loss, restart, and disagreement between neighbors. Use acknowledgment or state reconciliation to distinguish “neighbor has this update” from “I sent it.” In a chain A–B–C, one lost B→C report without any repair leaves C stale indefinitely even though A and B agree.

### 5.3.3 Alternatives to a globally interpreted vintage number

Topology broadcast still needs an explanation of how an old report is detected or superseded when an update identifier is not carried as a general sequence number. One can reason using the synchronized state or ordered delivery between adjacent participants, or compare consistent snapshots. The point is to identify what evidence that protocol uses instead, and under which restart/delay model it is sound. Do not infer that a payload with a wall-clock timestamp automatically supplies total order or temporal freshness.

## 5.4 Optimize flows and plan expensive links on different timescales

A feasible flow conserves each commodity at intermediate vertices and balances its demand at its source and destination. Let fₑ sum all commodities on edge e; penalize load via Cₑ(fₑ), or enforce installed capacity separately. Demand forecasts and edge-cost models are assumptions, not measurements of future performance. Troubleshoot separately whether the flows can fit the topology at all and whether a current allocation is wasteful.

### 5.4.1 Decide which variable can change

An existing network calls for changing routes or traffic admits. Capacity assignment changes installed service rates, while topology selection changes connectivity itself. For example, if two neighborhoods share one feeder with capacity 20 and demand 24, rerouting inside either neighborhood cannot alleviate the feeder unless there is a path across a different cut. Linking another feeder is a topology decision; upgrading the shared link is a capacity decision.

### 5.4.2 The backbone: trade service rates against budget and resilience

If fixed load f on a link with service c is modeled as M/M/1, its time in system grows like 1/(c−f) under c>f. Buying capacity at a heavily loaded cut can be more useful than buying it at lightly loaded edges. In a discrete upgrade catalog or with uncertain demand, local upgrade/swap heuristics are useful but generally do not certify optimality. Evaluate any design under failure scenarios as well as expected load. A spanning tree cheaply connects the sites; adding a reasonably independent bypass may produce a much larger gain in failover availability than buying speed on the original link.

### 5.4.3 The access side: choose attachments and concentrators

Access design groups endpoints behind attachment points or concentrators, balancing installation costs, feasible aggregate port load and failure domains. As a toy example three offices with demand 4 each might each be close to concentrator A, but its capacity 10 cannot carry all 12; one must use B, or A must be upgraded. Independent nearest-site assignment ignores the very capacity the grouping is meant to provision.

## 5.5 Use marginal cost as the equilibrium condition for system-optimal routing

With differentiable convex separable edge costs, an optimum places traffic for each demand only on paths with minimum sum of current edge marginal costs C′ₑ(fₑ), subject to the stated feasible-flow model. If a used path has strictly larger marginal cost than another eligible path, shifting a small amount reduces total cost. For two paths with costs a² and 2b² and a+b=6, balance 2a=4b, giving (4,2), total 24, versus (3,3), total 27. Equating a² and 2b² instead solves a different problem. Hard capacity constraints may add shadow prices or make an otherwise cheap path unavailable.

## 5.6 Move in feasible directions

Let y be another feasible flow and f the current one. Every point f+α(y−f), 0≤α≤1, obeys the convex feasible constraints. The directional derivative ∇C(f)·(y−f) tells whether a sufficiently small positive step improves the objective. At f=(6,0) in the example above, y=(0,6) gives derivative −72. Sending everything to the currently cheap path is not appropriate: α=1 gives cost 72, while line search gives α=1/3 and cost 24.

### 5.6.1 Frank–Wolfe: paths as a linear minimization oracle

Replace the nonlinear cost locally by edge marginal costs, find the best feasible solution y for that linear objective, then move partway toward it. With only demand-conservation constraints and no shared hard caps in that subproblem, y is obtained by giving each commodity a shortest marginal-cost path. The gap ∇C(f)·(f−y) bounds suboptimality for convex C and a true linear minimizer. With hard shared caps the subproblem need not decompose; pretending it does can produce infeasible directions.

## 5.7 Project a search step back into the permitted region

With no constraints, a gradient step changes the coordinates opposite their local cost slopes. Nonnegativity can be enforced by zeroing negative coordinates, but flow feasibility also imposes conservation and fixed demand; clipping alone is insufficient. If a toy two-path demand equals 6 and a trial vector is (5,3), its Euclidean projection on a+b=6, a,b≥0, is (4,2), not (5,3). Scaling, projections tailored to active paths, and sensible step sizes matter. Learn the distinction: Frank–Wolfe optimizes a linear function over the constraints; projected gradient computes a nearest feasible point to a trial vector.

## 5.8 The Codex case: routing and congestion jointly matter

Read the historical Codex case as an engineering example in which measured network conditions, path choices, admissible load and session behavior intersect. For a toy design with two parallel links, trading a short extra detour for reducing one overloaded queue can improve the system even if the average hop count increases. This is an invitation to compare testable objectives with fixed-load shortest path, not to infer undocumented details about the deployed network.

## 5.9 Recap by failure mode

A bad topology snapshot yields the wrong routes even when the shortest-path computation is perfect. Stale distributed labels can be transiently wrong even after a topology failure is detected. A correctly converged route can still perform poorly if the weights do not capture congestion. Name which of these concerns applies before prescribing shorter paths, faster dissemination, or more link capacity.

## 5.10 Reading graph and routing results critically

A proof of shortest paths assumes a definite graph and, depending on the algorithm, restrictions on weights. Distributed or adaptive performance claims also need a message-delay and traffic model. For a reliable reading exercise, write out the input assumptions and one counterexample if each is removed: a negative edge for greedy finalization, or one missing update for a dissemination scheme with no repair.

## Practice with answers

- **Is the cheapest way to connect every vertex necessarily a good low-latency network?** No. A spanning tree minimizes total installed edge weight, not path stretch; it has no alternate paths.
- **Two paths have equal nominal latency. Must a network optimizer split traffic equally?** No. What matters is marginal capacity cost; path constraints and different cost slopes change the optimum.
- **Why does selecting a new path nearly instantly not guarantee rapid recovery?** Dissemination and lookup-table installation have their own delays, and routers can temporarily disagree.
