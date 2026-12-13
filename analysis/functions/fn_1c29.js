function fn_1c29() {
    /*1c29*/ r25 = 4;
    /*1c33*/ vm_parent_scope_dual_access(1, 1, 937, 41, 938, 40);
    /*1c3f*/ vm_parent_scope_dual_access(1, 1, 909, 43, 939, 42);
    /*1c4b*/ vm_parent_scope_dual_access(1, 1, 940, 45, 914, 44);
    /*1c57*/ goto_L_1c5c();

L_1c5c: ;
    /*1c5c*/ r28 = 7333;
    /*1c67*/ r11 = {};
    /*1c71*/ r15 = "now";
    /*1c71*/ r10 = "Date"[r15];
    /*1c7f*/ r14 = "Date";
    /*1c7f*/ r9 = r10.call(r14, );
    /*1c8d*/ r16 = "SECINFO";
    /*1c8d*/ r7 = r39[r16];
    /*1ca5*/ vm_catch_pop(13);
    /*1ca9*/ r19 = "slardarErrs";
    /*1ca9*/ r8 = r45[r19];
    /*1cb7*/ r20 = "push";
    /*1cb7*/ r9 = r8[r20];
    /*1cc5*/ r21 = "err";
    /*1cc5*/ r7 = {};
    /*1ccf*/ r22 = "type";
    /*1ccf*/ r23 = "s_si";
    /*1ccf*/ vm_decode_dual_key(80, 154, 23, 3, 3, 22);
    /*1cdd*/ r10 = r9.call(r8, r7);
    /*1cf1*/ r24 = "";
    /*1cf1*/ r9 = r24;
    /*1cfd*/ return r9;
    /*1d03*/ r16 = "SECINFO";
    /*1d11*/ goto_L_1d21();
    /*1d16*/ r8 = r40();
    /*1d16*/ goto_L_1d21();

L_1d21: ;
    /*1d21*/ r17 = "timestamp";
    /*1d21*/ r11 = r8;
    /*1d2d*/ vm_member_assign(17, 9, 11, 9);
    /*1d37*/ r12 = r41(r25);
    /*1d45*/ r7 = r44(r11);
    /*1d45*/ r8 = r43(r7, r12);
    /*1d59*/ r9 = r42(r8, "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-.");
    /*1d6b*/ return r12 + r9;
}

