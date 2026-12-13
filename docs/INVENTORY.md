# Encryption inventory

Every encoded or signed value seen in TikTok web traffic, and whether it belongs to
`webmssdk.js`.

## Produced by webmssdk

| value | scheme | verified by |
|---|---|---|
| `X-Gnarly` | ChaCha20 with custom constants and key-derived rounds over a TLV payload, key spliced at a computed index, `s3` base64 | 41 of 41 captured samples decrypt, and re-encrypting under the original key reproduces the input byte for byte, 41/41 |
| `X-Dynosaur` | the same cipher and framing, different tag schema (tags 32–56) | 2/2 live samples decrypt with coherent fields |
| `X-Bogus` | a nine-byte payload, XOR fold, RC4 under a random one-byte key, `s1` base64 | 12/12 decrypt and re-encrypt byte-identical; see [XBOGUS.md](XBOGUS.md) |
| `eq` query signer | `&k=v` pairs, RC4 under a random one-byte key, `s2` base64 | 6/6 decrypt to the exact input and re-encrypt byte-identical |
| string pool | `base64(plaintext XOR key)`, the key itself a pool entry | 1044 of 1047 exact, no inference; the other three are the keys |
| bytecode container | base64 under a custom alphabet, then raw DEFLATE | static reconstruction, reproduced on load |

![string scheme](img/06-string-decoder.png)

All five encodings the SDK owns are reversed, and every one has been reproduced against values
the SDK itself produced. [VERIFICATION.md](VERIFICATION.md) collects the runs.

### The two signing paths

`X-Gnarly` and `X-Dynosaur` are attached by the XHR signing path. `X-Bogus` has two: that same
path appends the literal string `1`, while `frontierSign` calls the generator. Both ship in the
same bundle. The `eq` signer is reached by neither, and serves telemetry and `/web/resource`
requests through `fn_3892` and `fn_42d6`.

## Not produced by webmssdk

Checked against the decrypted pool — none of these strings appear in it.

| value | where it comes from |
|---|---|
| `msToken` | server, via `Set-Cookie` |
| `verifyFp` | separate fingerprint generator, format `verify_<base36>_<5 groups>` |
| `x-signature` | CDN URL signing on `p16-common-sign.tiktokcdn.com`; 28 chars = 20-byte digest in base64 |
| `signature` | video CDN on `v16-webapp-prime.tiktok.com`; 32 hex = MD5 |
| `ttwid` | server-issued cookie |
| `odinId` | first segment of the `multi_sids` cookie |
| `tt-csrf-token` | `tt_csrf_token` cookie |
| `tt-ticket-guard-*` | DPoP-style ticket family: ECDSA P-256 over `ticket=…&path=…&timestamp=…`, keyed to the public key sent at login |
| `x-secsdk-csrf-token` | `@byted/secsdk`, obtained by a HEAD with `x-secsdk-csrf-request: 1` |

These are separate systems. Reversing `webmssdk` does not cover them.

## Constants

![constants](img/31-constants.png)

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
