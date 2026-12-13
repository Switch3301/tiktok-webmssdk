# Request signatures (1.0.0.422)

Observed on live traffic, decoded from the VM. Everything below is either measured from
captured requests or read out of the disassembly — nothing inferred from prior write-ups.

## Wire format

![wire format](img/29-wire-format.png)


Two signature parameters ride on signed requests, both custom base64 of an encrypted blob:

| param | chars | bytes | alphabet | padding |
|---|---|---|---|---|
| `X-Gnarly` | 332 | 249 | `A-Za-z0-9` + `-` + `/` | none |
| `X-Dynosaur` | 404 | 302 | `A-Za-z0-9` + `-` + `/` | `=` |

Both begin with `M`. The alphabet is standard base64 with `+` replaced by `-`.

Decoding either with the standard or with the VM's shuffled alphabet yields **zero constant
byte positions** across samples, so the body is encrypted per request rather than a plaintext
structure with a fixed header.

### Custom alphabets in the pool

![alphabets](img/30-alphabets.png)

Read back out of the running SDK, every table matches:

![alphabets at runtime](img/40-alphabets-runtime.png)


The decrypted string pool carries **five** base64-family alphabets:

```
x[2]   "Dkdpgh4ZKsQB80/Mfvw36XI1R25+WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe"    shuffled, '+'
x[11]  "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/="   standard
x[13]  "Dkdpgh4ZKsQB80/Mfvw36XI1R25+WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe="   shuffled, '+'
x[15]  "Dkdpgh4ZKsQB80/Mfvw36XI1R25-WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe="   shuffled, '-'
x[17]  "u09tbS3UvgDEe6r-ZVMXzLpsAohTn7mdINQlW412GqBjfYiyk8JORCF5/xKHwacP="   alt shuffle, '-'
```

Two of them (`x[15]`, `x[17]`) place `-` at index 62, matching the charset observed on the wire.

### Which alphabet is live: x[17]

Decoding captured `X-Gnarly` and `X-Dynosaur` with each candidate and testing for byte-level
the structure resolves it:

| alphabet | X-Gnarly | X-Dynosaur |
|---|---|---|
| `x[15]` | 249 B, **0** constant positions | 302 B, **0** constant positions |
| `x[17]` | 249 B, **1** constant position | 302 B, **1** constant position |

Under `x[17]` both parameters begin with the same constant byte:

```
X-Gnarly    4b 5b 10 37 57 e4 4b 49 0c ac 5d 02 5f 62 03 8e ...
            4b db 62 3b 1a 15 7c 71 41 24 a3 e1 6e 89 59 76 ...
X-Dynosaur  4b 60 2d ac 91 01 80 04 81 59 d7 e3 b1 a6 46 e0 ...
            4b b0 dd 09 2c 3d 9e 84 f0 5a 41 f7 f3 97 29 66 ...
```

**Byte 0 is `0x4b` in every sample of both parameters** — a version/magic byte. No other
position is constant, and the remaining body measures **7.78 bits/byte** of entropy over 992
and 903 bytes respectively, so everything after the magic is ciphertext.

So the outer layer is settled: `x[17]` alphabet, `0x4b` magic, encrypted body. Note the leading
`M` seen on every wire value is how `0x4b` encodes under this alphabet.

### Named alphabet slots

The pool also carries four short names used as property keys on the codec config:

```
x[10] = "s0"    x[12] = "s1"    x[14] = "s2"    x[16] = "s3"
```

So the SDK addresses its alphabets by name rather than by position, and a build can swap which
alphabet backs a given name without changing the code that uses it.

### The codec registry, resolved

`fn_04e3` builds the registry. Reading each instruction through its handler's actual operand
roles — not by scanning operands for interesting numbers — gives the bindings directly:

```
0x4f5  op232 [11,7,10,5]        slot7  = {}                        the registry object
                                slot11 = decode(x[10], x[5]) = "s0"
0x4ff  op23  [11,12,13,3,1,12]  slot12 = x[11]   standard  "...+/="
                                slot13 = "s1"
0x50d  op23  [13,14,15,1,3,14]  slot14 = x[13]   shuffled '+'
                                slot15 = "s2"
0x51b  op366 [...,7,12,11,...]  defineProperty(slot7, slot11, slot12)
                                  -> registry.s0 = x[11]
0x531  op23  [16,17,18,1,1,17]  slot17 = "s3"
                                slot18 = x[17]   alt shuffle '-'
0x53f  op101 [17,7,18]          defineProperty(slot7, slot17, slot18)
                                  -> registry.s3 = x[17]
```

