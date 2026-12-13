function fn_eedc() {
    /*eedc*/ r21 = 0;
    /*eedc*/ r22 = 50;
    /*eee4*/ goto_L_eee9();

L_eee9: ;
    /*eee9*/ r25 = 61234;
    /*eef4*/ r12 = "undefined";
    /*eef4*/ r7 = r12;
    /*ef00*/ r0 = "globalThis";
    /*ef00*/ r13 = "window";
    /*ef00*/ vm_throw_reference_error(28, 3, 84, 13, 5, 0);
    /*ef0e*/ r8 = null[r13];
    /*ef1a*/ r12 = "undefined";
    /*ef1a*/ r7 = r12 != r8;
    /*ef32*/ vm_catch_pop(10);
    /*ef36*/ goto_L_ef3b();

L_ef3b: ;
    /*ef3b*/ r20 = "0";
    /*ef3b*/ return r20;
    /*ef47*/ r15 = "";
    /*ef47*/ r16 = "concat";
    /*ef47*/ vm_decode_dual_key(6, 65, 16, 1, 3, 15);
    /*ef55*/ r7 = r15[r16];
    /*ef71*/ r17 = "host";
    /*ef71*/ r8 = "window".location[r17];
    /*ef89*/ goto_L_ef3b();
    /*ef8e*/ r11 = "window";
    /*ef8e*/ r14 = "location";
    /*ef8e*/ vm_throw_reference_error(84, 5, 147, 14, 1, 11);
    /*ef9c*/ goto_L_efa7();

L_efa7: ;
    /*efb1*/ r20 = "0";
    /*efb1*/ r7 = r20;
    /*efbd*/ goto_L_efc2();

L_efc2: ;
    /*efc2*/ return r7;
    /*efd4*/ goto_L_efd9();

L_efd9: ;
    /*efd9*/ r15 = "";
    /*efd9*/ r7 = r7.call(r15, "");
    /*efe9*/ r16 = "concat";
    /*efe9*/ r8 = r7[r16];
    /*eff7*/ r11 = "window";
    /*eff7*/ r14 = "location";
    /*eff7*/ vm_throw_reference_error(84, 5, 147, 14, 1, 11);
    /*f02f*/ goto_L_f034();

L_f034: ;
    /*f034*/ r7 = r8.call(r7, "");
    /*f044*/ r7 = r7.slice(r21, r22);
}

