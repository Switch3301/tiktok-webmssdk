# webmssdk VM — architecture (1.0.0.422)

Everything here is derived from the shipped `webmssdk.js` as served, read with the
disassembler in this repository. Every claim below points at a line in the 1.0.0.422 build.

## 1. Container

![container](img/01-container.png)


The whole program is one base64 literal (69,560 chars) decoded by a bundled inflate
implementation (`dwInfl.dwAbA`), giving **99,595 bytes** of bytecode held in `O`.

```
base64 literal  69,560 chars
  -> custom b64 decode (k)      52,168 bytes
  -> raw DEFLATE (dwInfl.dwAbA) 99,595 bytes   = O, the bytecode
```

## 2. Interpreter

![runner](img/02-runner.png)


```js
function T(n, t, r, i, o, e) {
    var u = { A: n, o: [], C: [], B: [], u: t, I: e };
    for (u.o[0] = null, u.o[1] = undefined, u.o[2] = true, u.o[3] = false,
         u.o[4] = j, u.o[5] = r, u.o[6] = i;
         u.A < O.length && L(u, 4) === j;) {
        var f = O[u.A++] | O[u.A++] << 8;
        try { Q[f](u); }
        catch (n) {
            if (0 === u.C.length) throw n;
            u.B = [];
            u.B.push({ t: "0", v: n });
            u.A = u.C[u.C.length - 1].h;
        }
    }
    return L(u, 4);
}
T(0, undefined, E, [], 0, 14);
```

Entry point is `pc = 0`, heap boundary `I = 14`.

### Context object

| field | meaning |
|---|---|
| `u.A` | program counter into `O` |
| `u.o[]` | slot array (registers + heap-boxed locals) |
| `u.C[]` | try-frame stack; each `{h, f}` = handler pc, finally flag |
| `u.B[]` | exception value stack; entries `{t, v}` |
| `u.u` | parent context (closure scope chain) |
| `u.I` | heap boundary — slots `>= I` are boxed as `{v}` |

### Fixed slots

```
o[0] = null      o[1] = undefined   o[2] = true   o[3] = false
o[4] = j         (RET sentinel; loop runs while o[4] === j)
o[5] = this      o[6] = arguments
```

`j` is a unique empty object used as "no return value yet". The loop terminates when
slot 4 stops being `j`, i.e. when a RETURN writes to it.

## 3. Operand readers

![primitives](img/03-primitives.png)
 — all little-endian

```js
function U(n) { return O[n.A++] | O[n.A++] << 8; }                       // u16
function R(n) { return O[n.A++]; }                                       // u8
function S(n) { return O[n.A++] | O[n.A++] << 8 | O[n.A++] << 16; }      // u24
```

The opcode itself is a **little-endian u16**, read inline in the dispatch loop.

## 4. Slot primitives

```js
function D(n, t, r) { n.o[t] = r; }                                  // raw write
function K(n, t, r) { t >= n.I ? n.o[t].v = r : n.o[t] = r; }        // write
function J(n, t)    { return n.o[t]; }                               // raw read
function L(n, t)    { return t >= n.I ? n.o[t].v : n.o[t]; }         // read
function G(n, t)    { return t >= n.I ? n.o[t].v++ : n.o[t]++; }     // post-increment
function F(n)       { return { v: n }; }                             // box
function P(n) {                                                      // unwind
    for (var t = 0, r = n.C.length - 1; r >= 0 && !n.C[r].f; r--) t++;
    for (r = 0; r < t; r++) n.C.pop();
    n.A = n.C[n.C.length - 1].h;
}
```

`L`/`K` are the heap-aware pair: a slot index at or above the boundary is a box, so
the real value lives behind `.v`. This is how closures capture variables.

## 5. Dispatch table

`Q` is a flat array of **370** handler functions, built at line 348 of the clean source
(232,147 chars). Each handler takes the context and reads its own operands, so the
instruction length is implied by the reader calls in its body:

```js
// opcode 207 — the first instruction executed
function(n) {
    var t = U(n), r = U(n), i = R(n);
    D(n, r, F(undefined));
    K(n, t, i);
}
```

That handler reads `u16, u16, u8` = 5 operand bytes, so with the 2-byte opcode the whole
instruction is 7 bytes. The disassembler derives every instruction's width this way
instead of hardcoding a table.

## 6. What changed from 1.0.0.368

| | 368 | 422 |
|---|---|---|
| opcode width | u16 **big-endian** | u16 **little-endian** |
| u16 reader | `N(n)` BE | `U(n)` LE |
| u8 reader | `I(n)` | `R(n)` |
| u24 reader | `D(n)` BE | `S(n)` LE |
| pc | `n.M` | `u.A` |
| slots | `n.u[]` | `u.o[]` |
| parent | `n.A` | `u.u` |
| try stack | `n.o[]` | `u.C[]` |
| exception stack | `n.N[]` | `u.B[]` |
| bytecode size | 87,663 B | 99,595 B |

The architecture is unchanged — the endianness flipped and the context fields were
renamed. A disassembler that hardcodes either will read garbage: 368's big-endian
reader sees opcode `0xCF00` (52992) where 422 means `0x00CF` (207).

## String pool

![string scheme](img/06-string-decoder.png)

Strings are `base64(plaintext XOR key)` with the key itself a pool entry. 67 opcodes perform
the pairing; each is traced to the operand positions that supply the two halves.

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
