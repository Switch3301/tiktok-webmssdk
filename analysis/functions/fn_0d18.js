function fn_d18() {
    /*0d18*/ r9 = ARGS[0];
    /*0d18*/ r10 = ARGS[1];
    /*0d20*/ r29 = 0;
    /*0d2a*/ r17 = "includes";
    /*0d38*/ r7 = r9[r17].call(r9, r10);
    /*0d4a*/ r16 = "TypeError";
    /*0d4a*/ r7 = new r16();
    /*0d56*/ vm_throw_slot(7);
    /*0d5a*/ r18 = "push";
    /*0d68*/ r7 = r9[r18].call(r9, r10);
    /*0d72*/ r19 = "length";
    /*0d72*/ r12 = [];
    /*0d7c*/ r13 = r10[r19];
    /*0d7c*/ r14 = r29;
    /*0d88*/ goto_L_d8d();

L_d8d: ;
    /*0d8d*/ r7 = r14 < r13;
    /*0da3*/ r20 = "";
    /*0da3*/ r21 = "concat";
    /*0da3*/ vm_decode_dual_key(6, 65, 21, 1, 3, 20);
    /*0db1*/ r20 = "";
    /*0dbf*/ r8 = r20[r21].call(r20, r14);
    /*0dc9*/ r15 = r43(r9, r8, r10);

L_deb: ;
    /*0deb*/ goto_L_d8d();
    /*0e26*/ r7 = r12.push("null");
    /*0e36*/ goto_L_deb();
    /*0e49*/ r7 = r12.push(r15);
    /*0e49*/ goto_L_deb();
    /*0e62*/ goto_L_eb2();
    /*0e81*/ r8 = r12.join(",");
    /*0ead*/ goto_L_eb2();

L_eb2: ;
    /*0ebe*/ r7 = r9.pop();
    /*0ecc*/ return "[" + r8 + "]";
}