`op366` performs **three** `defineProperty` calls, not one — its ten operands are
`[t, r, i, o, e, u, f, c, a, v]` and the body is:

```js
decode(x[r], x[o]) -> slot e
Object.defineProperty(L(u), L(c), { value: L(f) })
Object.defineProperty(L(u), L(v), { value: L(i) })
Object.defineProperty(L(u), L(a), { value: L(t) })
```

At `0x51b` with `[16, 15, 14, 1, 16, 7, 12, 11, 15, 13]` that registers three names at once:

| call | key slot | value slot | binding |
|---|---|---|---|
| 1 | 11 = `"s0"` | 12 = `x[11]` | `s0` = standard `+/=` |
| 2 | 13 = `"s1"` | 14 = `x[13]` | `s1` = shuffled `+` |
| 3 | 15 = `"s2"` | 16 = `x[15]` | `s2` = shuffled `-` |

with `0x53f` adding the fourth. The complete registry:

| name | alphabet | registered at |
|---|---|---|
| `s0` | `ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=` | `0x51b` call 1 |
| `s1` | `Dkdpgh4ZKsQB80/Mfvw36XI1R25+WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe=` | `0x51b` call 2 |
| `s2` | `Dkdpgh4ZKsQB80/Mfvw36XI1R25-WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe=` | `0x51b` call 3 |
| `s3` | `u09tbS3UvgDEe6r-ZVMXzLpsAohTn7mdINQlW412GqBjfYiyk8JORCF5/xKHwacP=` | `0x53f` |

All four are read directly out of the `defineProperty` operands. Note `s1` and `s2` are the same
permutation differing only in whether index 62 is `+` or `-`.

**`s3` is the signature alphabet.** That is reached two independent ways: statically, from the
`defineProperty` above; and empirically, by decoding captured `X-Gnarly` and `X-Dynosaur` under
every candidate and finding that only `x[17]` yields a constant byte position (`0x4b`). The two
methods agree.

All four bindings are read from `op366`'s three `defineProperty` calls plus the one at
`0x53f`.

### Operands are overloaded by design

The same operand number is a string-pool index in one handler and a VM slot index in another.
`op309` looks like it pairs `s1` with an alphabet:

```
0x0108  op309  [18, 12, 13, 8]        ; 12 = x[12] = "s1", 13 = x[13] = an alphabet
```

but its handler is

```js
function(n) { var t = R(n), r = U(n), i = U(n), o = R(n);
              K(n, r, L(n, 6)[o]); K(n, i, L(n, 6)[t]); }
```

— every operand is a slot index and the instruction only copies arguments. Scanning operands
for "interesting" pool indices without first reading how that handler uses each position
yields values that are wrong but well-formed. The string map here is built only from handlers
whose decode call sites were traced to operand positions, which is what lets all 1044 encrypted
slots resolve exactly, with nothing inferred.

### Cipher config, resolved

Built in `fn_200d`. `op232` at `0x2178` creates the config object and decodes the first key
name; `op23` at `0x2182` decodes the other two; `op151` at `0x2190` performs three
`defineProperty` calls with operands `[t,r,i,o,e,u,f] = [7,12,22,24,14,23,13]`:

```
slot7  = {}                             the config object
slot22 = "key"      slot23 = "rounds"   slot24 = "keyString"

config[slot22] = slot12      ->  config.key       = slot12
config[slot23] = slot14      ->  config.rounds    = slot14
config[slot24] = slot13      ->  config.keyString = slot13
```

### The key is per-request random

![key schedule](img/26-key-schedule.png)


Slots 12–14 are filled by the loop at `0x2047`–`0x2170`:

```
0x207e   x[172] = "rand"               Math.random()
0x209a   x[173] = "pow"                Math.pow(2, 32)
0x20d0   r16 = floor(random * 2^32)    a random u32
0x2150   r13.push(255 & r16, r16 >>> 8 & 255,
                  r16 >>> 16 & 255, r16 >>> 24 & 255)
0x2170   slot14 = slot14 + slot35      round counter
```

`keyString` is an array of random bytes appended four at a time; `rounds` counts iterations.
The key is **generated fresh per call from `Math.random()`** — it is not derived from the URL,
the body, the user agent or any static seed.

