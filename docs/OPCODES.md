# Opcode table — webmssdk 1.0.0.422

370 opcodes. Width is the full instruction size including the 2-byte opcode.
Operand kinds are derived from each handler's reader calls, in evaluation order.
`uses` counts occurrences in the 8,564-instruction program.
Handlers with no operands and a large body are whole JavaScript functions compiled
into one opcode; `src` is their source length in characters.

![disassembly](img/17-disassembly.png)

| op | operands | width | uses | classified as | src |
|---:|---|---:|---:|---|---:|
| 0 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 25 | Call { dest: Operand(2), func: Operand(1), this: Operand(0), args: [Operand(3)] | 312 |
| 1 | `u16,u16,u16,u16,u16,u16` | 14 | 21 | Call { dest: Operand(5), func: Operand(1), this: Operand(3), args: [] | 284 |
| 2 | `u16,u16,u16,u16,u16,u16` | 14 | 4 | BinOp { dest: Operand(1), op: Ushr, lhs: Operand(4), rhs: Operand(2) | 156 |
| 3 | `u16,u16,u16,u16,u16` | 12 | 22 | Move { dest: Operand(1), src: Operand(0) | 134 |
| 4 | `u16,u16,u16,u16,u16` | 12 | 12 | UnaryOp { dest: Operand(2), op: Neg, arg: Operand(1) | 199 |
| 5 | `u16,u16,u16,u16,u16` | 12 | 5 | Move { dest: Operand(4), src: Operand(3) | 128 |
| 6 | `-` | 2 | 1 | mssdk_cacheopts_check | 300 |
| 7 | `-` | 2 | 1 | request_content_type | 79520 |
| 8 | `-` | 2 | 1 | sdi_path_check | 321 |
| 9 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 6 | Call { dest: Operand(6), func: Operand(5), this: Operand(1), args: [Operand(0)] | 170 |
| 10 | `-` | 2 | 1 | — | 111 |
| 11 | `-` | 2 | 1 | str_to_u32_array | 1064 |
| 12 | `u16,u16,u16,u16,u16,u16` | 14 | 31 | New { dest: Operand(2), ctor: Operand(3), args: [Operand(5)] | 285 |
| 13 | `u16,u16,u16` | 8 | 11 | BinOp { dest: Operand(1), op: Mod, lhs: Operand(2), rhs: Operand(0) | 77 |
| 14 | `-` | 2 | 1 | Return | 432 |
| 15 | `u16,u24,u16,u16` | 11 | 46 | PropGet { dest: Operand(0), obj: Operand(2), key: Operand(3) | 114 |
| 16 | `-` | 2 | 1 | — | 127 |
| 17 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 8 | Call { dest: Operand(6), func: Operand(4), this: Operand(0), args: [Operand(5)] | 200 |
| 18 | `-` | 2 | 1 | load_empty_string | 37 |
| 19 | `u16,u16,u16,u16` | 10 | 12 | NewArray { dest: Operand(3), elements: [] | 235 |
| 20 | `-` | 2 | 1 | mssdk_cacheopts_check | 299 |
| 21 | `u24,u16,u16,u16,u16,u16,u24` | 18 | 22 | Call { dest: Operand(5), func: Operand(1), this: Operand(3), args: [Operand(4)] | 178 |
| 22 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 19 | ArrayPush { arr: Operand(3), val: Operand(5) | 276 |
| 23 | `u16,u16,u16,u16,u16,u16` | 14 | 182 | decode_dual_key | 271 |
| 24 | `-` | 2 | 1 | sample_and_send_event | 389 |
| 25 | `u16,u16,u16,u16,u16` | 12 | 47 | Move { dest: Operand(1), src: Operand(0) | 250 |
| 26 | `u16,u16,u24,u24,u16,u16` | 16 | 18 | BinOp { dest: Operand(0), op: Eq, lhs: Operand(1), rhs: Operand(5) | 156 |
| 27 | `-` | 2 | 1 | observer_subscribe | 2550 |
| 28 | `u16,u24,u16,u16` | 11 | 7 | BinOp { dest: Operand(3), op: Gt, lhs: Operand(0), rhs: Operand(2) | 108 |
| 29 | `u16,u16,u16,u16,u16` | 12 | 11 | Move { dest: Operand(1), src: Operand(4) | 128 |
| 30 | `-` | 2 | 1 | — | 330 |
| 31 | `-` | 2 | 1 | chacha_counter_inc | 112 |
| 32 | `u8,u16,u16,u16,u16` | 11 | 4 | LoadConst { dest: Operand(1), val: OperandIdx(0) | 263 |
| 33 | `-` | 2 | 1 | dispatch_event | 452 |
| 34 | `u16,u16,u16,u16,u16,u16` | 14 | 17 | Call { dest: Operand(4), func: Operand(5), this: Operand(2), args: [Operand(1), Operand(0), Operand(3)] | 138 |
| 35 | `u16,u16` | 6 | 5 | LoadConst { dest: Operand(0), val: Global("i") | 134 |
| 36 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 3 | ArrayPush { arr: Operand(0), val: Operand(6) | 270 |
| 37 | `u16,u16,u16,u16,u16,u16` | 14 | 27 | PropGet { dest: Operand(5), obj: Operand(1), key: Operand(2) | 148 |
| 38 | `-` | 2 | 1 | — | 1721 |
| 39 | `u16,u16,u16` | 8 | 8 | NewObject { dest: Operand(2) | 92 |
| 40 | `u16,u16,u16,u16,u16` | 12 | 30 | Call { dest: Operand(3), func: Operand(1), this: Operand(4), args: [Operand(0), Operand(2)] | 133 |
| 41 | `-` | 2 | 1 | config_exception_set | 138 |
| 42 | `-` | 2 | 1 | font_fingerprint | 1578 |
| 43 | `-` | 2 | 1 | md5_init | 15463 |
| 44 | `u16,u16,u16,u16,u16,u16` | 14 | 18 | PropGet { dest: Operand(4), obj: Operand(3), key: Operand(1) | 155 |
| 45 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 39 | member_assign | 239 |
| 46 | `u16,u16,u16` | 8 | 9 | BinOp { dest: Operand(2), op: Mul, lhs: Operand(0), rhs: Operand(1) | 84 |
| 47 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 5 | Call { dest: Operand(7), func: Operand(3), this: Operand(2), args: [Operand(1), Operand(4), Operand(5), Operand(0), Operand(6)] | 183 |
| 48 | `-` | 2 | 1 | — | 284 |
| 49 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 10 | decode_defprop | 503 |
| 50 | `-` | 2 | 1 | build_signed_payload | 242 |
| 51 | `-` | 2 | 1 | — | 902 |
| 52 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 60 | PropGet { dest: Operand(6), obj: Operand(0), key: Operand(5) | 169 |
| 53 | `-` | 2 | 1 | request_content_type | 956 |
| 54 | `-` | 2 | 1 | umd_export_byted_acrawler | 371 |
| 55 | `u16,u16,u16,u24,u24,u16` | 16 | 9 | Call { dest: Operand(1), func: Operand(2), this: Operand(0), args: [] | 159 |
| 56 | `u16,u16,u16` | 8 | 24 | PropGet { dest: Operand(0), obj: Operand(2), key: Operand(1) | 83 |
| 57 | `u16,u16,u16,u16,u16` | 12 | 11 | Move { dest: Operand(4), src: Operand(1) | 129 |
| 58 | `u16,u16,u16` | 8 | 1 | BinOp { dest: Operand(2), op: Lt, lhs: Operand(1), rhs: Operand(0) | 84 |
| 59 | `u16,u8,u16` | 7 | 11 | LoadConst { dest: Operand(0), val: Undef | 112 |
| 60 | `-` | 2 | 1 | — | 231 |
| 61 | `u16,u16,u16,u16` | 10 | 53 | NewArray { dest: Operand(0), elements: [] | 183 |
| 62 | `u16,u16,u16` | 8 | 33 | Call { dest: Operand(1), func: Operand(2), this: Operand(0), args: [] | 81 |
| 63 | `u16,u16,u16,u16,u16` | 12 | 2 | Call { dest: Operand(4), func: Operand(3), this: Operand(1), args: [Operand(2)] | 135 |
| 64 | `u16,u16,u16,u16,u16,u16` | 14 | 7 | BinOp { dest: Operand(0), op: Neq, lhs: Operand(1), rhs: Operand(2) | 210 |
| 65 | `-` | 2 | 1 | plugin_fingerprint | 394 |
| 66 | `u16,u16,u16,u8` | 9 | 10 | LoadConst { dest: Operand(0), val: OperandIdx(1) | 102 |
| 67 | `-` | 2 | 1 | xxtea_mix | 211 |
| 68 | `u16,u16,u24,u16` | 11 | 18 | BinOp { dest: Operand(1), op: Add, lhs: Operand(3), rhs: Operand(0) | 108 |
| 69 | `u16,u16,u16,u16,u16,u16` | 14 | 11 | PropGet { dest: Operand(4), obj: Operand(2), key: Operand(1) | 153 |
| 70 | `u16,u16,u16` | 8 | 25 | BinOp { dest: Operand(2), op: Sub, lhs: Operand(0), rhs: Operand(1) | 84 |
| 71 | `u16,u16,u16,u16,u16,u16` | 14 | 7 | PropGet { dest: Operand(4), obj: Operand(0), key: Operand(3) | 153 |
| 72 | `u16,u16,u16` | 8 | 5 | ArrayPush { arr: Operand(0), val: Operand(1) | 114 |
| 73 | `u16,u16,u16,u16` | 10 | 2 | CallMethod { dest: Operand(3), obj: Operand(1), method: "apply", args: [Operand(0), Operand(2)] | 108 |
| 74 | `-` | 2 | 1 | xex_signal | 398 |
| 75 | `u16,u16,u16,u16,u16,u16` | 14 | 21 | BinOp { dest: Operand(5), op: Add, lhs: Operand(0), rhs: Operand(4) | 209 |
| 76 | `u16,u16,u16` | 8 | 3 | BinOp { dest: Operand(0), op: Eq, lhs: Operand(1), rhs: Operand(2) | 92 |
| 77 | `u24,u16,u24,u16,u16,u16` | 16 | 25 | BinOp { dest: Operand(3), op: StrictNeq, lhs: Operand(4), rhs: Operand(1) | 157 |
| 78 | `u16,u16` | 6 | 8 | load_const_b | 68 |
| 79 | `-` | 2 | 1 | lzw_compress | 684 |
| 80 | `-` | 2 | 1 | — | 30 |
| 81 | `u16,u16,u16,u16,u16,u16,u16,u16,u16,u16,u16` | 24 | 1 | Call { dest: Operand(6), func: Operand(7), this: Operand(1), args: [Operand(9), Operand(3), Operand(5), Operand(4), Operand(8), Operand(10), Operand(0), Operand(2)] | 247 |
| 82 | `u16,u16,u24,u16,u16,u24` | 16 | 16 | BinOp { dest: Operand(3), op: Gt, lhs: Operand(4), rhs: Operand(0) | 155 |
| 83 | `u16,u16,u16` | 8 | 8 | build_regexp | 102 |
| 84 | `-` | 2 | 1 | assemble_slardar_config | 1323 |
| 85 | `-` | 2 | 1 | — | 157 |
| 86 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 27 | Call { dest: Operand(1), func: Operand(2), this: Operand(6), args: [Operand(0), Operand(3)] | 322 |
| 87 | `u16,u16,u16,u16,u16,u16` | 14 | 30 | ArrayPush { arr: Operand(2), val: Operand(5) | 232 |
| 88 | `u16,u16,u16,u16,u16,u16` | 14 | 31 | Call { dest: Operand(5), func: Operand(1), this: Operand(4), args: [] | 215 |
| 89 | `u16,u16,u16,u16` | 10 | 27 | Call { dest: Operand(1), func: Operand(2), this: Operand(0), args: [Operand(3)] | 114 |
| 90 | `-` | 2 | 1 | ringbuffer_create | 298 |
| 91 | `-` | 2 | 1 | ascii_check_or_utf8 | 899 |
| 92 | `u16,u16,u16,u16,u16` | 12 | 5 | BinOp { dest: Operand(3), op: StrictNeq, lhs: Operand(2), rhs: Operand(0) | 136 |
| 93 | `-` | 2 | 1 | — | 163 |
| 94 | `u16,u16,u16` | 8 | 3 | BinOp { dest: Operand(0), op: Neq, lhs: Operand(2), rhs: Operand(1) | 85 |
| 95 | `u16,u16,u16,u16,u16,u16` | 14 | 5 | PropGet { dest: Operand(0), obj: Operand(4), key: Operand(5) | 153 |
| 96 | `u24,u24,u16` | 10 | 405 | Noop | 85 |
| 97 | `-` | 2 | 1 | — | 478 |
| 98 | `u16,u16,u16,u16,u16` | 12 | 12 | ArrayPush { arr: Operand(4), val: Operand(2) | 162 |
| 99 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 6 | BinOp { dest: Operand(0), op: BitAnd, lhs: Operand(6), rhs: Operand(1) | 168 |
| 100 | `-` | 2 | 1 | http_post_retry | 918 |
| 101 | `u16,u16,u16` | 8 | 25 | define_property | 207 |
| 102 | `u16,u16,u16,u16,u16` | 12 | 1 | ArrayPush { arr: Operand(3), val: Operand(1) | 194 |
| 103 | `u16,u16,u16,u16,u16,u16` | 14 | 12 | PropGet { dest: Operand(4), obj: Operand(1), key: Operand(3) | 153 |
| 104 | `u16` | 4 | 1 | LoadConst { dest: Operand(0), val: Undef | 50 |
| 105 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 15 | PropGet { dest: Operand(1), obj: Operand(4), key: Operand(3) | 174 |
| 106 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 13 | Call { dest: Operand(5), func: Operand(1), this: Operand(6), args: [Operand(0)] | 177 |
| 107 | `u16,u16,u16,u16` | 10 | 3 | New { dest: Operand(3), ctor: Operand(0), args: [Operand(1), Operand(2)] | 108 |
| 108 | `-` | 2 | 1 | — | 349 |
| 109 | `u16,u16,u16,u16,u16` | 12 | 3 | New { dest: Operand(3), ctor: Operand(2), args: [] | 206 |
| 110 | `u16,u16,u16` | 8 | 23 | BinOp { dest: Operand(2), op: Add, lhs: Operand(1), rhs: Operand(0) | 84 |
| 111 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 141 | member_assign | 230 |
| 112 | `-` | 2 | 1 | iterable_to_array | 997 |
| 113 | `-` | 2 | 1 | webrtc_check | 1919 |
| 114 | `u16,u16,u16,u16,u16,u16` | 14 | 15 | BinOp { dest: Operand(0), op: Eq, lhs: Operand(4), rhs: Operand(3) | 210 |
| 115 | `-` | 2 | 1 | — | 132 |
| 116 | `-` | 2 | 1 | — | 99 |
| 117 | `-` | 2 | 1 | — | 363 |
| 118 | `-` | 2 | 1 | cookie_extract_actestid | 249 |
| 119 | `u16,u16,u16,u16,u16` | 12 | 5 | define_property | 376 |
| 120 | `u16,u16` | 6 | 1 | UnaryOp { dest: Operand(1), op: BitNot, arg: Operand(0) | 65 |
| 121 | `u16,u16,u24,u16,u24,u16` | 16 | 15 | BinOp { dest: Operand(0), op: Gte, lhs: Operand(3), rhs: Operand(1) | 156 |
| 122 | `u16,u16,u16` | 8 | 13 | New { dest: Operand(2), ctor: Operand(0), args: [Operand(1)] | 89 |
| 123 | `u24,u16,u16` | 9 | 203 | Move { dest: Operand(1), src: Operand(2) | 81 |
| 124 | `u16,u16,u16,u16,u16` | 12 | 7 | Move { dest: Operand(4), src: Operand(3) | 127 |
| 125 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 72 | Call { dest: Operand(2), func: Operand(5), this: Operand(6), args: [Operand(0)] | 232 |
| 126 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 78 | Call { dest: Operand(5), func: Operand(1), this: Operand(4), args: [Operand(0)] | 241 |
| 127 | `-` | 2 | 1 | typeof_object_deep | 542 |
| 128 | `u16,u16,u16,u24` | 11 | 70 | LoadOperand { dest: Operand(2), operand_idx: 3 | 131 |
| 129 | `u16,u16,u16,u16,u16,u16` | 14 | 34 | decode_defprop | 334 |
| 130 | `u16,u16,u16,u16,u16,u16` | 14 | 340 | throw_reference_error | 346 |
| 131 | `-` | 2 | 1 | window_prop_detect | 195 |
| 132 | `-` | 2 | 1 | passive_listener_check | 231 |
| 133 | `u16,u24,u16,u16,u8,u16` | 14 | 24 | CreateClosure { dest: Operand(0), entry_operand: 1, heap_boundary_operand: 5 | 240 |
| 134 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 8 | Call { dest: Operand(5), func: Operand(3), this: Operand(2), args: [Operand(0)] | 179 |
| 135 | `u16` | 4 | 68 | catch_pop | 81 |
| 136 | `u16,u16,u16,u16,u16,u16` | 14 | 7 | BinOp { dest: Operand(3), op: StrictNeq, lhs: Operand(5), rhs: Operand(1) | 211 |
| 137 | `-` | 2 | 1 | strdata_generate | 674 |
| 138 | `u16,u16,u16` | 8 | 1 | BinOp { dest: Operand(2), op: Gt, lhs: Operand(0), rhs: Operand(1) | 84 |
| 139 | `u16,u16,u16,u16,u16,u16` | 14 | 325 | PropGet { dest: Operand(4), obj: Operand(3), key: Operand(1) | 217 |
| 140 | `-` | 2 | 1 | readystate_complete_dispatch | 133 |
| 141 | `u16,u16,u16` | 8 | 9 | BinOp { dest: Operand(2), op: BitXor, lhs: Operand(1), rhs: Operand(0) | 84 |
| 142 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 7 | member_assign | 310 |
| 143 | `u16,u16,u16,u16,u16` | 12 | 13 | PropGet { dest: Operand(3), obj: Operand(0), key: Operand(2) | 134 |
| 144 | `-` | 2 | 1 | — | 297 |
| 145 | `u24,u16,u16,u16,u16,u24` | 16 | 39 | CreateClosure { dest: Operand(1), entry_operand: 0, heap_boundary_operand: 4 | 248 |
| 146 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 6 | Call { dest: Operand(5), func: Operand(7), this: Operand(6), args: [Operand(0), Operand(2)] | 324 |
| 147 | `u16,u16,u16,u16,u16` | 12 | 44 | Move { dest: Operand(1), src: Operand(0) | 269 |
| 148 | `u16,u16,u16` | 8 | 6 | BinOp { dest: Operand(1), op: Lte, lhs: Operand(0), rhs: Operand(2) | 92 |
| 149 | `-` | 2 | 1 | — | 355 |
| 150 | `u16,u16` | 6 | 35 | LoadConst { dest: Operand(1), val: Undef | 97 |
| 151 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 3 | define_property | 545 |
| 152 | `u16,u16,u16,u16,u16` | 12 | 18 | Move { dest: Operand(3), src: Operand(0) | 134 |
| 153 | `u16,u8,u16` | 7 | 16 | parent_scope_access | 121 |
| 154 | `-` | 2 | 1 | array_slice_copy | 198 |
| 155 | `u16,u16,u16` | 8 | 1 | BinOp { dest: Operand(2), op: StrictEq, lhs: Operand(0), rhs: Operand(1) | 86 |
| 156 | `u16,u8,u24,u16,u16` | 12 | 26 | LoadConst { dest: Operand(0), val: OperandIdx(1) | 175 |
| 157 | `-` | 2 | 1 | — | 266 |
| 158 | `u16,u16,u16,u16,u16,u16` | 14 | 8 | BinOp { dest: Operand(1), op: Add, lhs: Operand(2), rhs: Operand(3) | 154 |
| 159 | `u16,u16,u16,u16,u16,u16` | 14 | 6 | BinOp { dest: Operand(5), op: Sub, lhs: Operand(1), rhs: Operand(0) | 146 |
| 160 | `u24` | 5 | 37 | frame_pop_jump | 68 |
| 161 | `-` | 2 | 1 | check_istrusted | 139 |
| 162 | `u16,u24,u16,u16` | 11 | 15 | Call { dest: Operand(2), func: Operand(3), this: Operand(0), args: [] | 105 |
| 163 | `u16` | 4 | 19 | NewArray { dest: Operand(0), elements: [] | 40 |
| 164 | `-` | 2 | 1 | — | 137 |
| 165 | `u16,u16,u16,u16,u16` | 12 | 7 | BinOp { dest: Operand(0), op: BitXor, lhs: Operand(3), rhs: Operand(1) | 134 |
| 166 | `u16,u16,u16,u16` | 10 | 11 | PropGet { dest: Operand(3), obj: Operand(2), key: Operand(1) | 111 |
| 167 | `u16,u16,u16,u16,u16,u16,u16,u16,u16,u16` | 22 | 13 | decode_defprop | 672 |
| 168 | `u16,u16,u16,u16,u8` | 11 | 26 | Move { dest: Operand(1), src: Operand(2) | 164 |
| 169 | `u16,u16,u24,u16` | 11 | 16 | BinOp { dest: Operand(1), op: Gte, lhs: Operand(3), rhs: Operand(0) | 109 |
| 170 | `u16,u16,u16,u16,u16,u16` | 14 | 43 | PropGet { dest: Operand(1), obj: Operand(5), key: Operand(2) | 145 |
| 171 | `u24,u16,u16,u24,u16,u16` | 16 | 42 | PropGet { dest: Operand(5), obj: Operand(1), key: Operand(2) | 147 |
| 172 | `u16,u16,u16,u16,u16,u16` | 14 | 11 | BinOp { dest: Operand(0), op: Add, lhs: Operand(4), rhs: Operand(1) | 154 |
| 173 | `-` | 2 | 1 | dispatch_event | 155 |
| 174 | `u16,u16,u16,u16,u16` | 12 | 15 | Move { dest: Operand(3), src: Operand(4) | 122 |
| 175 | `u24,u16,u16,u16,u16` | 13 | 6 | CreateClosure { dest: Operand(2), entry_operand: 0, heap_boundary_operand: 1 | 181 |
| 176 | `u16,u16` | 6 | 7 | — | 51 |
| 177 | `-` | 2 | 1 | localstorage_get | 639 |
| 178 | `u16,u16,u16,u16,u16,u16,u16,u16,u16` | 20 | 11 | Call { dest: Operand(7), func: Operand(0), this: Operand(4), args: [Operand(8), Operand(3), Operand(2)] | 270 |
| 179 | `u16,u16,u16` | 8 | 11 | BinOp { dest: Operand(2), op: Div, lhs: Operand(0), rhs: Operand(1) | 84 |
| 180 | `u16,u8,u16,u16,u8` | 10 | 44 | LoadOperand { dest: Operand(3), operand_idx: 4 | 153 |
| 181 | `-` | 2 | 1 | slardar_init_call | 799 |
| 182 | `u16,u16,u16,u16,u24` | 13 | 38 | Call { dest: Operand(1), func: Operand(3), this: Operand(0), args: [Operand(2)] | 138 |
| 183 | `-` | 2 | 1 | u32_mask | 80 |
| 184 | `u16,u16,u24` | 9 | 10 | CreateClosure { dest: Operand(0), entry_operand: 2, heap_boundary_operand: 1 | 138 |
| 185 | `u16,u16,u16,u16,u16,u16` | 14 | 10 | Call { dest: Operand(4), func: Operand(1), this: Operand(2), args: [] | 162 |
| 186 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 39 | Call { dest: Operand(3), func: Operand(0), this: Operand(5), args: [Operand(2), Operand(6)] | 260 |
| 187 | `u16,u8,u8,u16` | 8 | 301 | LoadConst { dest: Operand(3), val: OperandIdx(1) | 95 |
| 188 | `u16,u16,u16,u16,u16,u16` | 14 | 16 | BinOp { dest: Operand(4), op: StrictEq, lhs: Operand(5), rhs: Operand(0) | 211 |
| 189 | `-` | 2 | 1 | classify_value_type | 404 |
| 190 | `-` | 2 | 1 | — | 545 |
| 191 | `-` | 2 | 1 | iterable_to_array | 519 |
| 192 | `u16,u16,u16,u16,u16,u16` | 14 | 834 | PropGet { dest: Operand(2), obj: Operand(4), key: Operand(5) | 208 |
| 193 | `u16,u16,u16,u16,u16,u16` | 14 | 6 | BinOp { dest: Operand(5), op: Add, lhs: Operand(1), rhs: Operand(2) | 282 |
| 194 | `-` | 2 | 1 | regenerator_runtime_init | 10009 |
| 195 | `u16,u16,u16,u16` | 10 | 7 | Call { dest: Operand(2), func: Operand(3), this: Operand(1), args: [Operand(0)] | 116 |
| 196 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 32 | Call { dest: Operand(6), func: Operand(1), this: Operand(5), args: [Operand(0), Operand(3)] | 169 |
| 197 | `u16,u16,u16,u16` | 10 | 11 | NewObject { dest: Operand(2) | 254 |
| 198 | `u16,u16,u16,u16,u16` | 12 | 9 | NewArray { dest: Operand(2), elements: [] | 180 |
| 199 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 25 | Call { dest: Operand(6), func: Operand(7), this: Operand(4), args: [Operand(2), Operand(0), Operand(5)] | 181 |
| 200 | `-` | 2 | 1 | build_querystring | 308 |
| 201 | `-` | 2 | 1 | iterable_to_array | 1170 |
| 202 | `u16,u24,u16` | 9 | 15 | UnaryOp { dest: Operand(0), op: Neg, arg: Operand(2) | 89 |
| 203 | `u16,u16,u16,u16,u16,u16` | 14 | 5 | decode_key | 220 |
| 204 | `u16,u16,u16,u16,u16` | 12 | 168 | Move { dest: Operand(1), src: Operand(4) | 189 |
| 205 | `-` | 2 | 2 | frame_pop | 35 |
| 206 | `-` | 2 | 1 | strip_bsid_from_query | 521 |
| 207 | `u16,u16,u8` | 7 | 10 | LoadConst { dest: Operand(1), val: Undef | 103 |
| 208 | `-` | 2 | 1 | — | 339 |
| 209 | `u16,u16,u16` | 8 | 20 | BinOp { dest: Operand(2), op: BitAnd, lhs: Operand(0), rhs: Operand(1) | 84 |
| 210 | `u16,u8` | 5 | 21 | PropGet { dest: Operand(0), obj: Fixed(6), key: Operand(1) | 74 |
| 211 | `u16,u16,u16,u16,u16` | 12 | 25 | Move { dest: Operand(4), src: Operand(3) | 129 |
| 212 | `u16,u16,u16,u24` | 11 | 17 | BinOp { dest: Operand(2), op: BitOr, lhs: Operand(1), rhs: Operand(0) | 115 |
| 213 | `u16,u16,u16,u16,u16,u16` | 14 | 9 | ArrayPush { arr: Operand(3), val: Operand(4) | 241 |
| 214 | `-` | 2 | 1 | — | 143 |
| 215 | `u16,u16,u16,u16,u16,u16,u16,u16,u16,u16` | 22 | 7 | Call { dest: Operand(8), func: Operand(2), this: Operand(9), args: [Operand(7), Operand(1), Operand(3), Operand(0)] | 298 |
| 216 | `-` | 2 | 1 | djb2_hash | 408 |
| 217 | `-` | 2 | 1 | — | 315 |
| 218 | `u16` | 4 | 27 | NewObject { dest: Operand(0) | 40 |
| 219 | `-` | 2 | 2 | control_flow_dispatcher | 400 |
| 220 | `-` | 2 | 1 | — | 174 |
| 221 | `u16,u16,u16,u16,u16` | 12 | 13 | Move { dest: Operand(4), src: Operand(1) | 126 |
| 222 | `u16,u16,u24` | 9 | 11 | UnaryOp { dest: Operand(1), op: Not, arg: Operand(0) | 96 |
| 223 | `u16,u16` | 6 | 13 | NewObject { dest: Operand(1) | 77 |
| 224 | `u16,u16,u16,u16,u16,u16` | 14 | 128 | PropGet { dest: Operand(0), obj: Operand(1), key: Operand(3) | 288 |
| 225 | `-` | 2 | 1 | — | 180 |
| 226 | `-` | 2 | 1 | clear_return | 44 |
| 227 | `u16,u16,u16,u16,u16,u16` | 14 | 10 | BinOp { dest: Operand(5), op: Mul, lhs: Operand(2), rhs: Operand(3) | 282 |
| 228 | `u8,u8,u16,u16,u16,u16` | 12 | 196 | parent_scope_dual_access | 214 |
| 229 | `-` | 2 | 1 | clear_return | 44 |
| 230 | `u16,u16,u16,u16,u16,u16,u16,u16,u16` | 20 | 6 | PropGet { dest: Operand(7), obj: Operand(2), key: Operand(3) | 214 |
| 231 | `u16,u16,u16,u16` | 10 | 40 | load_const_b_dual | 108 |
| 232 | `u16,u16,u16,u16` | 10 | 83 | NewObject { dest: Operand(1) | 183 |
| 233 | `u16,u16,u16` | 8 | 9 | BinOp { dest: Operand(0), op: In, lhs: Operand(2), rhs: Operand(1) | 85 |
| 234 | `-` | 2 | 1 | — | 441 |
| 235 | `u16,u16,u16,u16` | 10 | 18 | member_assign | 105 |
| 236 | `u16,u16,u16,u16,u16,u16` | 14 | 18 | Move { dest: Operand(1), src: Operand(3) | 155 |
| 237 | `u16,u16,u16,u16,u16` | 12 | 23 | PropGet { dest: Operand(2), obj: Operand(4), key: Operand(1) | 129 |
| 238 | `-` | 2 | 1 | — | 80 |
| 239 | `u16,u16,u16,u16` | 10 | 8 | LoadConst { dest: Operand(3), val: OperandIdx(2) | 95 |
| 240 | `u16,u16` | 6 | 4 | UnaryOp { dest: Operand(1), op: Not, arg: Operand(0) | 65 |
| 241 | `u16,u16,u24` | 9 | 51 | UnaryOp { dest: Operand(1), op: Pos, arg: Operand(0) | 95 |
| 242 | `-` | 2 | 1 | djb2_hash | 158 |
| 243 | `u16,u16,u8,u8,u16` | 10 | 17 | PropGet { dest: Operand(0), obj: Fixed(6), key: Operand(3) | 176 |
| 244 | `-` | 2 | 1 | dispatch_event | 383 |
| 245 | `-` | 2 | 1 | — | 460 |
| 246 | `u24,u16,u16,u24,u16` | 14 | 31 | UnaryOp { dest: Operand(2), op: Not, arg: Operand(4) | 129 |
| 247 | `u16,u16,u16,u16,u16` | 12 | 5 | BinOp { dest: Operand(0), op: StrictEq, lhs: Operand(3), rhs: Operand(1) | 136 |
| 248 | `u16,u16,u16,u16` | 10 | 13 | NewArray { dest: Operand(1), elements: [] | 142 |
| 249 | `-` | 2 | 1 | — | 279 |
| 250 | `-` | 2 | 1 | webgl_getparameter | 2419 |
| 251 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 16 | Call { dest: Operand(1), func: Operand(5), this: Operand(0), args: [Operand(7), Operand(3)] | 251 |
| 252 | `u16,u16,u8,u16,u16,u16` | 13 | 23 | parent_scope_access | 248 |
| 253 | `u16,u16,u16,u24,u24` | 14 | 91 | Move { dest: Operand(2), src: Operand(1) | 135 |
| 254 | `u16,u16,u16` | 8 | 1 | BinOp { dest: Operand(1), op: Gte, lhs: Operand(2), rhs: Operand(0) | 78 |
| 255 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 3 | Move { dest: Operand(2), src: Operand(0) | 176 |
| 256 | `u16,u8,u24,u16` | 10 | 5 | parent_scope_access | 145 |
| 257 | `u16,u16` | 6 | 9 | UnaryOp { dest: Operand(1), op: Pos, arg: Operand(0) | 64 |
| 258 | `-` | 2 | 1 | js_typeof_tag | 595 |
| 259 | `u16,u24,u16,u16,u24,u16` | 16 | 16 | BinOp { dest: Operand(2), op: Lt, lhs: Operand(5), rhs: Operand(3) | 148 |
| 260 | `u16,u16,u16` | 8 | 11 | BinOp { dest: Operand(1), op: Shr, lhs: Operand(2), rhs: Operand(0) | 78 |
| 261 | `u16,u16,u24,u24,u16,u16` | 16 | 10 | BinOp { dest: Operand(5), op: Neq, lhs: Operand(4), rhs: Operand(0) | 149 |
| 262 | `-` | 2 | 1 | u32_rotate_left | 102 |
| 263 | `-` | 2 | 1 | is_region_host | 128 |
| 264 | `u16,u16,u16,u16,u16,u16` | 14 | 7 | BinOp { dest: Operand(4), op: BitAnd, lhs: Operand(2), rhs: Operand(5) | 154 |
| 265 | `u16,u16,u16,u16,u16,u16,u16,u16,u16` | 20 | 22 | Call { dest: Operand(8), func: Operand(4), this: Operand(3), args: [Operand(6)] | 462 |
| 266 | `-` | 2 | 1 | storage_set_tri | 456 |
| 267 | `u16,u8` | 5 | 17 | LoadOperand { dest: Operand(0), operand_idx: 1 | 42 |
| 268 | `-` | 2 | 1 | plugin_list_collect | 644 |
| 269 | `u16` | 4 | 12 | throw_slot | 42 |
| 270 | `u16,u16,u16,u16,u16` | 12 | 16 | PropGet { dest: Operand(0), obj: Operand(4), key: Operand(2) | 131 |
| 271 | `u16,u16` | 6 | 10 | UnaryOp { dest: Operand(0), op: Neg, arg: Operand(1) | 49 |
| 272 | `u16,u16,u24,u16` | 11 | 4 | BinOp { dest: Operand(0), op: Lt, lhs: Operand(3), rhs: Operand(1) | 108 |
| 273 | `u16` | 4 | 1 | — | 94 |
| 274 | `u16,u16,u16,u16,u16,u24` | 15 | 16 | Call { dest: Operand(2), func: Operand(1), this: Operand(4), args: [Operand(0), Operand(3)] | 157 |
| 275 | `u16,u16,u24,u16,u16,u24` | 16 | 26 | BinOp { dest: Operand(0), op: StrictEq, lhs: Operand(4), rhs: Operand(1) | 157 |
| 276 | `u16,u16,u16` | 8 | 4 | BinOp { dest: Operand(1), op: InstanceOf, lhs: Operand(0), rhs: Operand(2) | 100 |
| 277 | `u24,u16` | 7 | 7 | LoadConst { dest: Operand(1), val: OperandIdx(0) | 58 |
| 278 | `u16,u16` | 6 | 4 | New { dest: Operand(1), ctor: Operand(0), args: [] | 72 |
| 279 | `u24,u16,u16,u16` | 11 | 13 | BinOp { dest: Operand(3), op: StrictEq, lhs: Operand(1), rhs: Operand(2) | 110 |
| 280 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 7 | Call { dest: Operand(1), func: Operand(0), this: Operand(4), args: [Operand(6)] | 177 |
| 281 | `u16,u16,u16,u16` | 10 | 7 | ArrayPush { arr: Operand(0), val: Operand(2) | 152 |
| 282 | `u16,u16,u16,u16,u16` | 12 | 8 | Move { dest: Operand(0), src: Operand(1) | 260 |
| 283 | `u16,u16,u16,u24` | 11 | 13 | BinOp { dest: Operand(1), op: StrictNeq, lhs: Operand(2), rhs: Operand(0) | 117 |
| 284 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 8 | Call { dest: Operand(5), func: Operand(3), this: Operand(1), args: [Operand(6), Operand(2), Operand(4), Operand(0)] | 171 |
| 285 | `u16,u16,u16,u16,u16` | 12 | 7 | Call { dest: Operand(0), func: Operand(1), this: Operand(4), args: [] | 138 |
| 286 | `u16,u16,u16,u16` | 10 | 10 | ArrayPush { arr: Operand(2), val: Operand(3) | 119 |
| 287 | `u16,u16` | 6 | 2 | UnaryOp { dest: Operand(1), op: Pos, arg: Operand(0) | 65 |
| 288 | `u16,u16` | 6 | 3 | post_decrement_inline | 133 |
| 289 | `-` | 2 | 1 | — | 483 |
| 290 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 16 | PropGet { dest: Operand(4), obj: Operand(2), key: Operand(0) | 174 |
| 291 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 17 | Call { dest: Operand(1), func: Operand(6), this: Operand(4), args: [Operand(2)] | 171 |
| 292 | `u16,u16` | 6 | 10 | ArrayPush { arr: Operand(1), val: Operand(0) | 69 |
| 293 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 2 | decode_defprop | 494 |
| 294 | `u16,u16` | 6 | 7 | LoadConst { dest: Operand(1), val: OperandIdx(0) | 58 |
| 295 | `u16,u16,u16` | 8 | 5 | decode_key | 146 |
| 296 | `-` | 2 | 1 | loader_bundle_url_validate | 33817 |
| 297 | `-` | 2 | 1 | localstorage_set | 185 |
| 298 | `u16,u16,u16,u16,u16` | 12 | 15 | ArrayPush { arr: Operand(4), val: Operand(0) | 267 |
| 299 | `u16,u16,u16,u16,u16` | 12 | 12 | New { dest: Operand(4), ctor: Operand(2), args: [] | 268 |
| 300 | `u16,u16,u16` | 8 | 9 | BinOp { dest: Operand(1), op: Shl, lhs: Operand(2), rhs: Operand(0) | 78 |
| 301 | `u16,u16,u16,u16` | 10 | 16 | NewArray { dest: Operand(0), elements: [] | 254 |
| 302 | `-` | 2 | 1 | str_to_uint32_array_xxtea | 270 |
| 303 | `-` | 2 | 1 | — | 600 |
| 304 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 6 | BinOp { dest: Operand(6), op: Add, lhs: Operand(1), rhs: Operand(4) | 170 |
| 305 | `u16,u16,u16` | 8 | 17 | throw_reference_error | 217 |
| 306 | `u16,u16,u16,u16,u16` | 12 | 13 | ArrayPush { arr: Operand(0), val: Operand(1) | 203 |
| 307 | `u16,u16,u16,u16,u16` | 12 | 23 | BinOp { dest: Operand(0), op: BitOr, lhs: Operand(4), rhs: Operand(2) | 127 |
| 308 | `u16,u8,u16,u16` | 9 | 11 | LoadConst { dest: Operand(3), val: OperandIdx(1) | 95 |
| 309 | `u8,u16,u16,u8` | 8 | 63 | PropGet { dest: Operand(1), obj: Fixed(6), key: Operand(3) | 120 |
| 310 | `-` | 2 | 1 | mssdk_cacheopts_check | 517 |
| 311 | `u16,u16,u16` | 8 | 19 | ArrayPush { arr: Operand(0), val: Operand(1) | 104 |
| 312 | `u16,u16,u16,u16,u16,u16` | 14 | 108 | decode_defprop | 325 |
| 313 | `u16,u16,u16,u16` | 10 | 2 | Move { dest: Operand(1), src: Operand(3) | 110 |
| 314 | `-` | 2 | 1 | — | 330 |
| 315 | `u16,u16,u16,u16,u16,u16` | 14 | 4 | PropGet { dest: Operand(4), obj: Operand(0), key: Operand(2) | 155 |
| 316 | `u16,u16,u16,u16,u16,u16,u16,u16,u16` | 20 | 10 | Call { dest: Operand(2), func: Operand(1), this: Operand(8), args: [Operand(5), Operand(6), Operand(4)] | 279 |
| 317 | `u16,u16,u16,u16,u16,u16` | 14 | 21 | BinOp { dest: Operand(1), op: Add, lhs: Operand(2), rhs: Operand(0) | 218 |
| 318 | `u16,u8,u16,u16,u16,u16` | 13 | 7 | parent_scope_access | 319 |
| 319 | `-` | 2 | 1 | import_default | 153 |
| 320 | `u16,u16,u16,u16,u16,u16` | 14 | 37 | Call { dest: Operand(5), func: Operand(4), this: Operand(0), args: [Operand(3)] | 150 |
| 321 | `u16,u16,u16,u16,u16,u16` | 14 | 3 | New { dest: Operand(3), ctor: Operand(5), args: [Operand(0)] | 214 |
| 322 | `-` | 2 | 1 | chacha20_quarter_round | 445 |
| 323 | `u16,u16` | 6 | 227 | Move { dest: Operand(0), src: Operand(1) | 48 |
| 324 | `u16,u16,u16,u16,u16,u16,u16,u16,u16,u16` | 22 | 7 | PropGet { dest: Operand(4), obj: Operand(5), key: Operand(0) | 233 |
| 325 | `-` | 2 | 1 | — | 222 |
| 326 | `-` | 2 | 1 | — | 406 |
| 327 | `u16,u16,u16,u16,u16` | 12 | 15 | BinOp { dest: Operand(2), op: Add, lhs: Operand(3), rhs: Operand(1) | 134 |
| 328 | `u16,u16,u16,u16,u16,u16` | 14 | 11 | BinOp { dest: Operand(2), op: Shl, lhs: Operand(1), rhs: Operand(4) | 155 |
| 329 | `u16,u16,u16,u16,u16,u16,u16,u16,u16,u16` | 22 | 5 | Call { dest: Operand(6), func: Operand(5), this: Operand(7), args: [Operand(1), Operand(9), Operand(3), Operand(0)] | 289 |
| 330 | `u16,u16,u8,u16` | 9 | 7 | NewObject { dest: Operand(0) | 149 |
| 331 | `u16,u16,u16,u16,u16` | 12 | 6 | decode_key | 201 |
| 332 | `u16,u16,u16,u16,u16,u16` | 14 | 8 | PropGet { dest: Operand(4), obj: Operand(0), key: Operand(1) | 208 |
| 333 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 55 | ArrayPush { arr: Operand(1), val: Operand(6) | 279 |
| 334 | `u16,u16,u16,u16,u16` | 12 | 10 | BinOp { dest: Operand(4), op: BitAnd, lhs: Operand(2), rhs: Operand(1) | 127 |
| 335 | `u16,u16,u16` | 8 | 2 | DeleteProp { dest: Operand(1), obj: Operand(0), key: Operand(2) | 97 |
| 336 | `-` | 2 | 1 | — | 490 |
| 337 | `-` | 2 | 1 | localstorage_get | 212 |
| 338 | `u16,u16,u16,u16,u16` | 12 | 1 | New { dest: Operand(2), ctor: Operand(3), args: [Operand(1)] | 139 |
| 339 | `u16,u16,u16,u16` | 10 | 155 | Move { dest: Operand(0), src: Operand(1) | 114 |
| 340 | `u16,u16,u16,u16,u16,u16` | 14 | 3 | New { dest: Operand(4), ctor: Operand(1), args: [Operand(2)] | 223 |
| 341 | `-` | 2 | 1 | import_interop | 671 |
| 342 | `u16,u16,u16,u16,u16,u16` | 14 | 37 | PropGet { dest: Operand(3), obj: Operand(1), key: Operand(5) | 157 |
| 343 | `u8,u16,u16,u16,u16` | 11 | 5 | LoadConst { dest: Operand(1), val: OperandIdx(0) | 192 |
| 344 | `u16,u16,u16,u16,u16,u16` | 14 | 32 | PropGet { dest: Operand(4), obj: Operand(0), key: Operand(1) | 153 |
| 345 | `u16,u16,u16` | 8 | 2 | PropGet { dest: Operand(0), obj: Operand(2), key: Operand(1) | 83 |
| 346 | `u16,u16,u16` | 8 | 1 | BinOp { dest: Operand(1), op: StrictNeq, lhs: Operand(0), rhs: Operand(2) | 93 |
| 347 | `-` | 2 | 1 | path_enabled_check | 214 |
| 348 | `u16,u16` | 6 | 9 | Move { dest: Operand(0), src: Operand(1) | 64 |
| 349 | `u16,u8,u16,u8` | 8 | 70 | PropGet { dest: Operand(2), obj: Fixed(6), key: Operand(1) | 111 |
| 350 | `-` | 2 | 1 | clear_return | 44 |
| 351 | `-` | 2 | 1 | — | 232 |
| 352 | `u16,u16,u16,u16,u16,u16` | 14 | 3 | PropGet { dest: Operand(0), obj: Operand(5), key: Operand(3) | 146 |
| 353 | `u16,u16,u16,u16,u16,u16` | 14 | 14 | throw_reference_error | 405 |
| 354 | `u16,u16,u16,u16,u16,u16,u16,u16` | 18 | 25 | PropGet { dest: Operand(2), obj: Operand(5), key: Operand(0) | 195 |
| 355 | `u16,u16,u16` | 8 | 9 | BinOp { dest: Operand(2), op: BitOr, lhs: Operand(1), rhs: Operand(0) | 84 |
| 356 | `u24,u16,u16,u16,u16` | 13 | 25 | member_assign_jump | 121 |
| 357 | `u16,u16,u16,u16,u16` | 12 | 8 | Move { dest: Operand(4), src: Operand(0) | 127 |
| 358 | `u16,u16,u16,u16,u16,u16,u16` | 16 | 59 | Call { dest: Operand(4), func: Operand(2), this: Operand(0), args: [Operand(1)] | 303 |
| 359 | `u16,u16,u16,u16,u16` | 12 | 143 | Move { dest: Operand(3), src: Operand(4) | 184 |
| 360 | `u16,u16,u16,u16,u16,u16,u16,u16,u16,u16` | 22 | 4 | Call { dest: Operand(8), func: Operand(2), this: Operand(3), args: [Operand(4), Operand(1), Operand(6), Operand(7), Operand(0), Operand(5), Operand(9)] | 228 |
| 361 | `u16,u16,u16,u16,u16,u16,u16,u16,u16` | 20 | 11 | Call { dest: Operand(7), func: Operand(3), this: Operand(0), args: [Operand(8)] | 219 |
| 362 | `u16,u16,u16,u16,u16` | 12 | 37 | PropGet { dest: Operand(1), obj: Operand(0), key: Operand(2) | 133 |
| 363 | `u24` | 5 | 471 | jump_abs | 52 |
| 364 | `-` | 2 | 1 | uint32_array_to_str | 1011 |
| 365 | `u16,u16,u16` | 8 | 19 | BinOp { dest: Operand(0), op: Ushr, lhs: Operand(1), rhs: Operand(2) | 93 |
| 366 | `u16,u16,u16,u16,u16,u16,u16,u16,u16,u16` | 22 | 14 | decode_defprop | 663 |
| 367 | `u16,u16,u16,u16,u16,u16` | 14 | 9 | Move { dest: Operand(4), src: Operand(5) | 143 |
| 368 | `-` | 2 | 1 | — | 930 |
| 369 | `u16,u16,u16,u16,u16` | 12 | 16 | Move { dest: Operand(4), src: Operand(1) | 127 |

---

**Analysis by [Switch3301](https://github.com/Switch3301)** · [Telegram](https://t.me/switch3301) ·
Available for reverse engineering, signing and anti-bot work.
