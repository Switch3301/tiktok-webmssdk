function fn_c6f7() {
    /*c6f7*/ r9 = ARGS[0];
    /*c6f7*/ r20 = 0;
    /*c6ff*/ r21 = 32;
    /*c6ff*/ r22 = 4;
    /*c707*/ r23 = 24;
    /*c707*/ r24 = 255;
    /*c70f*/ r25 = 16;
    /*c70f*/ r26 = 1;
    /*c717*/ r27 = 8;
    /*c717*/ r28 = 2;
    /*c71f*/ r29 = 3;
    /*c724*/ r35 = 2166136260 /* 0x811c9dc4 */;
    /*c724*/ r36 = 16777619 /* 0x1000193 */;
    /*c72e*/ r14 = "TextEncoder";
    /*c72e*/ r7 = new r14();
    /*c73a*/ r17 = "encode";
    /*c748*/ r10 = r7[r17].call(r7, r9);
    /*c756*/ r12 = r20;
    /*c756*/ goto_L_c75f();

L_c75f: ;
    /*c75f*/ r18 = "length";
    /*c783*/ r8 = r35;
    /*c783*/ r7 = r10[r12];
    /*c78f*/ r11 = r8 ^ r7;
    /*c797*/ r15 = "Math";
    /*c797*/ r19 = "imul";
    /*c797*/ vm_throw_reference_error(31, 1, 666, 19, 1, 15);
    /*c7a5*/ r15 = "Math";
    /*c7b3*/ r7 = r15[r19].call(r15, r11, r36);
    /*c7e1*/ r8 = "Math".imul(r7 >>> r20, r21);
    /*c80b*/ goto_L_c810();

L_c810: ;
    /*c810*/ goto_L_c75f();
    /*c819*/ r13 = new "Uint8Array"(r22);
    /*c895*/ return r13;
}