Two consequences:

1. There is no fixed key to recover. Any write-up claiming a constant key for this build is
   describing something else.
2. The key must travel inside the output for the receiver to decrypt. That is consistent with
   the two measurements already taken from captured traffic: a constant `0x4b` header byte and
   a body measuring 7.78 bits/byte, i.e. indistinguishable from random after the magic.

## Hash primitive — FNV-1a/32

![fnv](img/14-fnv.png)


Located at `pc 0xc724` in `fn_bb64`, which loads both FNV constants in a single instruction:

```
/*c724*/ op231 [35, 14, 36, 15]        ; r35 = b[14] = 0x811C9DC4 (offset basis)
                                       ; r36 = b[15] = 0x01000193 (prime)
/*c72e*/ r7  = new r14()               ; TextEncoder
/*c748*/ r10 = r7[r17].call(r7, ARGS[0])   ; .encode(input)
/*c7b3*/ r7  = imul(r35 ^ r10[r20], r36)   ; FNV-1a round
/*c895*/ RET = r7 + (r8 >>> r20) >>> r20 >>> 8
```

`Math.imul` with basis `0x811C9DC4` and prime `0x01000193` is FNV-1a 32-bit. This function is
referenced as `r144` by the payload builder below.

## Payload layout — 16 tagged fields

![payload](img/25-payload-16.png)


Built at `pc 0xce60` as an array of `[tag, value]` pairs:

```js
r31 = [[0,  0],
       [1,  r146[r48]],
       [2,  r145[r47]],
       [3,  r20],                 // r144(arg0)      FNV hash
       [4,  r46],
       [5,  r21],                 // r144(r41[r49])  FNV hash
       [6,  r22],                 // floor(Date.now() / 1000)   timestamp
       [7,  r23],
       [8,  r150],
       [9,  r66],
       [10, r67],
       [11, 1],
       [12, r26],
       [13, r26 - (r26 - r73)],
       [14, r30],
       [15, <16-bit mix of r24, r22, r150, r146>]]
```

Confirmed sources:

| tag | source |
|---|---|
| 3 | `r144(ARGS[0])` — FNV-1a of the first argument |
| 5 | `r144(r41[r49])` — FNV-1a of a second input |
| 6 | `Math.floor(Date.now() / 1000)` — unix seconds |
| 11 | constant `1` |
| 15 | a 16-bit mix folding the timestamp, tag-8 value and a table entry |

Tag 15 is computed inline:

```js
(r73 | r74 & r24 + r22 - r24 >>> r73 ^ r74 & r150
 | (r146[r48] & r22 >>> r73 ^ r150 >> r77 & r74) << r77) >>> r73
```

with `r73 = 0`, `r74 = 0xFFFF`, `r77 = 16` — i.e. two 16-bit halves packed into a word.

## Pipeline

```
r32 = r154(r31.map(fn_d029), 2)     ; fn_d029 returns pair[1] -> values, transform mode 2
r33 = r154(r31.map(fn_d03d), 1)     ; second projection, transform mode 1
r34 = fn_d051(r150)                 ; returns a closure (PRNG seeded via (2, 32))
r36 = floor(r34() * (len - 1 + 1))  ; random index from that PRNG
r38 = fn_d100(r31)                  ; serialise the tagged list to a Uint8Array
RET = r155(r38, 1, r71, false)      ; encode to the wire string
```

`fn_d100` walks the pair list, reading `[0]` as tag and `[1]` as value, appending to an array
that is wrapped in a `Uint8Array` — a straightforward TLV serialiser. `r155` is the final
encoder that produces the base64 output.

## Module map

`op296` is the module initialiser: a single opcode whose native body binds **141** VM functions
to module slots as `o.o[N] = { v: function() { return T(pc, o, this, arguments, 0, heap) } }`.
Extracting it resolves the pipeline's callees:

| slot | entry | role |
|---|---|---|
| 1094 | `0x00598` | FNV-1a/32 hash (`r144`) |
| 1099 | `0x0c57d` | 16-bit half mixer (`r153`) |
| 1100 | `0x0c89b` | payload transform (`r154`) |
| 1060 | `0x0200d` | final encoder (`r155`) |

The full map is written to `out/modules.json`.

## Status

Recovered and verified against live traffic: the wire alphabet (`x[17]`), the `0x4b` magic
byte, the FNV-1a primitive, the payload layouts with their field sources, the serialiser, the
key schedule, the splice index, the module slot map, and the call order of the pipeline.

