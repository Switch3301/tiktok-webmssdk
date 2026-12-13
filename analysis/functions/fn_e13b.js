function fn_e13b() {
    /*e13b*/ r10 = ARGS[0];
    /*e13b*/ r11 = ARGS[1];
    /*e143*/ r12 = ARGS[2];
    /*e148*/ r67 = 1000;
    /*e148*/ r68 = 5000;
    /*e152*/ r69 = 0;
    /*e152*/ r70 = 1;
    /*e15a*/ r71 = fn_e720/*heap=8*/;
    /*e15a*/ r72 = fn_e726/*heap=24*/;
    /*e16a*/ r73 = fn_e8b0/*heap=62*/;
    /*e16a*/ r74 = fn_ea43/*heap=11*/;
    /*e17a*/ r75 = fn_ea57/*heap=47*/;
    /*e17a*/ r76 = fn_ec98/*heap=40*/;
    /*e18a*/ vm_parent_scope_dual_access(1, 1, 1104, 122, 1082, 121);
    /*e196*/ vm_parent_scope_dual_access(1, 1, 936, 124, 1083, 123);
    /*e1a2*/ vm_parent_scope_dual_access(1, 1, 1095, 126, 985, 125);
    /*e1ae*/ vm_parent_scope_dual_access(1, 1, 1096, 128, 1086, 127);
    /*e1ba*/ vm_parent_scope_dual_access(1, 1, 1099, 130, 1105, 129);
    /*e1c6*/ vm_parent_scope_dual_access(1, 1, 1107, 132, 1108, 131);
    /*e1d2*/ vm_parent_scope_dual_access(1, 1, 1109, 134, 1110, 133);
    /*e1de*/ vm_parent_scope_dual_access(1, 1, 1100, 136, 1060, 135);
    /*e1ea*/ r37 = "performance";
    /*e1ea*/ r41 = "now";
    /*e1ea*/ vm_throw_reference_error(344, 1, 153, 41, 3, 37);
    /*e1f8*/ r37 = "performance";
    /*e1f8*/ r7 = r37[r41];
    /*e206*/ r42 = "";
    /*e206*/ r14 = r7.call(r37, );
    /*e214*/ r15 = r121(r42);

L_e226: ;
    /*e226*/ r43 = "encodedUbcode";
    /*e226*/ r16 = r122[r43];
    /*e234*/ r44 = "encodedEnvcode";
    /*e234*/ r17 = r123[r44];
    /*e242*/ r38 = "Math";
    /*e242*/ r45 = "floor";
    /*e242*/ vm_throw_reference_error(31, 1, 34, 45, 1, 38);
    /*e250*/ r39 = "Date";
    /*e250*/ r7 = r38[r45];
    /*e25e*/ r46 = "getTime";
    /*e25e*/ r9 = new r39();
    /*e26a*/ r8 = r9[r46].call(r9, );
    /*e280*/ r38 = "Math";
    /*e280*/ r18 = r7.call(r38, r8 / r67);
    /*e29e*/ r19 = r124("" + r18);
    /*e2ae*/ r47 = "perf";
    /*e2ba*/ r8 = r125(r126[r47]);
    /*e2ca*/ r48 = "data";
    /*e2e6*/ r20 = r124("" + r8[r48]);
    /*e2f6*/ r41 = "now";
    /*e304*/ r37 = "performance";
    /*e304*/ r7 = "performance"[r41].call(r37, );
    /*e312*/ r21 = r7 - r14;
    /*e31a*/ r42 = "";
    /*e31a*/ r7 = r42;
    /*e326*/ r8 = r21 > r68;
    /*e33c*/ r80 = 58198;
    /*e347*/ r15 = r121(r11);
    /*e351*/ goto_L_e226();
    /*e356*/ vm_catch_pop(36);
    /*e35a*/ r42 = "";
    /*e35a*/ r15 = r121(r42);
    /*e36a*/ goto_L_e226();
    /*e36f*/ r49 = "constructor";
    /*e36f*/ r8 = r71[r49];
    /*e37d*/ r50 = "ts";
    /*e37d*/ r51 = "seed";
    /*e37d*/ vm_decode_dual_key(670, 671, 51, 3, 5, 50);
    /*e38b*/ r52 = "envcode";
    /*e38b*/ r53 = "\n                const tmp0 = (ts & 0xffff)  ^ (seed & 0xffff);\n                const tmp1 = (seed & 0xffff) ^ (ts & 0xffff);\n                return ((tmp0 ^ tmp1) | envcode) << 16;\n            ";
    /*e38b*/ vm_decode_dual_key(535, 672, 53, 1, 5, 52);
    /*e399*/ r9 = r8.call(r71, r50, r51, r52, r53);
    /*e3a9*/ goto_L_e3b7();
    /*e3ae*/ goto_L_e3b7();

L_e3b7: ;
    /*e3b7*/ r52 = "envcode";
    /*e3c5*/ r8 = r129(r18, r130, r123[r52]);
    /*e3d3*/ r22 = r124(r7 + r8);
    /*e3ef*/ r54 = "txr";
    /*e3fd*/ r55 = "tfr";
    /*e425*/ r23 = r124("" + (r12[r54] + r12[r55]));
    /*e435*/ r56 = "ixr";
    /*e44d*/ r57 = "ifr";
    /*e469*/ r24 = r124("" + (r12[r56] + r12[r57]));
    /*e479*/ r25 = r124("0");

L_e4cf: ;
    /*e4d9*/ goto_L_e4e2();

L_e4e2: ;
    /*e4ec*/ goto_L_e4f5();

L_e4f5: ;
    /*e4f5*/ goto_L_e4cf();
    /*e4fa*/ r59 = "exBundleSeed";
    /*e514*/ r26 = r72(r69 | r123[r59]);
    /*e514*/ goto_L_e521();

L_e521: ;
    /*e521*/ r60 = "exBundleProof";
    /*e521*/ r27 = r124(r26);
    /*e54d*/ goto_L_e552();

L_e552: ;
    /*e552*/ r28 = r121("");
    /*e560*/ r61 = "computeExProof";
    /*e560*/ r13 = r123[r61];
    /*e57e*/ goto_L_e587();

L_e587: ;
    /*e587*/ r40 = "String";
    /*e587*/ r8 = r40(r69);
    /*e597*/ r29 = r124(r8);
    /*e5a7*/ r63 = "exScmVersion";
    /*e5a7*/ r30 = r124("0");
    /*e5c7*/ goto_L_e5ed();
    /*e5d0*/ r62 = "call";
    /*e5de*/ r8 = r13[r62].call(r13, r123, r130);
    /*e5de*/ goto_L_e5ed();

L_e5ed: ;
    /*e5fb*/ goto_L_e606();

L_e606: ;
    /*e61c*/ goto_L_e621();

L_e621: ;
    /*e621*/ r64 = "location";
    /*e621*/ r31 = r124("0");
    /*e641*/ r58 = "0";
    /*e64d*/ goto_L_e652();

L_e652: ;
    /*e652*/ r32 = r124(r58);
    /*e65c*/ r9 = [r15, r10, r131, r17, r16, r19, r20, r132, r133, r25, r23, r24, r22, r134, r27, r28, r29, r31, r32, r30, r30, r30];
    /*e6a4*/ r33 = r73.apply(undefined, r9);
    /*e6ae*/ r65 = "map";
    /*e6bc*/ r8 = r33[r65].call(r33, r74);
    /*e6bc*/ r34 = r135(r8, r70);
    /*e6d0*/ r42 = "";
    /*e6d0*/ r8 = r42;
    /*e6dc*/ r7 = r75(r8 + r34);
    /*e6ec*/ vm_member_assign(69, 7, 33, 7);
    /*e6f6*/ r35 = r76(r33);
    /*e704*/ r7 = r136(r35, r70, "s3", false);
    /*e71a*/ return r7;
}

