function fn_a5cf() {
    /*a5cf*/ goto_L_a5d4();

L_a5d4: ;
    /*a5d4*/ r24 = 42539;
    /*a5df*/ r13 = "constructor";
    /*a5df*/ r14 = "i";
    /*a5df*/ vm_decode_dual_key(567, 305, 14, 3, 5, 13);
    /*a5ed*/ vm_build_regexp(13, 8, 14);
    /*a5f5*/ r15 = "test";
    /*a5f5*/ r9 = r8[r15];
    /*a603*/ r11 = "window";
    /*a603*/ r16 = "HTMLElement";
    /*a603*/ vm_throw_reference_error(84, 5, 568, 16, 1, 11);
    /*a611*/ r7 = r9.call(r8, r11[r16]);
    /*a62b*/ vm_catch_pop(10);
    /*a62f*/ goto_L_a634();

L_a634: ;
    /*a634*/ return undefined;
    /*a63a*/ r17 = "[object SafariRemoteNotification]";
    /*a63a*/ r7 = r17;
    /*a646*/ r11 = "window";
    /*a646*/ r18 = "safari";
    /*a646*/ vm_throw_reference_error(84, 5, 570, 18, 3, 11);

L_a66a: ;
    /*a66a*/ return r7;
    /*a670*/ r19 = "undefined";
    /*a670*/ r8 = r19;
    /*a67c*/ r0 = "globalThis";
    /*a67c*/ r18 = "safari";
    /*a67c*/ vm_throw_reference_error(28, 3, 570, 18, 3, 0);
    /*a696*/ r19 = "undefined";
    /*a696*/ r8 = r19 != null[r18];

L_a6ae: ;
    /*a6ae*/ r21 = "toString";
    /*a6ae*/ r9 = r8[r21];
    /*a6bc*/ r8 = r9.call(r8, );
    /*a6c4*/ r7 = r7 === r8;
    /*a6c4*/ goto_L_a66a();
    /*a6cf*/ r12 = "safari";
    /*a6cf*/ r20 = "pushNotification";
    /*a6cf*/ vm_throw_reference_error(570, 3, 571, 20, 3, 12);
    /*a6dd*/ goto_L_a6e8();

L_a6e8: ;
    /*a6e8*/ goto_L_a6ae();
}

