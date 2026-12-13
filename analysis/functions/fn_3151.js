function fn_3151() {
    /*3151*/ r11 = ARGS[0];
    /*3151*/ r12 = ARGS[1];
    /*3159*/ r13 = ARGS[2];
    /*3159*/ r23 = 0;
    /*3161*/ r14 = r23;
    /*3161*/ goto_L_316a();

L_316a: ;
    /*316a*/ r16 = "length";
    /*316a*/ r8 = r14;
    /*3176*/ r7 = r8 < r12[r16];
    /*318e*/ r15 = "window";
    /*318e*/ r17 = "matchMedia";
    /*318e*/ vm_throw_reference_error(84, 5, 209, 17, 5, 15);
    /*319c*/ r7 = r15[r17];
    /*31aa*/ r19 = "concat";
    /*31aa*/ r8 = "("[r19];
    /*31b8*/ r18 = "(";
    /*31b8*/ r20 = ": ";
    /*31b8*/ vm_decode_dual_key(210, 211, 20, 3, 3, 18);
    /*31c6*/ r9 = r8.call(r18, r11, r20);
    /*31e6*/ r8 = r9.concat(r12[r14]);
    /*3204*/ r8 = r8.concat(r13, ")");
    /*3216*/ r7 = r7.call("window", r8);
    /*3236*/ goto_L_316a();
    /*323f*/ return undefined;
    /*3245*/ return r12[r14];
}

