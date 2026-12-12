# 2. Turning a noisy channel into a framed link

A link has several independent tasks: recover symbols, identify frame boundaries, notice corrupt frames, and manage loss or duplication. An error detector answers “does this candidate word look valid?”; it cannot by itself find boundaries or arrange retries.

## 2.1 Split physical and link responsibilities

A modem maps data to signals and recovers data from the received signal. Link control deals with sequences of those recovered bits. The same link controller can be paired with different physical media if each provides the agreed bit interface. Diagnose in that order: are sample decisions right, are frames found, and are valid frames delivered exactly once as required?

## 2.2 Channels and modems

Describe the medium with enough detail to predict what the receiver sees. A bits-in/bits-out abstraction is useful only after accounting for bandwidth, noise, the signal’s time structure and receiver design.

### 2.2.1 Filtering mixes neighboring samples

A linear time-invariant channel has impulse response h and produces y[n]=Σ h[k]x[n−k] before noise. For h=[1, 0.5], the isolated input [1,0,0] becomes [1,0.5,0]. That residual can change a later symbol decision. Use impulse responses when a time-domain sketch makes memory, overshoot or ringing visible.

### 2.2.2 Frequency response explains which shapes survive

For an LTI channel a sinusoid stays at its own frequency, with scale and phase set by H. The simple averager h=[0.5,0.5] passes DC with gain 1 but zeros the alternating sequence: half current plus half previous cancels it. Use frequency response when choosing a passband or when a signal component disappears; an ideal inverse cannot restore information in a null.

### 2.2.3 Sampling preserves only distinguishable bands

Uniform samples of a real low-pass signal bandlimited below f_s/2 can in principle determine the signal. If tones are allowed above that limit, different analog inputs may give the same samples. At 8 ksamples/s, cosines at 3 and 5 kHz generate the same real sequence since 5=8−3. Use analog filtering and a transition margin ahead of sampling; more numerical precision cannot separate those aliases.

### 2.2.4 Move information into a usable passband

A bandpass channel accepts a range away from zero frequency. Multiplication by a carrier shifts low-frequency content into corresponding upper and lower sidebands. A 1-kHz baseband cosine times a 20-kHz cosine produces 19- and 21-kHz terms at half amplitude. A passband link can carry slowly varying information even though the medium will not pass its original DC component directly.

### 2.2.5 Map symbols to distinguishable waveforms

Amplitude, phase and frequency are different coordinates in which to label waveform alternatives. The receiver chooses among those alternatives under a noise and timing model. Four equally likely signal points can label two bits each, but if average power stays fixed, packing more points need not preserve the same minimum distance or error rate. Compare rate together with noise tolerance, timing and receiver complexity.

### 2.2.6 Share frequency or share time

Frequency division dedicates different bands to different signals at once; time division dedicates successive intervals on the same shared channel. Four fixed time slices grant a saturated user at most one-quarter of service unless unused slices can be reassigned. Narrow subbands can instead cost guard bandwidth. Pick a scheme based on burstiness, timing availability, filters and idle-capacity cost.

### 2.2.7 Identify the impairment that limits decisions

Additive noise, drift, nonlinear clipping and multipath produce different errors. Averaging independent noise can improve an estimate; it does not undo deterministic clipping. If a toy receiver sees a delay-related echo after a sharp transition, widening the acceptable amplitude range may hide symptoms but will not remove the dependence on previous symbols. Measure or model the impairment before choosing a countermeasure.

### 2.2.8 Decide what a “digital channel” abstraction includes

A digital channel exposes symbol sequences and sometimes an erasure flag, timing constraint, or error model. A binary symmetric channel with flip rate p is useful when independent errors approximate reality. A trace with ten isolated errors and a trace with one ten-bit burst can have the same bit error rate but different frame loss probabilities and coding needs. Pick an abstraction that retains the correlation relevant to the next layer.

### 2.2.9 Media tradeoffs are broader than bit rate

Copper guided lines, optical fiber and radio links differ in attenuation, noise coupling, reach, installation and sharing. For a long link confined to fixed endpoints, compare throughput and reach before paying for mobility; for mobile endpoints, laying cable to each one is not meaningful. A channel estimate needs both equations and the physical constraints of the medium.

## 2.3 Detect damage before accepting the frame

The transmitter adds redundancy that legal words satisfy. The receiver checks that relation and rejects inconsistent observations. Some error patterns transform one legal word into another, so the guarantee is always about a specified error family.

### 2.3.1 What one parity bit guarantees

With even parity, XOR of all transmitted bits is zero. Any odd number of flips is detected; any even number leaves the XOR intact. For payload 1011 the parity bit is 1, making four ones; flipping two bits still yields even parity. Use a single bit for cheap protection against isolated faults, not for a strong burst-error guarantee.

### 2.3.2 Row and column parity locate an isolated flip

