# X-Bogus

The third signature in the bundle, and the one that behaves least like the other two.
X-Gnarly and X-Dynosaur share a cipher and a payload format; X-Bogus does not use either.

## Where it is built

Two functions, reached through `frontierSign`:

| | |
|---|---|
| `fn_11393` | builds the payload and the header byte |
| `fn_11737` | checksums, encrypts and encodes |
| `fn_119d5` | wraps the result as `{ "X-Bogus": ... }` |

![wrapper](img/34-xbogus-wrapper.png)

`r20` here is the computation; `fn_04e3` — the codec registry — supplies the encoder, and
`module[966]` supplies the cipher.

## The payload

Nine bytes, assembled field by field:

![payload](img/32-xbogus-payload.png)

`bogusIndex` is a counter on the shared state object. It is read, incremented, written back,
and its low six bits go into the payload. Two calls in the same page therefore differ even
when everything else about them is identical.

## The finaliser

![final](img/33-xbogus-final.png)

The nine bytes become ten, an XOR fold runs across them, a random salt byte is drawn, and the
result is encrypted and encoded.

## The cipher

`module[966]` is RC4, in full, as an operand-less opcode:

![rc4](img/35-rc4.png)

Key schedule and keystream are textbook. The key is `args[0]`, the data `args[1]`, and the
result lands in slot 4. The key is one character: the random salt byte, which is also
prepended to the output in clear, so the receiver can re-derive the keystream.

## The whole construction

![structure](img/36-xbogus-structure.png)

The final step is base64 under alphabet **s1**, `Dkdpgh4ZKsQB80/Mfvw36XI1R25+WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe=`.

The same construction — random single-byte key, RC4, custom base64 — appears a second time in
`fn_2339`, which signs a query string and encodes under **s2** instead. s1 and s2 differ at
exactly one index.

## Verification

Twelve values taken straight from `frontierSign`, then put through the reconstruction:

![evidence](img/37-xbogus-evidence.png)

`bogusIndex` recovers as 1 to 12 across twelve consecutive calls, one step each and no gaps.
It is readable only after base64 under s1 and RC4 under the salt byte; either one wrong yields
no ordered sequence.

The rest of the payload behaves exactly as the code says it should. Bytes 1 to 7 hold
`envcode` 33038 and `ubcode` 69 and never move, because they are session constants. Bytes 8
and 9 are the checksum and the random tail, and never repeat. The header byte takes two
values and two only, `0b01100000` and `0b01110000`, differing in bit 4 — the random bit.

![verification](img/39-xbogus-verified.png)

Every value re-encrypts to the original, character for character, and the RC4 in the bundle
reproduces the published test vectors.

## Two paths in one bundle

![literal](img/38-xbogus-literal.png)

On 1.0.0.422 the XHR signing path appends `X-Bogus=1` as a constant. The generator above is
reached through `frontierSign`, which the page calls directly, and which produced every value
in the table. Both paths ship together and both are live.

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301)
