function fn_11288() {
    /*11288*/ r10 = ARGS[0];
    /*11288*/ r11 = ARGS[1];
    /*11290*/ r12 = ARGS[2];
    /*1129a*/ vm_parent_scope_dual_access(3, 3, 1132, 31, 1051, 30);
    /*112a6*/ vm_parent_scope_dual_access(3, 1, 936, 33, 21, 32);
    /*112b2*/ r13 = r10;
    /*112b2*/ r7 = r29(r10);
    /*112ca*/ r15 = "performance";
    /*112ca*/ r17 = "now";
    /*112ca*/ vm_throw_reference_error(344, 1, 153, 17, 3, 15);
    /*112d8*/ r15 = "performance";
    /*112d8*/ r7 = r15[r17];
    /*112e6*/ r14 = r7.call(r15, );
    /*112f4*/ r18 = "";
    /*112f4*/ r13 = r30(r10, r18, r18, r31);
    /*1130a*/ r16 = "Math";
    /*1130a*/ r19 = "max";
    /*1130a*/ vm_throw_reference_error(31, 1, 289, 19, 5, 16);
    /*11318*/ r8 = r16[r19];
    /*11334*/ r17 = "now";
    /*11342*/ r15 = "performance";
    /*11342*/ r9 = "performance"[r17].call(r15, );
    /*11350*/ r9 = r9 - r14;
    /*11358*/ r16 = "Math";
    /*11358*/ r7 = r8.call(r16, r32.fetchSignTime, r9);
    /*1136a*/ r20 = "fetchSignTime";
    /*1136a*/ vm_member_assign(20, 668, 32, 3, 7, 20, 7);
    /*1137a*/ goto_L_1137f();

L_1137f: ;
    /*1137f*/ r7 = r33(r13, r11, r12);
    /*1137f*/ return r7;
}

