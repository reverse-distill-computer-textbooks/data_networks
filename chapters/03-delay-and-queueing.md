# 3. Modeling network delay

A link specification tells you how quickly it serves work, not how long a packet waits. Delay comes from the interaction of traffic timing, packet sizes, scheduling and capacity. Work with a clearly stated system boundary: waiting room alone, server plus waiting room, or the entire route.

## 3.1 What a delay model is for

Separate propagation (distance divided by signal speed), serialization (packet bits divided by link rate), and queueing. Switching can add processing time or cause packets to be serialized again. Store-and-forward links need an entire packet before forwarding; an unloaded path is therefore not instantaneous even with an empty queue. Analyze queueing first where the offered load is close to service capacity. Distinguish a mean delay from its tail: packet deadlines call for quantiles or a deterministic bound.

### 3.1.1 Why multiplexed traffic waits

Sharing a link avoids reserving a fixed circuit for every source. Its price is that two packets can arrive together even when the aggregate long-run rate is below capacity. On a 1 Mb/s link, an 8,000-bit packet takes 8 ms to serialize. With three such packets arriving together to an idle FCFS transmitter, their completion times are 8, 16 and 24 ms. Three arrivals spread more than 8 ms apart each finish in 8 ms. Equal volume is not equal burstiness.

## 3.2 Track work with Little’s law

During a measurement interval, integrate occupancy N(t). Each customer contributes its time inside the interval, so the same integral is the sum of clipped visits. If boundary effects vanish under stable operation, average occupancy equals completed throughput times average sojourn: L=λW. Use consistent units and boundaries. If an input offers 500 packets/s, 20% are rejected, and admitted packets average 10 ms in the system, then L=400×0.010=4 packets, not five. For queue-only occupancy use waiting time rather than total residence. No Poisson or exponential assumption is required.

## 3.3 One memoryless server

The M/M/1 idealization has independent Poisson arrivals, independent exponential service, one work-conserving server, and an infinite waiting room. Its occupancy process is a birth–death chain with arrival rate λ and service completion rate μ whenever occupancy is positive. It is useful as a saturation sanity check; it cannot represent long correlated bursts merely by matching their mean rate.

### 3.3.1 Derive the load-to-delay curve

Adjacent stationary fluxes satisfy λπₙ=μπₙ₊₁. Write ρ=λ/μ; normalizing gives πₙ=(1−ρ)ρⁿ only for ρ<1. Then L=ρ/(1−ρ), W=1/(μ−λ), and mean waiting Wq=W−1/μ. If μ=1,000/s and λ=800/s, W=5 ms, four of which are waiting on average. Raising λ to 950/s quadruples W without changing the wire rate. At λ≥μ the stationary formulas do not apply.

### 3.3.2 What arrivals see

Independent Poisson arrivals sample the time-stationary distribution (PASTA). Use the occupancy just before the arrival. This is not true merely because the arrival process has a mean rate. A retry process that sends only when the link looks free deliberately samples an unusually low occupancy. For a stable M/M/1 at ρ=0.8 the chance an exogenous arrival finds a busy transmitter is 0.8.

### 3.3.3 What departures leave behind

In steady state the rate of upcrossings from n to n+1 equals the rate of downcrossings from n+1 to n. Here those rates are λπₙ and μπₙ₊₁. Since throughput equals λ, the post-departure probability of n equals μπₙ₊₁/λ=πₙ. This event-epoch identity does not by itself establish that departure times form a Poisson process; reversibility is the stronger argument.

## 3.4 When there are several servers

Sharing a queue among servers pools unused capacity. Distinguish pooling with waiting, unlimited simultaneous service, and a fixed set of servers where an arrival is rejected when all are busy. These are different admission models even if they have the same parameters.

### 3.4.1 A shared queue feeding m servers

