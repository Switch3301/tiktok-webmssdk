function fn_9e95() {
    /*9e95*/ r35 = 0;
    /*9e95*/ r36 = 1;
    /*9e9d*/ vm_parent_scope_dual_access(1, 1, 900, 80, 1009, 79);
    /*9ea9*/ r11 = "navigator";
    /*9ea9*/ r17 = "userAgent";
    /*9ea9*/ vm_throw_reference_error(21, 1, 22, 17, 1, 11);
    /*9eb7*/ r18 = "toLowerCase";
    /*9eb7*/ r7 = r11[r17];
    /*9ec5*/ r7 = r7[r18].call(r7, );
    /*9ed3*/ r19 = "indexOf";
    /*9ed3*/ r8 = r7[r19];
    /*9ee1*/ r20 = "electron";
    /*9ee1*/ r7 = r8.call(r7, r20);
    /*9f01*/ return false;
    /*9f0b*/ r10 = "undefined";
    /*9f17*/ r21 = "undefined";
    /*9f17*/ r7 = r21;
    /*9f23*/ r0 = "globalThis";
    /*9f23*/ r22 = "window";
    /*9f23*/ vm_throw_reference_error(28, 3, 84, 22, 5, 0);
    /*9f31*/ r8 = null[r22];
    /*9f55*/ r7 = r80();

L_9f65: ;
    /*9f65*/ return r7;
    /*9f6b*/ r21 = "undefined";
    /*9f6b*/ r7 = r21;
    /*9f77*/ r0 = "globalThis";
    /*9f77*/ r32 = "location";
    /*9f77*/ vm_throw_reference_error(28, 3, 147, 32, 1, 0);
    /*9f85*/ r8 = null[r32];
    /*9f91*/ r21 = "undefined";
    /*9f91*/ r7 = r21 == r8;

L_9fa9: ;
    /*9fb3*/ r11 = "navigator";
    /*9fb3*/ r17 = "userAgent";
    /*9fb3*/ vm_throw_reference_error(21, 1, 22, 17, 1, 11);
    /*9fc1*/ r19 = "indexOf";
    /*9fc1*/ r7 = r11[r17];
    /*9fcf*/ r31 = "jsdom";
    /*9fcf*/ r8 = r7[r19];
    /*9fdd*/ r7 = r8.call(r7, r31);
    /*9fdd*/ r7 = r7 >= r35;
    /*9fed*/ goto_L_9ff2();

L_9ff2: ;
    /*9ffc*/ r11 = "navigator";
    /*9ffc*/ r24 = "toString";
    /*9ffc*/ vm_throw_reference_error(21, 1, 204, 24, 5, 11);
    /*a00a*/ r11 = "navigator";
    /*a018*/ r30 = "[object Navigator]";
    /*a018*/ r8 = r11[r24].call(r11, );
    /*a026*/ r8 = r30 !== r8;
    /*a026*/ goto_L_a031();

L_a031: ;
    /*a03f*/ r21 = "undefined";
    /*a03f*/ r7 = r21;
    /*a04b*/ r0 = "globalThis";
    /*a04b*/ r29 = "navigator";
    /*a04b*/ vm_throw_reference_error(28, 3, 21, 29, 1, 0);
    /*a065*/ r21 = "undefined";
    /*a065*/ r7 = r21 == null[r29];

L_a07d: ;
    /*a07d*/ r8 = r7;
    /*a08b*/ r14 = "document";
    /*a08b*/ r24 = "toString";
    /*a08b*/ vm_throw_reference_error(25, 1, 204, 24, 5, 14);
    /*a099*/ r14 = "document";
    /*a0a7*/ r19 = "indexOf";
    /*a0a7*/ r7 = r14[r24].call(r14, );
    /*a0b5*/ r28 = "Document";
    /*a0c3*/ r7 = r7[r19].call(r7, r28);
    /*a0c3*/ r8 = r7 < r35;
    /*a0d3*/ goto_L_a0d8();

L_a0d8: ;
    /*a0e6*/ r21 = "undefined";
    /*a0e6*/ r7 = r21;
    /*a0f2*/ r0 = "globalThis";
    /*a0f2*/ r27 = "document";
    /*a0f2*/ vm_throw_reference_error(28, 3, 25, 27, 1, 0);
    /*a10c*/ r21 = "undefined";

L_a124: ;
    /*a124*/ r8 = r21 == null[r27];
    /*a132*/ r23 = "[object Window]";
    /*a132*/ r7 = r23;
    /*a13e*/ r13 = "Object";
    /*a13e*/ r25 = "prototype";
    /*a13e*/ vm_throw_reference_error(72, 5, 88, 25, 5, 13);
    /*a15a*/ r26 = "call";
    /*a15a*/ r8 = r13[r25].toString;
    /*a168*/ r9 = r8[r26];
    /*a176*/ r8 = r9.call(r8, "window");
    /*a186*/ goto_L_a191();

L_a191: ;
    /*a19b*/ r23 = "[object Window]";
    /*a19b*/ r7 = r23;
    /*a1a7*/ r12 = "window";
    /*a1a7*/ r24 = "toString";
    /*a1a7*/ vm_throw_reference_error(84, 5, 204, 24, 5, 12);
    /*a1b5*/ r12 = "window";
    /*a1c3*/ r23 = "[object Window]";
    /*a1c3*/ r8 = r12[r24].call(r12, );
    /*a1d1*/ goto_L_a1dc();

L_a1dc: ;
    /*a1f2*/ goto_L_a20c();
    /*a1f7*/ r12 = "window";
    /*a1f7*/ r7 = r79(r12);
    /*a207*/ goto_L_a20c();

L_a20c: ;
    /*a228*/ goto_L_a242();
    /*a22d*/ r14 = "document";
    /*a22d*/ r7 = r79(r14);
    /*a23d*/ goto_L_a242();

L_a242: ;
    /*a242*/ goto_L_a124();
    /*a259*/ goto_L_a273();
    /*a25e*/ r11 = "navigator";
    /*a25e*/ r7 = r79(r11);
    /*a26e*/ goto_L_a273();

L_a273: ;
    /*a273*/ goto_L_a07d();
    /*a28a*/ goto_L_a2a4();
    /*a28f*/ r15 = "location";
    /*a28f*/ r7 = r79(r15);
    /*a29f*/ goto_L_a2a4();

L_a2a4: ;
    /*a2a4*/ goto_L_9fa9();
    /*a2af*/ r21 = "undefined";
    /*a2af*/ r7 = r21;
    /*a2bb*/ r0 = "globalThis";
    /*a2bb*/ r33 = "history";
    /*a2bb*/ vm_throw_reference_error(28, 3, 446, 33, 3, 0);
    /*a2c9*/ r8 = null[r33];
    /*a2d5*/ r21 = "undefined";

L_a2ed: ;
    /*a2ed*/ goto_L_9f65();
    /*a2f6*/ r34 = "[object History]";
    /*a2f6*/ r7 = r34;
    /*a302*/ r16 = "history";
    /*a302*/ r24 = "toString";
    /*a302*/ vm_throw_reference_error(446, 3, 204, 24, 5, 16);
    /*a310*/ r16 = "history";
    /*a31e*/ r8 = r16[r24].call(r16, );
    /*a32c*/ goto_L_a337();

L_a337: ;
    /*a337*/ goto_L_a2ed();
    /*a348*/ goto_L_a362();
    /*a34d*/ r7 = r79("history");
    /*a35d*/ goto_L_a362();

L_a362: ;
}

