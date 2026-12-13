function fn_565() {
    /*0565*/ r8 = ARGS[0];
    /*056a*/ r9 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    /*056a*/ r10 = "indexOf";
    /*056a*/ vm_decode_dual_key(18, 19, 10, 3, 3, 9);
    /*0578*/ r9 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    /*0586*/ r7 = r9[r10].call(r9, r8);
    /*0586*/ return r7;
}

