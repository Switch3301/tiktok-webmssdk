<div align="center">

# webmssdk VM

Static reverse of the stack virtual machine inside TikTok's `webmssdk.js`

</div>

![decompiled output](docs/img/09-codec-registry.png)

<div align="center">

`analysis/functions/fn_04e3.js`, as the tool produces it

</div>

---

| | |
|---|---|
| **Follow the reverse** | [docs/WALKTHROUGH.md](docs/WALKTHROUGH.md) — 30 figures, from locating the VM to the signing code |
| **Read the output** | [analysis/](analysis/) — 325 decompiled functions, no build required |
| **The VM itself** | [docs/VM.md](docs/VM.md) — interpreter, primitives, slot model |
| **All 370 opcodes** | [docs/OPCODES.md](docs/OPCODES.md) — operands, width, use counts |
| **The encodings** | [docs/INVENTORY.md](docs/INVENTORY.md) — every encryption, and which belong to this SDK |
| **Signature internals** | [docs/SIGNATURES.md](docs/SIGNATURES.md) — codecs, payloads, signing path |
| **X-Bogus** | [docs/XBOGUS.md](docs/XBOGUS.md) — payload, RC4, the alphabet, both signing paths |
| **Verification** | [docs/VERIFICATION.md](docs/VERIFICATION.md) — trace match, every value reproduced |
| **Analysis notes** | [docs/ANALYSIS-NOTES.md](docs/ANALYSIS-NOTES.md) — why operand positions come from the shipped file |

---

The SDK's logic is not in its JavaScript. The file carries a base64 literal that inflates to
99,595 bytes of bytecode, and a 370-entry handler table that interprets it. Signing, device
fingerprinting and the bot checks all live in there.

This reads it statically. No JS runtime, no instrumentation, no deobfuscation pass — the
shipped minified file is parsed and the VM recovered from the handler bodies.

```
bytecode     99595 bytes          handlers     370 (106 with no operands)
endian       Little               instrs       8564 covering 100.0%
entry pc     0x0                  string pool  1047 slots
heap bound   14                   decoded      1044/1047 exact, 0 inferred
pc/slots     ctx.A / ctx.o        module map   194 slot bindings
readers      u8=R u16=U u24=S     decompiled   325 functions
```

Every value there is detected. Between `1.0.0.368` and `1.0.0.422` the opcode byte order
flipped and all six context fields were renamed; the same binary reads both.

| | 1.0.0.422 | 1.0.0.368 |
|---|---|---|
| bytecode | 99,595 B | 87,663 B |
| opcodes | 370 | 364 |
| instructions | 8,564 | 7,505 |
| coverage | 100% | 100% |
| functions | 325 | 311 |
| strings decrypted | 1044 / 1047 | 989 / 994 |
| unclassified uses | 0.54% | 0.19% |
| …taking operands | 0 | 0 |
| endian | little | big |
| readers u8/u16/u24 | `R`/`U`/`S` | `I`/`N`/`D` |
| slot get/set | `L`/`K` | `J`/`Q` |
| ctx pc/slots/parent | `A`/`o`/`u` | `M`/`u`/`A` |
| heap boundary | 14 | 20 |

## Strings

Every string is `base64(plaintext XOR key)`, and the key is itself an entry in the same pool.
67 distinct opcodes pair them. Reading each pair from its traced operand positions resolves
1044 of 1047 slots exactly, with nothing inferred — the other three are the keys.

Decrypted, the bot-detection surface is just there in the pool: `__webdriver_evaluate`,
`__selenium_unwrapped`, `__$webdriverAsyncExecutor`, `_selenium`, `puppeteer`, alongside
`canvasIntegrity` and `jsFontsList`.

## Signatures

`X-Gnarly` and `X-Dynosaur` are one construction with two payloads, 16 and 22 tagged fields,
through a single encoder:

```
header          0x4b = (sign_type 1 << 6) | 0x08 | (mode 3)
cipher          ChaCha20, custom constants, key-derived rounds
rounds          (Σ(wᵢ & 0xF) & 0xF) + 5        ->  5 to 20
key             12 × u32 = 48 bytes, fresh per request
key placement   spliced in at an index computed from the key
hash            FNV-1a/32, 0x811C9DC4 / 0x01000193
payload         TLV, type-dispatched
encoding        s3
```

`X-Bogus` shares none of it: a nine-byte payload carrying a counter that advances on every
call, an XOR fold, RC4 under a random one-byte key, base64 under `s1`. The same construction
signs `&k=v` query strings under `s2` for telemetry and `/web/resource` requests.

Four alphabets are bound by name in `fn_04e3`, read straight out of the `defineProperty`
operands. `s1` and `s2` differ at one index; `s3` carries the signatures:

```
s0  ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=
s1  Dkdpgh4ZKsQB80/Mfvw36XI1R25+WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe=
s2  Dkdpgh4ZKsQB80/Mfvw36XI1R25-WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe=
s3  u09tbS3UvgDEe6r-ZVMXzLpsAohTn7mdINQlW412GqBjfYiyk8JORCF5/xKHwacP=
```

