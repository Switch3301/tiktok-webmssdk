# Analysis notes

Properties of this VM that determine how it has to be read.

## Operand positions must come from the shipped file

Handlers declare their operand readers in a single `var` list, and the position of each
reader in that list *is* the operand index:

```js
function(n){var t=U(n),r=U(n),i=U(n),o=U(n),e=U(n),u=U(n),f=U(n);
  K(n,t,L(n,i)[L(n,f)]=L(n,u));
  var c=x[e],a=x[o],v=c+":"+a;B[v]||(B[v]=m(c,a)),K(n,r,B[v])}
```

Here the decode is `m(c, a)` with `c = x[e]` at position **4** and `a = x[o]` at position
**3**.

Any transformation that reorders or re-emits those declarations changes the indices. A
pretty-printer that hoists two of the readers out of the list and re-emits them as bare calls
shifts every later index by one, and the body is left referencing names that no longer exist.
The arithmetic still runs; it just reads the wrong operands.

At `0x10a46`, operands `[7, 30, 5, 5, 255, 12, 29]`:

```
positions from the shipped file   enc = op[4] = 255, key = op[3] = 5   ->  "onreadystatechange"
positions after reordering        enc = op[3] = 5,   key = op[2] = 5   ->  a slot XORed with itself
```

The second produces bytes that are not text. Decoded leniently it surfaces as
`"\u{fffd}\u{fffd}#K|"` where the value is `fillText` — a wrong property name that reads like
real data.

**So the disassembler takes `webmssdk.js` as served.** Handler bodies are reduced to a
whitespace-free canonical form before any pattern is applied, so one rule matches minified and
formatted input alike. Whitespace between two identifier characters is preserved, since
dropping it turns `var t` into the identifier `vart`.

## A pair either decodes or it is named

A `(ciphertext, key)` pair is accepted only when it produces text. Decoding leniently yields
replacement characters that read like a short identifier, and such a result cannot be told
apart from a real one, so it is never emitted.

Every decode in the output therefore stands on a pair traced to its operand positions. On
1.0.0.422 that resolves 1044 of 1047 slots exactly, with no inference and no site left
unresolved; the other three slots are the XOR keys, which are plaintext by design.

## Everything the minifier can rename is detected

Between 1.0.0.368 and 1.0.0.422:

| | 1.0.0.368 | 1.0.0.422 |
|---|---|---|
| opcode byte order | big-endian | little-endian |
| operand readers u8/u16/u24 | `I` / `N` / `D` | `R` / `U` / `S` |
| slot get / set | `J` / `Q` | `L` / `K` |
| context pc / slots / parent | `M` / `u` / `A` | `A` / `o` / `u` |
| heap boundary | 20 | 14 |
| string pool / decoder / cache | `m` / `p` / `w` | `x` / `m` / `B` |
| runner | `x` | `T` |

Each is derived from the source at run time: byte order from the shift positions in the
reader's AST, the primitives from their body shape, the pools by majority vote across the
handlers that decode, the runner from the dispatch loop. A table keyed on any of these names
decodes a different build into garbage that still parses.

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
