function fn_a372() {
    /*a372*/ r27 = 1;
    /*a379*/ r28 = 0;
    /*a379*/ r29 = fn_a5b5/*heap=11*/;
    /*a385*/ r30 = fn_a5cf/*heap=32*/;
    /*a39e*/ r53 = false;
    /*a3a4*/ r7 = r51();
    /*a3b4*/ r10 = "indexedDB";
    /*a3b4*/ r13 = "open";
    /*a3b4*/ vm_throw_reference_error(398, 5, 243, 13, 1, 10);
    /*a3c2*/ r10 = "indexedDB";
    /*a3c2*/ r8 = r10[r13];
    /*a3d0*/ r14 = "test";
    /*a3d0*/ r7 = r8.call(r10, r14);
    /*a3e0*/ r15 = "onerror";
    /*a3e0*/ vm_member_assign(15, 269, 7, 3, 29, 15, 7);
    /*a3f0*/ goto_L_a3f5();

L_a3f5: ;
    /*a3f5*/ r7 = r30();

L_a405: ;
    /*a405*/ r7 = r52();
    /*a415*/ r36 = 42133;
    /*a420*/ r11 = "window";
    /*a420*/ r16 = "sessionStorage";
    /*a420*/ vm_throw_reference_error(84, 5, 397, 16, 5, 11);
    /*a42e*/ r17 = "setItem";
    /*a42e*/ r8 = r11[r16];
    /*a43c*/ r18 = "someKeyHereByted";
    /*a44a*/ r19 = "";
    /*a44a*/ r7 = r8[r17].call(r8, r18, r19);
    /*a45c*/ r11 = "window";
    /*a45c*/ r16 = "sessionStorage";
    /*a45c*/ vm_throw_reference_error(84, 5, 397, 16, 5, 11);
    /*a46a*/ r20 = "removeItem";
    /*a46a*/ r8 = r11[r16];
    /*a478*/ r18 = "someKeyHereByted";
    /*a486*/ r7 = r8[r20].call(r8, r18);
    /*a490*/ goto_L_a405();
    /*a495*/ vm_catch_pop(9);
    /*a499*/ r21 = "code";
    /*a499*/ r8 = r9[r21];
    /*a4a7*/ r12 = "DOMException";
    /*a4a7*/ r22 = "QUOTA_EXCEEDED_ERR";
    /*a4a7*/ vm_throw_reference_error(563, 1, 564, 22, 1, 12);
    /*a4cd*/ r53 = true;
    /*a4d7*/ goto_L_a405();
    /*a4e8*/ r16 = "sessionStorage";
    /*a4f6*/ r23 = "length";
    /*a504*/ r8 = r28 === "window"[r16][r23];
    /*a504*/ r7 = r8;
    /*a510*/ goto_L_a515();

L_a515: ;
    /*a51f*/ r11 = "window";
    /*a51f*/ r24 = "indexedDB";
    /*a51f*/ vm_throw_reference_error(84, 5, 398, 24, 5, 11);
    /*a52d*/ r8 = r11[r24];

L_a53d: ;
    /*a53d*/ return r53;
    /*a547*/ r7 = true;
    /*a547*/ r53 = r7;
    /*a551*/ goto_L_a556();

L_a556: ;
    /*a556*/ goto_L_a53d();
    /*a55b*/ r11 = "window";
    /*a55b*/ r25 = "PointerEvent";
    /*a55b*/ vm_throw_reference_error(84, 5, 565, 25, 1, 11);

L_a57f: ;
    /*a57f*/ r7 = r8;
    /*a58d*/ r11 = "window";
    /*a58d*/ r26 = "MSPointerEvent";
    /*a58d*/ vm_throw_reference_error(84, 5, 566, 26, 3, 11);
    /*a5a7*/ goto_L_a5ac();

L_a5ac: ;
    /*a5ac*/ goto_L_a57f();
}