## Verification

41 `X-Gnarly` from a browser HAR decrypt, and re-encrypting the decrypted fields under the
original key reproduces all 41 byte for byte. The payloads name the build that made them —
`scm_version 1.0.0.368` on every one, matching the build analysed — with timestamps inside a
second of the capture clock.

| | |
|---|---|
| `X-Gnarly` | 41/41 decrypted, 41/41 re-encrypted byte-identical |
| `X-Dynosaur` | 2/2 decrypted |
| `X-Bogus` | 12/12 decrypted, 12/12 re-encrypted byte-identical |
| `eq` signer | 6/6 decrypt to the exact input, 6/6 byte-identical |
| alphabets | 4/4 against the running SDK |
| disassembler vs live VM | 155/155 unique `(pc, opcode)`, 0 missing |

## Build

```bash
cargo build --release
./target/release/disasm webmssdk.js out/
```

Any `webmssdk.js` works; the CDN path for a build is
`.../tiktok_web_login_static_eu/webmssdk/<version>/webmssdk.js`.

| | |
|---|---|
| `vm.json` | detected VM shape |
| `opcodes.json` | 370 handlers, operand signatures, normalised source |
| `disasm.asm` | linear disassembly, each instruction annotated with its handler |
| `program.js` | whole program in one file |
| `decompiled/fn_*.js` | 325 per-function reconstructions |
| `macro-opcodes.js` | the operand-less opcodes, in full |
| `strings.json` | the string pool, raw and decrypted |
| `modules.json` | 194 module slots to entry pc |

## How detection works

| property | method |
|---|---|
| bytecode blob | largest base64 literal, inflated |
| byte order | shift positions in the reader's AST |
| operand readers | count of `O[pc++]` reads in the body |
| slot get/set/box/unwind | body shape (`t >= n.I ? n.o[t].v : n.o[t]`) |
| runner | 6-param function containing the dispatch loop |
| entry pc, heap boundary | the runner's own call site |
| context fields | the runner's object literal |
| instruction width | reader calls per handler, in evaluation order |
| string decryption | `m(enc,key)` call sites traced to operand positions |
| pool/decoder/cache names | majority vote across decoding handlers |
| module map | `o.o[n] = { v: function(){ return T(pc,…) } }` inside `op296` |

Handler sources are normalised to canonical naming before matching, so one recipe covers every
build. That took 422 from 74 unclassified opcodes (18.4% of uses) to 45 (0.54%) — and on neither
build does any of the remainder take operands.

## Opcodes that are whole functions

![opcodes](docs/img/04-opcode-ordinary.png)


264 of 370 are ordinary instructions. 106 take no operands at all — they are entire
JavaScript functions compiled into a single opcode, reading arguments from the `o[6]` slot.
44 have bodies over 400 characters; the largest is 59,681.

The logic is therefore not present in the JavaScript as text. It is in the bytecode, reached
only through the dispatch table.

## Where each parameter is built

| parameter | slot | first ref | function |
|---|---|---|---|
| `X-Bogus` | `x[683]` | `0x0f201` | `fn_f060` |
| `X-Gnarly` | `x[685]` | `0x0f225` | `fn_f060` |
| `signURL` | `x[690]` | `0x0f355` | `fn_f24f` |
| `bogusIndex` | `x[749]` | `0x11543` | `fn_11393` |
| `registerWsSigner` | `x[760]` | `0x11d5c` | `fn_11a39` |
| `canvasIntegrity` | `x[350]` | `0x0620d` | `fn_5f10` |
| `deviceReport` | `x[301]` | `0x0506d` | `fn_5049` |
| `sdkVersion` | `x[427]` | `0x071f6` | `fn_6da9` |
| `key` · `rounds` · `keyString` | `x[174-176]` | `0x02178` | `fn_200d` |
| `/web/report` · `/web/common` | `x[1034-5]` | `0x06e39` | `fn_6da9` |

## Constants

| value | meaning | pool |
|---|---|---|
| `0x811C9DC4` | FNV-1a offset basis | `b[14]` |
| `0x01000193` | FNV-1a prime | `b[15]` |
| `0x20200422` | build-tagged magic, matches the version | `b[11]` |
| `0x9E3779B9` | TEA delta, present but unused | `b[1]` |
| `0x6A09E667` | SHA-2 IV | `b[83]` |
| `0x67452301` | MD5/SHA-1 IV | `b[159]` |

## Scope

This repository publishes analysis tooling and findings: the disassembler and decompiler,
the VM architecture, the opcode table, the decrypted string pool, and the structure of each
encoding.

It does not publish working signers or cipher implementations.

## Author

**Switch3301** — VM devirtualisation, request signing, anti-bot systems, API automation.
Available for contract work.

[github.com/Switch3301](https://github.com/Switch3301) · [@switch3301](https://t.me/switch3301)

## Licence

MIT. Published for research and interoperability. Not affiliated with, endorsed by, or
connected to TikTok or ByteDance.