Arrange bits as a rectangular grid and add parity to each row and column. A single data-bit error crosses one inconsistent row and one inconsistent column, locating the cell. Four flips at the corners of a rectangle evade both sets of checks. Use two-dimensional parity when the common error pattern is sparse; remember that the syndrome is not a unique explanation when many bits can fail.

### 2.3.3 A parity-check matrix separates structure from decoding policy

For a binary linear code with check matrix H, legal vectors c satisfy Hc=0 over GF(2). The syndrome of c+e is He, which depends on the error rather than the codeword. Two equal columns in H make a flip in either position produce the same syndrome; their joint flip is undetected. Choose H to give different columns if localization of any single-bit error matters, and derive distance guarantees before correcting based on syndrome alone.

### 2.3.4 CRCs test a polynomial remainder

Interpret bits as coefficients over GF(2). For generator g(x) of degree r, append the remainder of xʳm(x) divided by g(x), giving a divisible codeword. Since addition and subtraction are XOR, a received word passes exactly when g divides its error polynomial. For a generator with nonzero constant term, a burst of length at most r has a residue other than zero: remove its leading positional factor xᵏ and the remaining nonzero polynomial has degree <r. CRCs are efficient accidental-error detectors, not cryptographic authenticators.

## 2.4 Recovery by retransmission

Automatic repeat request combines detection, feedback and a retry rule. It trades extra time and possible duplicate traffic for reliability. The key failure to model is often “data arrived but the feedback did not.”

### 2.4.1 Stop and wait with an alternating identifier

