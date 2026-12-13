function fn_10a8() {
    /*10a8*/ r11 = ARGS[0];
    /*10a8*/ r25 = 0;
    /*10b0*/ r26 = 20;
    /*10ba*/ r16 = "";
    /*10ba*/ vm_parent_scope_access(3, 16, 1, 914, 6, 34);
    /*10c7*/ r12 = r16;
    /*10c7*/ goto_L_10d0();

L_10d0: ;
    /*10d0*/ r29 = 4361;
    /*10db*/ r8 = [];
    /*10df*/ r7 = {};
    /*10e9*/ r16 = "";
    /*10e9*/ vm_decode_defprop(6, 7, 11, 3, 16, 16);
    /*10f7*/ r7 = r33(r8, r16, r7);
    /*10f7*/ return r7;
    /*1109*/ vm_catch_pop(14);
    /*110d*/ r12 = r14;
    /*110d*/ goto_L_1116();

L_1116: ;
    /*1116*/ r15 = "JSON";
    /*1116*/ r17 = "";
    /*1116*/ vm_throw_reference_error(48, 5, 49, 17, 5, 15);
    /*1124*/ r15 = "JSON";
    /*1132*/ r18 = "slardarErrs";
    /*1132*/ r13 = r15[r17].call(r15, r11);
    /*1142*/ r19 = "push";
    /*1142*/ r9 = r34[r18];
    /*1150*/ r7 = r9[r19];
    /*1150*/ r8 = {};
    /*115a*/ r20 = "err";
    /*115a*/ r21 = "type";
    /*115a*/ vm_decode_dual_key(79, 80, 21, 3, 1, 20);
    /*1168*/ r22 = "sr_string";
    /*1168*/ vm_decode_defprop(22, 21, 20, 5, 22, 12, 81, 8);
    /*117a*/ r24 = "substring";
    /*1188*/ r23 = "data";
    /*1188*/ r10 = r13[r24].call(r13, r25, r26);
    /*119a*/ vm_define_property(23, 8, 10);
    /*11a2*/ r8 = r7.call(r9, r8);
    /*11b0*/ return r13;
}

