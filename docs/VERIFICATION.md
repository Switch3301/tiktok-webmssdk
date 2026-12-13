# Verification

![results](img/20-verification.png)

The disassembler is checked against the running VM, and every encoding the SDK produces is
decrypted and rebuilt — `X-Gnarly` and `X-Dynosaur` from captured browser traffic, `X-Bogus`
and the `eq` query signer from the SDK's own code driven directly.

## 1. Disassembler vs the live VM

The dispatch loop in an unmodified `webmssdk.js` was instrumented to log every `(pc, opcode)`
executed, and the trace compared to the static disassembly.

```
static instructions   : 8564
runtime dispatches    : 7916
unique runtime (pc,op): 155

  match          : 155
  not in static  : 0
  opcode differs : 0
```

155 is the number of *distinct* instructions reached during SDK initialisation — a lower bound
on correctness, not on coverage.

## 2. Signature format vs captured traffic

![decrypted X-Gnarly](img/27-xgnarly-decrypted.png)


`X-Gnarly` from a HAR of real browser traffic, decrypted with the recovered format:

```
41/41 decrypted (100%)

  scm_version              1.0.0.368   x41
  version                  5.1.3-ZTCA  x41
  rounds                   5..20
  timestamp vs wall-clock  -1..0 s
```

Every sample decrypts. Three fields make this self-validating:

- **`scm_version` = `1.0.0.368`** — the decrypted payload names the SDK build that produced it,
  and it matches the build this repo's tooling was pointed at.
- **`timestamp`** — within one second of the HAR's own `startedDateTime` on all 41 samples.
- **`rounds`** — lands in `5..20`, exactly the range of `(sum(w & 0xF) & 0xF) + 5` over a
  12-word key.

### Current traffic, 1.0.0.422

The same format decrypts live capture from the current build:

```
prefix=0x4b sign_type=1 mode=3 rounds=6 insert_pos=14

  scm_version             1.0.0.422
  version                 5.3.3
  timestamp               1797146316      capture wall-clock 1797146316
  envcode                 1
  ubcode                  12
  canvas                  2491456444
  query_string_md5        6fe45fd92953edb3dbdf685c2be423b8
  body_md5                ffffffffffffffffffffffffffffffff
  user_agent_md5          cb6264316626bd24543a9dbd24d9c17a
  num_total_requests      7
  num_encrypt_requests    1
  field_8                 1002707668
  field_14                68802
  field_15                2692242456
  fixed_11                1
  verify                  929183328
  check_all               1396810004
```

A second capture one request later shows the counters advancing — `num_total_requests` 7 to 8,
`num_encrypt_requests` 1 to 2 — with `user_agent_md5`, `canvas`, `field_8`, `field_14` and
`field_15` unchanged, as expected for the same browser and session.

So the format holds across two SDK generations, `1.0.0.368` and `1.0.0.422`, and across both
`5.1.3-ZTCA` and `5.3.3` payload versions.

## What this confirms about the static analysis

Each of these was derived from the bytecode before any of the above was run:

| derived statically | confirmed by |
|---|---|
| `s3` = `u09tbS3UvgDEe6r-...` is the wire alphabet | decrypts; any other alphabet fails |
| byte 0 is a constant `0x4b` | `prefix=0x4b` = `sign_type 1`, flag `8`, `mode 3` |
| key is 12 x u32 = 48 bytes, little-endian | key words read as 12 LE u32 |
| key is per-request random | distinct key on every sample |
| `rounds` varies per request | 5..20 across the corpus |
| key spliced at a computed index, not fixed | `insert_pos` differs per sample (14, 67, ...) |
| payload is TLV | tag/length/value walk parses all 41 cleanly |
| FNV-1a `0x811C9DC4` / `0x01000193` | the hash used for the hash fields |
| body entropy 7.78 bits/byte after the magic | stream cipher over the whole body |

The cipher implementation itself is not published here.

## X-Dynosaur

The same construction with a different tag schema decrypts from the same request:

![decrypted X-Dynosaur](img/28-xdynosaur-decrypted.png)

## X-Bogus

Twelve values from `frontierSign`, decrypted and rebuilt:

![X-Bogus verification](img/39-xbogus-verified.png)

The `bogusIndex` counter recovers as 1 to 12 across twelve consecutive calls, which only
happens when the alphabet and the RC4 key are both right. Full detail in [XBOGUS.md](XBOGUS.md).

## Alphabets

The four base64 tables the disassembler recovers from `fn_04e3`, checked against the values the
SDK defines at run time:

![alphabets at runtime](img/40-alphabets-runtime.png)

![alphabet use](img/41-alphabet-use.png)

Five `frontierSign` calls produce five `s1` reads and no others, which both confirms the
X-Bogus binding and accounts for every alphabet lookup made.

## The query signer

`fn_2339` driven at its own VM entry with a known object:

![query signer](img/42-query-signer.png)

Six values, six different random keys, and every one decrypts to the exact string that went in
— the cursor field counting 0 to 5 as supplied. All six re-encrypt character for character.

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
