function fn_d100() {
    /*d100*/ r10 = ARGS[0];
    /*d100*/ r40 = 0;
    /*d108*/ r41 = 1;
    /*d108*/ r42 = 255;
    /*d110*/ r43 = 65535;
    /*d116*/ r68 = 4294967296 /* 0x100000000 */;
    /*d11c*/ vm_parent_scope_dual_access(2, 2, 1101, 73, 962, 72);
    /*d128*/ vm_parent_scope_access(74, 2, 1102);
    /*d12f*/ r11 = [];
    /*d139*/ r12 = r10.length;
    /*d139*/ r13 = r40;
    /*d145*/ goto_L_d14a();

L_d14a: ;
    /*d14a*/ r30 = "length";
    /*d16e*/ r8 = r10[r13];
    /*d16e*/ r14 = r8[r40];
    /*d17c*/ r7 = r10[r13];
    /*d17c*/ r15 = r7[r41];
    /*d18a*/ r31 = "number";
    /*d18a*/ r9 = r31;
    /*d196*/ vm_typeof_slot(7, 15);

L_d1ac: ;
    /*d1ac*/ goto_L_d14a();
    /*d1b5*/ r36 = "unshift";
    /*d1b5*/ r8 = r11[r36];
    /*d1c3*/ r28 = "Uint8Array";
    /*d1c3*/ r7 = r8.call(r11, r12);
    /*d1d3*/ r37 = "";
    /*d1d3*/ r23 = new r28(r11);
    /*d1e1*/ r24 = r37;
    /*d1e1*/ r25 = r40;
    /*d1eb*/ goto_L_d4a4();
    /*d1f0*/ vm_post_decrement_inline(12, 7);
    /*d1f6*/ goto_L_d1ac();

L_d227: ;
    /*d231*/ goto_L_d23c();

L_d23c: ;
    /*d23c*/ goto_L_d227();
    /*d253*/ r7 = r15 % r41 != r40;
    /*d25b*/ goto_L_d260();

L_d260: ;
    /*d260*/ r9 = r7;
    /*d26e*/ vm_post_decrement_inline(12, 7);
    /*d274*/ goto_L_d1ac();
    /*d279*/ r26 = "parseInt";
    /*d279*/ r16 = r26(r14);
    /*d289*/ r32 = "push";
    /*d297*/ r31 = "number";
    /*d297*/ r7 = r11[r32].call(r11, r16);
    /*d2c7*/ r7 = r15 <= r43;
    /*d2d9*/ r34 = "string";
    /*d2d9*/ r8 = r34;
    /*d2e5*/ vm_typeof_slot(7, 15);
    /*d2fb*/ r17 = r72(r15);
    /*d30b*/ r18 = r72(r17.length);
    /*d337*/ r7 = r73(r18);
    /*d337*/ r7 = r11.push.apply(r11, r7);
    /*d367*/ r7 = r73(r17);
    /*d367*/ r7 = r11.push.apply(r11, r7);
    /*d37b*/ goto_L_d1ac();
    /*d380*/ r19 = r74(r15);
    /*d390*/ r20 = r72(r19.length);
    /*d3bc*/ r7 = r73(r20);
    /*d3bc*/ r7 = r11.push.apply(r11, r7);
    /*d3ec*/ r7 = r73(r19);
    /*d3ec*/ r7 = r11.push.apply(r11, r7);
    /*d400*/ goto_L_d1ac();
    /*d405*/ r8 = new "TextEncoder"();
    /*d41f*/ r21 = r8.encode(r15);
    /*d42f*/ r22 = r72(r21.length);
    /*d45b*/ r9 = r73(r22);
    /*d45b*/ r9 = r11.push.apply(r11, r9);
    /*d48b*/ r9 = r73(r21);
    /*d48b*/ r7 = r11.push.apply(r11, r9);
    /*d49f*/ goto_L_d1ac();

L_d4a4: ;
    /*d4f0*/ r9 = "String".fromCharCode(r23[r25]);
    /*d500*/ goto_L_d505();

L_d505: ;
    /*d505*/ goto_L_d4a4();
    /*d50e*/ return r24 + r9;
}

