function fn_9c36() {
    /*9c36*/ r11 = ARGS[0];
    /*9c36*/ r20 = 0;
    /*9c3e*/ r21 = 1;
    /*9c48*/ r10 = r29;
    /*9c5d*/ r13 = "call";
    /*9c6b*/ r7 = r28[r13].call(r28, THIS, r11);
    /*9c6b*/ goto_L_9cf9();
    /*9c7a*/ r12 = "Object";
    /*9c7a*/ r14 = "defineProperty";
    /*9c7a*/ vm_throw_reference_error(72, 5, 537, 14, 1, 12);
    /*9c88*/ r8 = r12[r14];
    /*9c88*/ r7 = {};
    /*9c92*/ r16 = "value";
    /*9c92*/ vm_decode_defprop(16, 11, 7, 540, 1, 16);
    /*9ca0*/ r17 = "writable";
    /*9cac*/ r9 = false;
    /*9cb8*/ r18 = "enumerable";
    /*9cb8*/ vm_decode_defprop(18, 3, 7, 539, 5, 18);
    /*9cc6*/ r19 = "configurable";
    /*9cc6*/ r9 = true;
    /*9cd2*/ r12 = "Object";
    /*9cd2*/ vm_throw_reference_error(9, 12, 19, 5, 72, 7);
    /*9ce0*/ r7 = r8.call(r12, THIS, "__ownErrorName", r7);
    /*9cf4*/ goto_L_9cf9();

L_9cf9: ;
    /*9cf9*/ return undefined;
}