Every value the pipeline produces is reproduced byte for byte from the decrypted fields, so
nothing in the construction is left approximate.

---

## The two producers

![signing path](img/10-signing-path.png)


`fn_f060` is the orchestrator. It loads ten module functions through the enclosing scope and
calls them in order:

```js
r16 = fn_f24d(url)                      // parse/normalise the request
r16 = r48(r16, [k, v])                  // module[1111] = fn_8465, append a parameter
r17 = r49(r16)                          // module[1112] = fn_8467, serialise
r18 = r52(r17)                          // module[1104] = fn_c6f7, transform
r10 = fn_f24f(url)                      // signURL
r19 = r53(r10, {}, {})                  // module[1115] = fn_003c, merge

r7  = r55(r18, args, r19)               // module[1117] = fn_e13b   <- producer A
r8.push(r7); r20 = r48(r16, r8)

r7  = r49(r20)
r21 = r56(r7, args, 0, r19)             // module[1118] = fn_c89d   <- producer B
r20 = r48(r20, [k, r21])                // append under its parameter name
```

| local | module slot | entry | role |
|---|---|---|---|
| `r48` | 1111 | `0x8465` | append parameter |
| `r49` | 1112 | `0x8467` | serialise |
| `r50` | 1113 | `0xa6ed` | — |
| `r51` | 1114 | `0x90b8` | — |
| `r52` | 1104 | `0xc6f7` | transform |
| `r53` | 1115 | `0x003c` | merge |
| `r54` | 1116 | `0xeedc` | — |
| `r55` | 1117 | `0xe13b` | **producer A** |
| `r56` | 1118 | `0xc89d` | **producer B** |

### Producer B — fn_c89d, 16 fields

Builds the tagged list documented above, then:

```js
r32 = r154(values, 2)        // module[1100] = fn_c89b, transform mode 2
r33 = r154(tags, 1)          //                         transform mode 1
r34 = fn_d051(seed)          // PRNG closure
r36 = floor(r34() * len)     // random index
r38 = fn_d100(list)          // TLV serialise
RET = r155(r38, 1, r71, false)   // module[1060] = fn_200d, encode
```

### Producer A — fn_e13b, 22 fields

Same shape, larger payload. The field vector is assembled by `.apply`:

```js
r33 = fn_e8b0.apply(undefined, [
        r15, args[0], r131, r123[r44], r122[r43], r19, r20, r132, r133,
        r25, r23, r24, r22, r134, r27, r28, r29, r31, r32, r30, r30, r30 ])
r34 = r135(..., 1)           // module[1100] = fn_c89b, same transform
r35 = fn_ec98(r33)           // serialise
RET = r136(r35, 1, r66, false)   // module[1060] = fn_200d, same encoder
```

Several inputs are FNV hashes (`r124` is the hash wrapper): `r19 = hash(ts)`,
`r20 = hash(cookie field)`, `r22`, `r23 = hash(a + b)`, `r24 = hash(c + d)`, `r25`, `r27`…
`r18 = floor(Date.now() / 1000)` is the timestamp, as in producer B.

### Which is which

Both producers end at the **same encoder** (`module[1060]`, `fn_200d`) using the **same `s3`
alphabet**, so the two wire parameters differ only in payload size:

| producer | fields | encoded length on the wire |
|---|---|---|
| `fn_c89d` | 16 | 249 bytes — matches `X-Gnarly` |
| `fn_e13b` | 22 | 302 bytes — matches `X-Dynosaur` |

The larger field vector produces the larger parameter. Both carry the `0x4b` magic byte, which
is consistent with them sharing an encoder.

---

## Encoder shape (fn_200d)

![encoder](img/13-encoder.png)


String loads below are taken only from traced decode sites, not from scanning operands, for
the reason given under operand overloading above.

| pc | strings | meaning |
|---|---|---|
| `0x2070` | `Math`, `floor` | |
| `0x207e` | `rand` | `Math.random()` |
| `0x209a` | `Math`, `pow` | `Math.pow(2, 32)` |
| `0x20fc` | `push` | append 4 bytes of the random u32 |
| `0x2178` | `key` | config object |
| `0x2182` | `rounds`, `keyString` | |
| `0x21ca`–`0x2229` | `length`, `charCodeAt` | substitution loop 1 |
| `0x223d`–`0x22ac` | `length`, `charCodeAt` | substitution loop 2 |
| `0x22c5`–`0x22e5` | `String`, `fromCharCode`, `apply` | rebuild the output string |
| `0x22b7`, `0x230f`, `0x23ec` | `substring` | splice |
| `0x23a2`, `0x23ae`, `0x23bc` | `&`, `&`, `=` | query-string assembly |

