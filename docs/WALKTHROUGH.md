# Reversing the webmssdk VM

A complete static reverse of the stack VM inside TikTok's `webmssdk.js`, from locating the
bytecode to reproducing a captured signature byte-for-byte.

Every figure is source taken verbatim from the shipped file, or output produced by the tool.

---

## The problem

`webmssdk.js` is 248 KB of minified JavaScript that produces the signatures on TikTok's web
API. Searching it for `X-Bogus`, `X-Gnarly`, or any property name you expect to find returns
nothing. There is no signing code in the file in any form a reader would recognise.

That is the design. The file is an interpreter, and the logic is bytecode.

The useful property of a VM, from a defender's point of view, is that **it moves the analysis
cost from "read this function" to "build a toolchain first."** A reader who wants one
algorithm has to recover an entire instruction set to get it. This walkthrough is that
toolchain, and the reasoning that produces it.

---

## 1. Locating the bytecode

![container](img/01-container.png)

The whole program is one base64 literal, inflated at load. Finding it needs no insight: it is
the only literal in the file over a few thousand characters, and the surrounding call names
its own decoder. 69,560 base64 characters → 52,168 bytes → **99,595 bytes of bytecode** after
raw DEFLATE.

Worth noting what this buys the defender: the bytecode is not greppable, not in the AST, and
not visible to any tool that reasons about JavaScript. It is a string until the moment it
runs.

## 2. The interpreter is the Rosetta stone

![runner](img/02-runner.png)

One function reads that buffer and dispatches. It is short, and it fixes **every** parameter
the disassembler needs:

| what it tells you | how |
|---|---|
| opcode width and byte order | `O[u.A++] \| O[u.A++] << 8` — u16, little-endian |
| where handlers live | `Q[f](u)` |
| the context layout | `{A: pc, o: slots, C: try, B: exceptions, u: parent, I: heap}` |
| entry point and heap boundary | `T(0, void 0, E, [], 0, 14)` |
| what ends a frame | the loop condition |

The loop condition is the subtle one. It runs **while slot 4 still holds the sentinel `j`**,
so a write to slot 4 terminates the frame. That single line is why the decompiler emits
`return x` instead of `RET = x`: a store to that slot is a return, and treating it as a store
makes every function appear to fall through its own exit.

The exception path is equally informative — `u.C` is a stack of `{h, f}` frames and unwinding
is `u.A = u.C[top].h`, so try/catch is pc manipulation rather than a native construct.

## 3. Primitives, found by shape

![primitives](img/03-primitives.png)

Three operand readers and six slot accessors. These are identified by **body shape, never by
name**:

- an operand reader is a one-expression function returning N shifted reads of `O[n.A++]`; the
  count gives the width, and the shift positions give the byte order
- a slot accessor is `t >= n.I ? n.o[t].v : n.o[t]` — the ternary against the heap boundary is
  the signature
- the box is `{v: n}`, the unwind walks `n.C` popping until a finally flag

This matters because all nine are renamed between builds. Matching on `U`, `R`, `S` works on
one version and silently mis-parses the next.

## 4. The instruction set has no table

![handler table](img/08-handler-table.png)

370 handlers in a flat array, indexed by opcode. There is no opcode table anywhere in the
file, because **each handler reads its own operands**:

![ordinary opcode](img/04-opcode-ordinary.png)

Opcode 207 calls `U, U, R` — u16, u16, u8 — so the instruction is 7 bytes including its
opcode. Every width in the program is recovered this way, by reading the handler body and
counting reader calls in evaluation order.

"Evaluation order" is doing real work in that sentence. In
`K(n, U(n), L(n, U(n))[L(n, t)] = L(n, i))` the read inside the **assignment target** happens
before the right-hand side. Walking only the RHS loses one operand per occurrence, and the
program counter drifts — not immediately, but a few thousand instructions later, which makes
it look like a decoding failure somewhere else entirely.

### The part that defeats text search

![macro opcode](img/05-opcode-macro.png)

**106 of the 370 opcodes take no operands.** Each is an entire JavaScript function compiled
into one opcode, reading its arguments from slot `o[6]`. The one above is 33,817 characters
and binds 195 module functions; the largest is 59,681.

So the file contains two different things under one array: a conventional instruction set, and
a pile of ordinary JavaScript hidden behind an index. Anything interesting — fingerprinting,
the crypto, the module graph — lives in the second category, which is why the file does not
respond to grep.

## 5. Strings are encrypted with keys from the same pool

![string decoder](img/06-string-decoder.png)

`base64(plaintext XOR key)`, where the key is **itself an entry in the pool**. There is no key
material to find; a slot is ciphertext in one instruction and a key in another.

![string opcode](img/07-string-opcode.png)

67 different opcodes perform this pairing, each with its own operand layout. Resolving them
means tracing, per handler, which operand supplies the ciphertext and which supplies the key —
positionally, from the handler body. A pair guessed wrong still decodes to *something*:

```
correct pair     x[255] with key x[5]   ->  "onreadystatechange"
wrong pair       x[5]   with key x[5]   ->  bytes that are not text
```

