# Decompiled output

The 325 functions the disassembler recovers from `webmssdk.js` as served, committed so they can
be read without building anything.

New here? [docs/WALKTHROUGH.md](../docs/WALKTHROUGH.md) works through the whole reverse.

## Worth reading first

| file | what it shows |
|---|---|
| `functions/fn_04e3.js` | the codec registry — `s0`–`s3` bound to their alphabets, inline |
| `functions/fn_f060.js` | the signing orchestrator; calls both payload producers |
| `functions/fn_c89d.js` | 16-field payload producer |
| `functions/fn_e13b.js` | 22-field payload producer |
| `functions/fn_200d.js` | the encoder — key generation, round count, splice |
| `functions/fn_d100.js` | TLV serialiser, dispatching on `typeof` |
| `functions/fn_bb64.js` | FNV-1a and payload assembly |
| `functions/fn_11393.js` | X-Bogus payload: envcode, ubcode, the `bogusIndex` counter |
| `functions/fn_11737.js` | X-Bogus finaliser: XOR fold, RC4, base64 under `s1` |
| `functions/fn_2339.js` | the `eq` query signer: RC4, base64 under `s2` |
| `functions/fn_5f10.js` | canvas and font fingerprint collection |

## Notation

| | |
|---|---|
| `/*04e3*/` | bytecode address of the instruction |
| `rN` | VM slot N. 0–6 are fixed: `null`, `undefined`, `true`, `false`, return, `this`, `arguments` |
| | a slot at or above the heap boundary (14 on 1.0.0.422) is a boxed closure variable |
| `= "..."` | a decrypted string, inlined from the pool |
| `vm_name(...)` | a classified opcode with its raw operands |
| `vm_opNNN(...)` | an operand-less opcode — a whole JavaScript function in its own right |
| `return x` | slot 4 was written, which ends the frame |
| `closure(fn_XXXX, heap=N)` | creates a closure over entry pc `XXXX` |

To regenerate these, and the whole-program and macro-opcode listings alongside them, run the
disassembler as [the README](../README.md) describes.

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