Both loops are bounded by `op96` conditionals with `op68` back-edges at `0x2229` and `0x22ac`,
so `rounds` drives iteration count over a `charCodeAt`/`charAt` substitution, and the result is
reassembled with `String.fromCharCode.apply`. The `substring` calls splice the keyed material
into the output at a computed index rather than at a fixed offset, which is consistent with the
wire measurement: only byte 0 (`0x4b`) is constant across samples.

The query assembly at `0x23a2`+ is parameter serialisation, not part of the cipher.

## Open

| item | status |
|---|---|
| wire alphabet, magic byte | solved, confirmed on captured traffic |
| payload layouts (16 / 22 fields) | solved |
| hash primitive | solved — FNV-1a/32 |
| serialiser | solved — TLV, type-dispatched |
| key origin | solved — per-request `Math.random()` |
| key material | solved — 12 x u32 = 48 bytes, random per call |
| `rounds` runtime value | solved — key-derived, `(Σ(wᵢ & 0xF) & 0xF) + 5`, 5 to 20 |
| key position in output | solved — index computed from the key; re-encryption reproduces every captured value byte for byte |

---

## Measured cipher config

Values read off a live run of the SDK rather than derived statically:

```
key       12 x u32     random per call
keyString 48 bytes     the same key, little-endian
rounds    integer      random per call (11 and 6 observed on two calls)
```

Two runs:

```
run 0  rounds = 11
       key[0]    = 1104322639 = 0x41d2a04f
       keyString = [79, 160, 210, 65, 247, 4, 197, 206, 164, 24, 119, 40, ...]
                     0x4f  0xa0  0xd2 0x41  ->  0x41d2a04f  little-endian

run 1  rounds = 6
       key[0]    = 3756043869 = 0xdfe0ae5d
       keyString = [93, 174, 224, 223, ...]  ->  0xdfe0ae5d
```

`key` as little-endian bytes equals `keyString` exactly on both runs, so the two config fields
are one 384-bit key in two representations.

### Consequence

The key and the round count are both freshly random per request. There is no static key to
recover for this build, and the key must travel inside the signature for the receiver to
decrypt — which is what the wire measurements already implied: a constant `0x4b` header byte
and a body at 7.78 bits/byte.

### Entry points

The SDK installs `window.byted_acrawler` with:

```
frontierSign, getReferer, init, isWebmssdk, registerWsSigner,
report, setTTWebid, setTTWebidV2, setTTWid, setUserMode
```

`frontierSign({url, params, body, method})` returns `{"X-Bogus": "..."}`. `X-Gnarly` and
`X-Dynosaur` are appended by the SDK's XHR interception rather than by that call, so they are
produced on the request path and not through the public entry point.


## X-Bogus

A different construction from the other two: a nine-byte payload, RC4 under a random one-byte
key, and base64 under alphabet s1. Full detail in [XBOGUS.md](XBOGUS.md).

![structure](img/36-xbogus-structure.png)

## Which alphabet goes where

Replacing each `s0`..`s3` slot with a counting accessor and then calling every exported
function shows the binding directly:

![alphabet use](img/41-alphabet-use.png)

`s3` carries X-Gnarly and X-Dynosaur, `s1` carries X-Bogus. `s2` differs from `s1` at a single
index, 62, where `+` becomes `-`, and belongs to `fn_2339` — `module[986]`.

### The query signer

`fn_2339` assembles its argument into `&k=v` pairs, drops the leading `&`, draws a random byte,
encrypts under RC4 with that byte as the key, and encodes the key followed by the ciphertext
under `s2`. Its callers, `fn_3892` and `fn_42d6`, use the result as the `eq` parameter on
telemetry and `/web/resource` requests.

It takes no part in the XHR signing path, so calling the SDK's exported functions never reaches
it. It has its own VM entry, `T(9017, scope, this, arguments, 0, 40)`, and driving that entry
directly produces values that decrypt back to the exact input:

![query signer](img/42-query-signer.png)

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