In M/M/m the departure rate from state n is min(n,m)μ. Set a=λ/μ. The unnormalized weights through n=m are aⁿ/n!, followed by a geometric tail ratio a/m; normalize when a<m. Sum the mass at n≥m to get Erlang C, the probability an arrival waits. With λ=μ and m=2 the weights sum to 3, of which 1 belongs to n≥2, so one third wait and Wq=(1/3)/(2μ−λ)=1/(3μ).

### 3.4.2 Infinite parallel service

With no queue and effectively unlimited servers, the population is Poisson with mean a=λ/μ in M/M/∞. This is a useful model of independent in-flight packets outside a contended resource. If arrivals are 200/s and mean flight time is 30 ms, there are six in flight on average. That does not imply any packet waited six service times.

### 3.4.3 No room to wait

M/M/m/m truncates the weights at n=m. Its last-state probability is Erlang B, also the arrival blocking probability by PASTA. With a=1 and m=2, B=(1/2)/(1+1+1/2)=0.2. Occupancy measurements of admitted calls use admitted throughput λ(1−B), not the offered load λ.

## 3.5 One server, variable packet sizes

Under FCFS Poisson input, independent general service time S, and ρ=λE[S]<1, the Pollaczek–Khinchine mean is Wq=λE[S²]/(2(1−ρ)). An arrival can encounter service already in progress; long jobs are seen more often than short ones. Compare deterministic S=1 ms with exponential S of the same mean at λ=800/s. The former gives 2 ms waiting, the latter 4 ms. When service has a heavy tail, finite mean service can coexist with infinite mean waiting.

### 3.5.1 Servers that periodically leave

A vacation is a period when service is unavailable, even if a job arrives. Describe when vacations begin, whether they repeat when idle, and how the server resumes; those choices change the delay. In the standard independent exhaustive repeated-vacation setting, waiting has the ordinary M/G/1 component plus a mean residual vacation component. For a fixed 4 ms interval, a uniformly phased arrival during a vacation sees 2 ms mean residual. Distinguish the residual seen conditional on vacation from the overall average under a model where vacations happen only occasionally.

### 3.5.2 Reservation and polling delays

Reservation allocates future service before data proceeds; polling gives each queue an opportunity in turn. In a single-queue model distinguish delay to the next grant from waiting behind earlier work. With several queues, the interval between visits includes the work and switchovers at other queues. Service can be exhaustive (drain), gated (serve only the set present at arrival), or limited (up to a cap). A cap improves isolation but can render a busy queue unstable if its mean jobs per cycle exceed the cap even while the aggregate idle budget looks adequate.

### 3.5.3 Compare priorities with and without preemption

Nonpreemptive priority lets a packet already on the link finish; it selects the highest-priority class only at the next service decision. Preemptive resume interrupts and later continues lower-priority work. If a long job has 8 ms remaining and a 1 ms urgent job arrives, it can finish after 9 ms without interruption versus 1 ms with ideal preemption. Actual packet links may not be resumable; approximation via smaller fragments introduces framing and scheduling overhead. Lower class delays depend on the high-priority load.

## 3.6 Think in routes, not just one link

At an unloaded route, serialization and propagation already contribute a baseline. For loaded routes write per-link offered flows using the traffic matrix and the routing choices. Sum per-link mean times along a route by linearity of expectation; summing percentiles is not valid in general. Treat independent exponential link models as approximations when a flow's packet size is preserved downstream, or when packets released by one queue arrive in bursts at the next. For two rates λ₁=70/s and λ₂=90/s, both at μ=100/s, the slower-slack queue contributes 100 ms vs 33.3 ms in an M/M/1 approximation.

## 3.7 Reverse a stationary timeline to study output

A stationary chain with detailed balance has the same state-transition law when time is reversed. For M/M/1, forward departures become reversed arrivals; the reversed chain can be driven by a rate-λ Poisson arrival clock, giving Burke’s Poisson output result. A diagnostic counterexample: regular service and a perpetually backlogged queue give regular, not Poisson, departures. An infinite waiting room and stationarity are also part of the M/M/1 claim.

