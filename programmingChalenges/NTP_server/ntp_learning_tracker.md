# NTP Client - Learning Tracker

## Concepts Covered

### Networking Basics
- **Q: How do two machines talk over a network?**
  - Transport layer protocols: TCP and UDP
- **Q: Why does NTP use UDP over TCP?**
  - UDP has no handshake, no ACK — faster, lower overhead
  - ✅ *Your answer:* No handshake = faster but less reliable

---

## Concepts Covered (continued)

### NTP Packet Structure
- **Q: What does TCP's handshake overhead do to timestamp accuracy?**
  - ✅ Verification creates offset — unacceptable for time-critical protocol
- **Q: What is a packet structure at the byte level?**
  - ✅ Fixed position, fixed size fields — both sides agree via RFC upfront
- **Q: What is network byte order?**
  - ✅ Big-endian — most systems are little-endian, must convert
  - ✅ In Rust: `u32.to_be_bytes()` built-in, no crate needed
- **Q: What is bit packing?**
  - ✅ Storing multiple small values inside one byte using bitwise ops
  - NTP first byte = LI (2 bits) + VN (3 bits) + Mode (3 bits) = 8 bits total
- **Q: What bitwise operation extracts the Mode field (last 3 bits) from a byte?**
  - ✅ Bitwise AND with mask `0b00000111` (or `0x07` or `7`)
  - ✅ `packet & 0b00000111` keeps bits at positions 2, 1, 0; zeros out the rest
  - ✅ *Your answer:* Initially tried `0b11111000` (wrong - extracts first 5 bits), corrected to `0b00000111`
- **Q: How do you extract bit fields that aren't at the lowest positions?**
  - ✅ Two-step process: **Mask with AND**, then **shift right**
  - ✅ Leap Indicator (bits 6-7): `(packet & 0b11000000) >> 6`
  - ✅ Version (bits 3-5): `(packet & 0b00111000) >> 3`
  - ✅ Mode (bits 0-2): `packet & 0b00000111` (no shift - already at bottom)
  - ✅ *Your answer:* Initially tried shifting the mask instead of the result, corrected to mask-then-shift pattern

---

## Potential Interview Questions

### Networking
- What is the difference between TCP and UDP?
- Why does NTP use UDP instead of TCP?
- What is the OSI model? Where do TCP/UDP sit?
- What is a socket? What is a UDP socket?
- What is port 123 and why is it significant for NTP?

### NTP Protocol
- What is NTP and what problem does it solve?
- What is a stratum in NTP? What is stratum 0?
- What are the four timestamps in an NTP packet (t0, t1, t2, t3)?
- How is clock offset (θ) calculated?
- How is round-trip delay (delta) calculated?
- What is the NTP epoch and how does it differ from Unix epoch?
- Why is time synchronization critical in distributed systems?

### Rust / Systems
- How do you send a UDP packet in Rust?
- How do you serialize a struct into raw bytes in Rust?
- How do you handle big-endian vs little-endian when parsing network packets?
- What is `std::net::UdpSocket` in Rust?

---

## Key Milestones (from challenge)
- [ ] Step 1 — Send UDP request to NTP server, receive response
- [ ] Step 2 — Decode response, print 4 timestamps
- [ ] Step 3 — Calculate offset (θ) and round-trip delay (delta)
- [ ] Step 4 — Adjust system clock based on NTP time
