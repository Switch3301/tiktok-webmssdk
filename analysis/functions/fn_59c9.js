function fn_59c9() {
    /*59c9*/ r10 = ARGS[0];
    /*59ce*/ r7 = {};
    /*59d8*/ r13 = "userAgent";
    /*59e6*/ r11 = "uA";
    /*59e6*/ r8 = r10.navigator[r13];
    /*59f4*/ r12 = "navigator";
    /*59f4*/ vm_decode_defprop(21, 7, 8, 1, 11, 12);
    /*5a10*/ r14 = "platform";
    /*5a10*/ r8 = r10[r12][r14];
    /*5a1e*/ r12 = "navigator";
    /*5a1e*/ vm_decode_defprop(21, 7, 8, 1, 14, 12);
    /*5a2c*/ r16 = "hardwareConcurrency";
    /*5a3a*/ r15 = "hC";
    /*5a3a*/ r8 = r10[r12][r16];
    /*5a48*/ r12 = "navigator";
    /*5a48*/ vm_decode_defprop(21, 7, 8, 1, 15, 12);
    /*5a56*/ r18 = "language";
    /*5a64*/ r17 = "lang";
    /*5a64*/ r8 = r10[r12][r18];
    /*5a72*/ r20 = "";
    /*5a72*/ vm_decode_defprop(6, 7, 8, 3, 17, 20);
    /*5ab6*/ return r7;
}

