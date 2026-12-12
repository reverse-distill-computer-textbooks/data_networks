# 1. Building a network from services

The endpoint wants an operation to happen, while the wire only transports signals. The architectural problem is deciding what each component can promise, and at which boundary the promise is tested.

## 1.1 From individual links to networks

Early communication systems show an enduring distinction: encoding a message on a link is not the same as choosing a route through a network. Once many endpoints share facilities, the design must also account for switching, queues, accounting, and failure recovery. Technology changes the costs, not the questions.

### 1.1.1 Technology and economics change the preferred design

A fully connected undirected network of N sites needs N(N−1)/2 links; a star needs N−1 but concentrates switching work and failure risk. For eight sites, that is 28 links versus seven. Use this counting argument to separate the economics of access connections from the capacity and redundancy of the switching core. Savings in cable do not measure total cost if you must provision bigger switches or spare paths.

### 1.1.2 Transmission and switching are separate capabilities

Transmission carries symbols along a particular medium; switching decides where information goes next. Adding transmission capacity reduces serialization time for frames, but does not reduce propagation time or fix misrouted frames. A 12,000-bit frame takes 12 ms on a 1 Mb/s link or 1.2 ms on 10 Mb/s; if propagation is 5 ms, the earliest complete arrivals are 17 ms and 6.2 ms, respectively. This comparison is useful when deciding whether a link upgrade addresses the observed delay.

### 1.1.3 Let workload determine the service

Remote terminals send small bursts whose delay matters more than peak throughput; bulk copying values sustained goodput; continuous streams need timeliness even if an old sample is no longer useful. A 1 MiB transfer can tolerate one 100-ms pause more easily than a 20-ms control loop, even when both average the same offered rate. Specify latency, jitter, loss and burst size before choosing a service.

## 1.2 Messages, conversations, and switching

Distinguish three units: the application’s semantic object, the network’s forwarded unit, and the communication relationship that may persist across objects. They need not have the same lifetime.

### 1.2.1 Why divide a message into packets?

A packet is an independently forwarded chunk with control information. Splitting allows pipelining and bounds how long a packet occupies a link, but creates per-packet overhead and a reassembly job. On three equal 1 Mb/s links, ignoring headers and propagation, forwarding one 12,000-bit message only after receiving it takes 36 ms. Sending three 4,000-bit pieces lets the links work in parallel after the pipeline fills; completion takes (3+3−1)×4 ms = 20 ms.

### 1.2.2 What persists across messages?

A session is a logical relationship, such as an interaction between a terminal and a remote program. It can survive idle periods and carry application state even when no link bandwidth is reserved. Conversely, a single packet may be sent without any previously established network-layer session. Ask whether the receiver must retain state across messages; if so, decide how to identify, resume, or expire it independently of forwarding.

### 1.2.3 Compare reserved circuits with store-and-forward service

A circuit reserves resources along a path before transmission. This can make the service predictable but leaves unused reserved capacity idle. Store-and-forward switches receive units and forward them when the next link is available; statistical multiplexing saves idle capacity, at the price of queues and variability. A 1 Mb/s link can reserve two 500 kb/s circuits; if one is silent, a packet service may let the other use the full 1 Mb/s, but cannot promise both users that rate simultaneously. Use circuit-like reservations when guarantees justify their cost, packet service when bursts can share capacity.

## 1.3 Where the interfaces belong

A layer is best understood by the service it presents upwards, not by the header it happens to add. Peer mechanisms agree on protocol; neighboring layers on one machine exchange service requests. Layering is a design tool, not a requirement that every deployed stack have seven separately visible components.

### 1.3.1 Physical layer: signals into observable symbols

The physical boundary abstracts voltage, light or another waveform into symbols or bits. Sampling, timing recovery and signal coding sit here. When a receiver cannot distinguish two transmitted waveforms reliably, use a channel model and measurement before adjusting higher-level policy. Faster sampling alone does not undo a deep frequency null.

### 1.3.2 Link control: meaning between neighbors

Over one directly connected hop, link control packages bits into frames and can detect damage, order deliveries and retry, depending on its service. Local repair is useful when a single hop is noisy and its round trip is much shorter than the end-to-end one. A valid frame at the first router is not proof of destination delivery; later hops can still fail.

### 1.3.3 Network layer: forwarding beyond the local hop

Forwarding applies the current rule to a packet; routing supplies the rules. The network layer hides the mechanics of individual links and decides how to reach another network endpoint. If two destinations both use the same first outgoing link, their routes still differ after that link. Look at routing when reachability breaks across hops, rather than blaming the encoding on one intact hop.

### 1.3.4 Transport layer: transfer between endpoints

Transport makes end-to-end promises such as delivery, ordering, demultiplexing and flow control, as selected by the service. It can detect that a destination never received a unit even when every preceding local acknowledgment was valid. Choose reliability when missing or reordered units change the result; an application that values deadlines may discard late units instead.

### 1.3.5 Session layer: managing a dialogue

A session role includes establishing, tracking and resynchronizing a conversation. A checkpoint at record 25 lets a transfer restart at record 26 after reconnecting, provided both endpoints persist the same checkpoint. A modern service may implement this in the application rather than as a named layer; place state where both parties can agree on its scope and longevity.

### 1.3.6 Presentation layer: agree on representation

The presentation role makes data interpretation agree across systems: byte order, character encoding, schema and representation conversions. If one host reads two octets 01 02 as decimal 258 and another reads them as 513, perfect delivery does not cure the mismatch. Define a canonical encoding and reject ambiguous input at the representation boundary.

### 1.3.7 Application layer: what an operation means

The application specifies the service users want and what counts as success. Receiving a request byte-for-byte is not necessarily completing it. For example, retrying an operation that increments a counter could increment it twice if the first result was lost; a request identifier and stored result can make repeat attempts return the earlier answer. Use an application-level acknowledgment when a semantic side effect, not just some delivered bytes, is the outcome.

## 1.4 What two nodes can know after exchanging messages

Distributed algorithms must state which messages may be late or lost and which nodes can fail. Suppose two endpoints must coordinate a simultaneous action, but the final confirmation can always be lost. The sender of that confirmation cannot know that its peer received it; an acknowledgment of the acknowledgment only moves the uncertainty to the next message. In that model, a protocol promising a finite, perfectly coordinated decision whenever both want to act cannot achieve that guarantee. Specify weaker outcomes, a reliable coordination mechanism, or additional timing/failure assumptions. Do not infer peer state from elapsed time unless the model supports that inference.

## 1.5 Reading the historical examples

Treat the book’s historical case studies as experiments in where to keep state. For each case, write down where forwarding decisions are kept, whether loss is repaired locally or at the endpoints, and which component owns application success. Then compare a newer system with the same checklist rather than simply matching technology names.

## Review questions

- **Why can a 10× faster link disappoint?** It reduces serialization delay, not propagation, queueing elsewhere, control round trips, or application work.
- **Why is a hop acknowledgment insufficient for an operation that writes a file?** The acknowledgement refers to local delivery. The final host may not yet have received the request or committed the write.
- **Why is “packet” not synonymous with “request”?** A request can span several packets, and a packet can carry a fragment that has no stand-alone application meaning.