Decoded leniently, the second surfaces as `"\u{fffd}\u{fffd}#K|"` where the value was
`fillText`. A wrong property name cannot be distinguished downstream from a correct one, so a
pair is accepted only once it produces text.

Reading each pair from its traced operand positions resolves all 1044 encrypted slots of the
1047 exactly — the other three are the XOR keys, which are plaintext by design:

![decrypted strings](img/22-decrypted-strings.png)

The bot-detection surface is visible here: `__webdriver_evaluate`, `__selenium_unwrapped`,
`__$webdriverAsyncExecutor`, `_selenium`, `puppeteer`, alongside `canvasIntegrity` and
`jsFontsList`.

## 6. What the toolchain produces

Linear disassembly, every instruction annotated with the handler that defines it:

![disassembly](img/17-disassembly.png)

Decompiled form, strings resolved and inlined, one file per function:

![program](img/18-program.png)

And the full instruction set with per-opcode operand signature and width:

![opcode table](img/24-opcode-table.png)

## 7. Reading the result

With strings resolved, structure becomes legible without further work:

![codec registry](img/09-codec-registry.png)

![alphabets](img/30-alphabets.png)

Four base64 alphabets registered by name. The bindings are read from the `defineProperty`
operands — not inferred from proximity, which matters because operand numbers are overloaded:
the same value is a pool index in one handler and a slot index in another. Scanning operands
for "interesting" numbers yields values that are wrong but well-formed.

`s3` is the alphabet the signatures use.

## 8. Following it to the crypto

The module map recovered from the macro opcode resolves the callees:

![module map](img/23-module-map.png)

The orchestrator loads ten of them through the enclosing scope:

![signing path](img/10-signing-path.png)

Two payload producers. The 16-field table, verbatim from the decompiled output:

![payload](img/25-payload-16.png)

![16-field producer](img/11-producer-16.png)

![22-field producer](img/12-producer-22.png)

Both hash inputs with FNV-1a/32, both constants loaded in one instruction:

![fnv](img/14-fnv.png)

Both serialise as TLV with a type switch:

![tlv](img/15-tlv.png)

Both end at the same encoder:

![encoder](img/13-encoder.png)

### Why the output looks structureless

The encoder generates a **fresh 48-byte key per request** from `Math.random()`, derives the
round count from the key, and inserts the key into the ciphertext **at an index computed from
the key itself**.

The consequences are visible on the wire before any of this is known. Decode 41 captured
`X-Gnarly` values and measure them: exactly one byte position is constant (`0x4b`), and the
remainder measures 7.78 bits per byte. That is the signature of a stream cipher over the whole
body with nothing fixed to anchor on — and the computed insertion position is why even the key
offset moves.

Which also means there is no key to recover. Any analysis that reports a static key for this
build is describing something else.

The constants that identify the primitives:

![constants](img/31-constants.png)

And the wire format the whole pipeline produces:

![wire format](img/29-wire-format.png)

Decrypting a captured value returns a coherent record that names the build which produced it:

![decrypted X-Gnarly](img/27-xgnarly-decrypted.png)

The second parameter from the same request, same cipher, different tag schema:

![decrypted X-Dynosaur](img/28-xdynosaur-decrypted.png)

Full detail in [SIGNATURES.md](SIGNATURES.md).

## 9. Fingerprint collection

![fingerprint](img/16-fingerprint.png)

## 10. Does it hold up

![report](img/19-report.png)

![verification](img/20-verification.png)

Two independent checks. The disassembly is compared against the running VM — every `(pc,
opcode)` the interpreter executed, matched to the static output. And the recovered signature
format is run against captured traffic: 41 of 41 decrypt, and 41 of 41 **re-encrypt to the
identical string**.

The payload is self-validating, which is the useful part. It carries `scm_version` in
plaintext, reading `1.0.0.368` on all 41 — the build the tooling was pointed at — with an
embedded timestamp within one second of the capture's own clock.

## 11. Why this is version-agnostic

![versions](img/21-versions.png)

Between two builds six months apart the opcode byte order flipped, every context field was
renamed, the operand readers were renamed, the string pool and decoder were renamed, and the
interpreter itself went from `x` to `T`.

None of that is accidental, and none of it is hard to re-derive **if nothing is hardcoded**.
Every row above is recovered from the source at run time: byte order from shift positions in
the reader's AST, primitives from body shape, pools by majority vote across the decoding
handlers, the interpreter from the dispatch loop.

The general rule this VM teaches: *anything the minifier can rename is not a fact about the
program.* Build a table keyed on one of those names and it will decode the next build into
output that still parses, still looks reasonable, and is wrong.

See [ANALYSIS-NOTES.md](ANALYSIS-NOTES.md) for the operand-position constraint that follows
from the same principle.

---

## Author

This analysis and the tooling that produced it are the work of **Switch3301**.

| | |
|---|---|
| GitHub | [github.com/Switch3301](https://github.com/Switch3301) |
| Telegram | [@switch3301](https://t.me/switch3301) |

Specialising in reverse engineering of obfuscated JavaScript and native targets, VM
devirtualisation, request signing and anti-bot systems, and API automation. Available for
consulting and contract work — questions about this analysis are welcome through either
channel above.

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