## 3.8 When the queue network decomposes

An open Jackson network with external Poisson traffic, exponential single servers, and Markovian routing has a stationary product form when each traffic intensity is below one. Solve Λⱼ=γⱼ+ΣᵢΛᵢPᵢⱼ for effective arrivals, counting revisits, before applying a single-node model. Example: 30/s enter A, each exit from A proceeds to B, and 25% of B departures return to A. Then both nodes see 40/s. At service rates 60/s and 90/s, network occupancy is 2+0.8=2.8, giving 2.8/30≈93.3 ms per external job. Dividing by 40/s would use the wrong population boundary. Product form is about stationary occupancy; it is not a license to assume every internal event stream with feedback is independent.

## 3.9 What to keep on an equation sheet

First write the offered rate, eventual throughput, service distribution, servers, waiting-room capacity, and discipline. Next check stability and decide between a distribution, a time average, or a conditional event-epoch average. Little’s law is a consistency check across models; 1/(μ−λ) and Erlang formulas are not universal substitutes.

## 3.10 How to read further

Study Little’s law as an accounting identity before memorizing stationary distributions. Then compare an M/M/1 derivation with a discrete-event trace from a bursty arrival process; test whether your performance conclusion survives changing the assumed traffic model. For network decomposition review Burke’s result and Jackson’s assumptions separately.

## Appendix A. Markov-chain toolkit

For a queueing chain the state must summarize everything needed to predict the next transition. A queue length is enough for a memoryless birth–death chain, but adding residual service may be necessary when service is not exponential.

### 3.A.1 A chain at regular steps

A row-stochastic matrix P moves a discrete-time distribution forward; stationarity means πP=π. In a two-state chain with P₀₁=0.2 and P₁₀=0.3 the stationary mass on state 1 is 0.2/(0.2+0.3)=0.4. Finite irreducibility gives a unique stationary distribution; convergence from arbitrary start additionally needs aperiodicity.

### 3.A.2 Balance in each direction

Detailed balance means πᵢPᵢⱼ=πⱼPⱼᵢ for every pair (or πᵢqᵢⱼ=πⱼqⱼᵢ for continuous time). Summing pair relations gives stationarity. Pairwise cancellation is stronger than global balance and is a useful way to prove reversibility, not a required condition for every stationary process.

### 3.A.3 Balance across groups of transitions

Partial balance groups selected incoming and outgoing fluxes for a state rather than matching each pair. This can prove stationarity without requiring reversibility. A uniform distribution on a deterministic three-state directed cycle is stationary but not reversible; one outgoing and one incoming edge per node cancel in the stationarity equation.

### 3.A.4 A chain evolving in continuous time

Off-diagonal generator entries qᵢⱼ are transition rates; qᵢᵢ is minus the total exit rate. Solve πQ=0 plus normalization. Stationary occupancy weights states by time, not by visit count. A chain alternating deterministically between state visits but spending mean times 1 and 3 in the states has time fractions 1/4 and 3/4.

## Appendix B. Delay formula checkpoints

- Little: L=λW for stable flow through matching boundaries.
- M/M/1: W=1/(μ−λ) and Wq=W−1/μ.
- M/G/1 FCFS: Wq grows with the second moment of service.
- M/M/m loss versus waiting: the same offered load does not give the same blocking/waiting answer; write down the state space.
- Jackson: solve the effective traffic equations, then use occupancy and external flow consistently.

## Exam checks

**Occupancy is 12 packets and throughput 400/s. What can you infer without knowing the service discipline?** Mean residence is 30 ms for the corresponding stable boundary. Neither variation nor the fraction exceeding 30 ms follows.

**If a new policy halves the mean packet size but makes packet sizes more variable, does mean waiting halve?** Not necessarily. In M/G/1 it depends on both the new utilization and E[S²]; report both instead of extrapolating the old mean delay.
