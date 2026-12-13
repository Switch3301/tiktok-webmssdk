function fn_379e() {
    /*379e*/ r9 = ARGS[0];
    /*379e*/ r10 = ARGS[1];
    /*37a6*/ r20 = 0;
    /*37a6*/ r21 = 1;
    /*37ae*/ vm_parent_scope_dual_access(1, 1, 983, 33, 984, 32);
    /*37ba*/ r11 = r20;
    /*37ba*/ r12 = r20;
    /*37c4*/ r13 = r20;
    /*37c4*/ goto_L_37cd();

L_37cd: ;
    /*37cd*/ r16 = "length";
    /*37f1*/ r14 = r10[r13];
    /*37ff*/ r7 = "function";
    /*37ff*/ r8 = r9[r14];
    /*380b*/ r17 = "function";
    /*380b*/ vm_decode_key(8, 8, 17, 5, 109);

L_3827: ;
    /*3827*/ goto_L_37cd();
    /*383a*/ return [r11, r12];
    /*384e*/ r15 = r32.call(r9[r14]);
    /*386c*/ r8 = r33.test(r15);
    /*387e*/ goto_L_3827();
    /*3887*/ goto_L_3827();
}