[Run the alternating-bit lab](../start.md#stop-and-wait-lab).

The sender keeps one outstanding frame, starts a timer, and advances only after the expected acknowledgment. The receiver delivers each new identifier once and can repeat its acknowledgment for a duplicate. If data serialize in 1 ms and an immediate tiny ACK arrives 9 ms after that, utilization is at most 1/10 in this noiseless stop-and-wait model. Prefer this simplicity for short links or very sparse traffic.

### 2.4.2 ARPANET as an example of local control

An early packet network separates the mechanisms that exchange data and control across a local hop from routing and host delivery. The useful distinction is between observing local progress and knowing an entire path succeeded. If a packet leaves router A and router B acknowledges it, an unrelated outage between B and the destination can still invalidate end-to-end delivery. Use the case study to identify where each copy is buffered and when each copy can be freed, not as a prescription for a present-day protocol.

### 2.4.3 Keep a pipeline with go-back-N

A sender with window W may keep up to W frames outstanding. The receiver accepts the next in-order frame and acknowledges contiguous progress; after a missing frame, subsequent out-of-order frames do not advance the receive point. Upon timeout, the sender retransmits from the oldest unconfirmed frame. In the trace [0 delivered, 1 lost, 2 arrives], 2 is discarded and later sent again after 1.

The sender tracks the oldest outstanding frame and the next available number; the receiver tracks the next expected sequence number. For sequence-number modulus M, W<M prevents the outstanding window from covering the entire sequence space, assuming bounded duplicate lifetime or equivalent reuse protection. Without loss, to keep a link busy the window should cover the round-trip pipeline; at W=4 and round trip ten frame-times, utilization is at most roughly 0.4. This tradeoff matters on long links where loss is uncommon enough to justify discarding out-of-order arrivals.

### 2.4.4 Retain useful arrivals with selective repeat

The receiver can buffer acceptable out-of-order frames and report their receipt individually; the sender retransmits the holes. In the prior trace the receiver retains 2 and can deliver 1 then 2 as soon as the retry for 1 arrives. The cost is extra buffer and receiver bookkeeping. With equal send and receive window sizes, the usual M≥2W keeps adjacent acceptance windows distinguishable, again assuming old frames cannot survive arbitrarily long. Use selective repair when retransmitting long runs would be expensive.

## 2.5 Recover boundaries in a stream

A receiver needs a way to distinguish a frame marker from the same sequence appearing in data. A boundary protocol and its stuffing or escape rules should define how to resynchronize after malformed input, not just how to parse the happy path.

### 2.5.1 Reserve control characters and escape literal copies

If a special byte marks a boundary, quote it inside payload by inserting an escape byte; escape the escape byte itself as well. In a toy encoding with END=0 and ESC=1, the unambiguous encoded payload can be obtained by prefixing either reserved literal with ESC, then using unescaped END as a marker. Use byte framing when symbol boundaries are already available; overhead depends on the payload distribution.

### 2.5.2 Distinguish flag bits from payload bits

A bit-oriented scheme can reserve the flag 01111110 and insert a zero after every five consecutive ones in the frame data. The receiver removes these inserted zeros and uses the reserved unstuffed pattern as a boundary. A run of six data ones therefore cannot masquerade as the flag in a correctly encoded stream. Bit stuffing is practical when only bit alignment is known and arbitrary payload patterns must be transported.

### 2.5.3 A length field needs a trustworthy starting point

A length field can say how many bytes to read after a known start. It avoids stuffing the payload but a corrupted length can make a naive reader consume the next frame. For a fixed maximum of 256 bytes, refuse a length of 4096 immediately rather than treating it as a huge outstanding read. Combine length with synchronization and integrity checks when operating over unreliable streams.

### 2.5.4 Plan for damage to framing metadata

Corruption can create a false flag, destroy a real delimiter or upset a length. A receiver should bound how much it reads before discarding an implausible candidate, validate the frame after parsing, and resume looking for a trustworthy boundary. Distinguish loss of one frame from loss of synchronization across several; metrics that count only corrupted payload bits hide the second failure.

### 2.5.5 Limit frame size using loss, latency, and memory

Larger frames make headers cheaper per payload bit but occupy the link longer, require more buffering and expose more bits to corruption. Under iid bit errors at p, an L-bit frame has probability 1−(1−p)ᴸ of at least one damaged bit, regardless of whether its detector would catch every error. With p=10⁻⁵, that probability is about 1.0% at 1,000 bits and 9.5% at 10,000. Choose sizes using total goodput and delay, not only header percentage.

## 2.6 Compare standardized link-control families

Standard DLC families such as HDLC define frame classes and control exchanges so independently built peers can interoperate. Information frames carry data; supervisory functions report receipt/readiness; other control exchanges manage the link. Related protocols need not support every mode, timer or optional feature. Read the implemented profile and capture the state transitions in a toy trace before concluding that two implementations agree.

## 2.7 Route by identifiers that match their scope

A globally meaningful destination may appear in a connection request; later packets can use a small label meaningful only on one specific link. Switching can map an ingress port and local label to an egress port and local label. That makes forwarding state compact, but setup, teardown and recovery become important.

### 2.7.1 TYMNET illustrates identifiers tied to an established path

The historical TYMNET case separates the endpoint that a session wants from the state switches keep while carrying that session. A forwarding label should be interpreted with its incoming context rather than as a globally unique host address. In a toy switch, (port A, label 4) and (port B, label 4) can intentionally point to different sessions. Check the scope before treating a repeated label as a collision.

### 2.7.2 The Codex examples make indirection explicit

In virtual-circuit switching, negotiated identifiers let intermediate nodes translate one local name into the name expected at the next hop. For example, label 7 entering port A might leave port B as label 12; the endpoint names need not be present in each data unit. Use this indirection to keep the forwarding representation small, but reclaim mappings only when stale data cannot reuse a new session incorrectly.

## 2.8 End-to-end repair survives failures beyond a hop

Reliability declarations need scope. A hop can acknowledge that it accepted a frame; the final endpoint can confirm reassembly or delivery. Neither proves the semantics of an application operation unless its protocol makes that promise.

### 2.8.1 Acknowledgments, capacity credits, and send permits

A delivery ACK reports past progress; a credit or permit authorizes future work within a limited receiving capacity. They may share one message yet mean different things. If a receiver acknowledges three frames but has room for just one more, treating all three ACKs as three available slots can overflow it. Specify how credits are created, spent and renewed.

### 2.8.2 Keep enough state to recover at the endpoints

Endpoint sequence state and timers reveal gaps that a local retransmission loop cannot see. If a destination ACK is lost, retransmission may arrive after the destination committed delivery; the destination must recognize the duplicate and repeat the appropriate acknowledgment. Use end-to-end mechanisms even when each hop tries to be reliable if the application requires protection against loss between hops or resets.

### 2.8.3 X.25 distinguishes local interface obligations from final delivery

X.25 provides virtual-circuit packet service at a terminal-to-network interface, with flow control and logical channel identifiers. Its interface behavior, including confirmations, should not be interpreted as proof of a completed remote application operation. In a toy service an access switch can accept one packet while a far endpoint is offline; any stronger commitment depends on signaled options and end-to-end state. When reading a historical standard, ask precisely which peers each control field names.

## 2.9 Trace the whole lifecycle

A robust link manages, in order, signal recovery, framing and validation, sequence and retransmission state, and delivery to the right upper-layer context. Walk through both a valid frame and a lost final ACK. Mark which copies are discarded, which IDs advance, and what stronger delivery claims remain unproved.

## 2.10 Sources and historical reading

Use the textbook’s references to compare historical and modern designs at the level of assumptions: whether bit errors cluster, how round-trip time compares with serialization, which windows bound sender state, and which peers are covered by each acknowledgment. A successor often changes those assumptions while retaining the same mechanism.

## Review questions

- **On a lossless toy link, one frame takes 2 ms to serialize and the ACK comes back 10 ms after starting that frame. What window is enough to avoid idle time?** Five frames span the 10-ms feedback interval under the given timing.
- **Why do valid polynomial check bits not guarantee delivery?** Rejected or absent frames need recovery, and a frame may be correctly received on one hop without reaching its endpoint.
- **Why add framing checks to a length-prefixed stream?** A length says where to stop only when the start and length are trustworthy, and a damaged length can desynchronize later frames.
