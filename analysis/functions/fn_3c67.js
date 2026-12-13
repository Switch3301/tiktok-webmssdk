function fn_3c67() {
    /*3c67*/ r26 = 200;
    /*3c67*/ r27 = 2;
    /*3c6f*/ r28 = 120000 /* 0x1d4c0 */;
    /*3c76*/ r29 = 1;
    /*3c76*/ r30 = 5;
    /*3c7e*/ r31 = 0;
    /*3c7e*/ r32 = fn_3edc/*heap=13*/;
    /*3c8a*/ r33 = fn_3f06/*heap=23*/;
    /*3c98*/ vm_parent_scope_dual_access(1, 2, 34, 59, 990, 58);
    /*3ca4*/ vm_parent_scope_dual_access(1, 2, 35, 61, 987, 60);
    /*3cb0*/ vm_parent_scope_dual_access(2, 2, 936, 63, 991, 62);
    /*3cbc*/ vm_parent_scope_dual_access(2, 1, 992, 65, 36, 64);
    /*3cc8*/ r15 = "readyState";
    /*3cc8*/ r8 = r57[r15];
    /*3cd6*/ r12 = "XMLHttpRequest";
    /*3cd6*/ r16 = "DONE";
    /*3cd6*/ vm_throw_reference_error(241, 3, 257, 16, 1, 12);
    /*3cfc*/ r17 = "status";
    /*3cfc*/ r8 = r26;

L_3d20: ;
    /*3d20*/ return undefined;
    /*3d34*/ r7 = r58.interval * r27;
    /*3d3c*/ r18 = "interval";
    /*3d3c*/ vm_member_assign(18, 250, 58, 5, 7, 18, 8);
    /*3d4c*/ r18 = "interval";
    /*3d6a*/ r61 = r27;
    /*3d76*/ r8 = r33(r62.coreTiming);
    /*3d94*/ r14 = "window";
    /*3d94*/ r7 = r63(r62.coreTiming);
    /*3da4*/ r21 = "_mssdk";
    /*3db2*/ r22 = "_sharedCache";
    /*3db2*/ r8 = r14[r21][r22];
    /*3dc0*/ r20 = "coreTiming";
    /*3dc0*/ vm_member_assign(20, 254, 8, 1, 7, 20, 7);
    /*3dd0*/ r23 = "response";
    /*3dd0*/ r10 = r57[r23];
    /*3dde*/ r24 = "code";
    /*3dde*/ r8 = r31;
    /*3df2*/ r7 = r8 != r10[r24];
    /*3e02*/ r18 = "interval";
    /*3e02*/ vm_member_assign(18, 250, 58, 5, 28, 18, 8);
    /*3e12*/ goto_L_3e17();

L_3e17: ;
    /*3e25*/ r7 = r58.times + r29;
    /*3e33*/ r19 = "times";
    /*3e33*/ vm_member_assign(7, 19, 58, 3, 251, 7, 19);
    /*3e5b*/ r18 = "interval";
    /*3e69*/ r13 = "setTimeout";
    /*3e69*/ r7 = r13(r32, r58[r18]);
    /*3e7b*/ goto_L_3e8d();
    /*3e80*/ r7 = r59(r60);
    /*3e80*/ goto_L_3e8d();

L_3e8d: ;
    /*3e8d*/ r7 = undefined;
    /*3e8d*/ return r7;
    /*3e97*/ return undefined;
    /*3e9d*/ r46 = 16069;
    /*3ea8*/ r25 = "content";
    /*3ea8*/ r8 = r10[r25];
    /*3eb6*/ r9 = r64(r8);
    /*3ec0*/ goto_L_3ecf();
    /*3ec5*/ vm_catch_pop(11);
    /*3ec9*/ return undefined;

L_3ecf: ;
    /*3ecf*/ r7 = r65(r9);
    /*3ecf*/ goto_L_3d20();
}

