# DNS Server in Rust

A DNS server implementation written in Rust from scratch, built as part of the [CodeCrafters "Build Your Own DNS Server"](https://app.codecrafters.io/courses/dns-server/overview) challenge.

## What it does

This server listens for DNS queries over UDP and responds with DNS answers. It supports:

- Parsing and serializing DNS packets (header, question, answer sections)
- Handling multiple questions in a single DNS message
- Label compression in DNS names (pointer-based decompression)
- **Forwarding mode** — proxies queries to an upstream resolver when launched with `--resolver`
- Responding with `RCODE 4` (Not Implemented) for non-standard opcodes

## Project structure

```
src/
├── main.rs       # UDP server loop, request dispatch, forwarding logic
├── header.rs     # DNS message header and flags (QR, opcode, AA, TC, RD, RA, RCODE, etc.)
├── question.rs   # DNS question section — parsing, encoding, label compression
└── answer.rs     # DNS answer section (A records) — parsing and serialization
```

## Running

**Standalone mode** (listens on `127.0.0.1:2053`):

```sh
cargo run
```

**Forwarding mode** (proxies to an upstream resolver):

```sh
cargo run -- --resolver 8.8.8.8:53
```

Or use the provided script:

```sh
./your_program.sh
./your_program.sh --resolver 8.8.8.8:53
```

## Testing

You can send a DNS query with `dig`:

```sh
dig @127.0.0.1 -p 2053 example.com
```

## DNS packet format

Each DNS message is structured as:

```
+------------------+
|     Header       |  12 bytes — ID, flags, counts
+------------------+
|   Question(s)    |  variable — QNAME, QTYPE, QCLASS
+------------------+
|    Answer(s)     |  variable — NAME, TYPE, CLASS, TTL, RDLENGTH, RDATA
+------------------+
```

The header flags field encodes: QR, Opcode, AA, TC, RD, RA, Z (reserved), and RCODE.

## Dependencies

| Crate       | Purpose                 |
| ----------- | ----------------------- |
| `anyhow`    | Flexible error handling |
| `thiserror` | Typed error definitions |
| `bytes`     | Buffer management       |
