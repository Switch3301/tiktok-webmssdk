function fn_12d13() {
    /*12d13*/ vm_assemble_slardar_config();
    /*12d15*/ r11 = ARGS[0];
    /*12d1a*/ r23 = 513;
    /*12d1a*/ r24 = 519;
    /*12d24*/ r25 = 0;
    /*12d24*/ r26 = 1;
    /*12d2c*/ r27 = 2;
    /*12d2c*/ r28 = 8000;
    /*12d35*/ r29 = fn_12f4b/*heap=17*/;
    /*12d43*/ vm_parent_scope_dual_access(1, 1, 1156, 50, 914, 49);
    /*12d4f*/ vm_parent_scope_dual_access(1, 1, 1157, 52, 1158, 51);
    /*12d5b*/ vm_parent_scope_dual_access(1, 1, 1122, 54, 936, 53);
    /*12d67*/ r7 = r11 < r23;
    /*12d7d*/ r12 = "Error";
    /*12d7d*/ r15 = "";
    /*12d7d*/ vm_throw_reference_error(35, 1, 781, 15, 1, 12);
    /*12d8b*/ r7 = r12(r15);
    /*12d95*/ vm_throw_slot(7);
    /*12d99*/ r16 = "umode";
    /*12d99*/ vm_member_assign(16, 86, 48, 3, 11, 16, 7);
    /*12da9*/ r13 = "window";
    /*12da9*/ r17 = "_mssdk";
    /*12da9*/ vm_throw_reference_error(84, 5, 85, 17, 3, 13);
    /*12dc7*/ r7 = r11 > r24;
    /*12dd3*/ goto_L_12dd8();

L_12dd8: ;
    /*12de2*/ r13 = "window";
    /*12de2*/ r17 = "_mssdk";
    /*12de2*/ vm_throw_reference_error(84, 5, 85, 17, 3, 13);
    /*12df0*/ r18 = "cacheOpts";
    /*12dfe*/ r19 = "aid";
    /*12dfe*/ r8 = r13[r17][r18];
    /*12e0c*/ r7 = r8[r48[r19]];
    /*12e1a*/ r20 = "mode";
    /*12e1a*/ vm_member_assign(20, 715, 7, 5, 11, 20, 7);
    /*12e2a*/ goto_L_12e2f();

L_12e2f: ;
    /*12e2f*/ r13 = "window";
    /*12e2f*/ r17 = "_mssdk";
    /*12e2f*/ vm_throw_reference_error(84, 5, 85, 17, 3, 13);
    /*12e3d*/ r16 = "umode";
    /*12e3d*/ r7 = r13[r17];
    /*12e4b*/ r21 = "slardarErrs";
    /*12e4b*/ vm_member_assign(7, 21, 7, 5, 78, 11, 16);
    /*12e5b*/ r7 = r49(r25, r50[r21]);
    /*12e6d*/ r22 = "bind";
    /*12e6d*/ r7 = r51();
    /*12e7b*/ r21 = "slardarErrs";
    /*12e7b*/ r10 = r53[r22];
    /*12e89*/ r9 = r50[r21];
    /*12e89*/ r8 = false;
    /*12e9b*/ r7 = r10.call(r53, null, r54, r9, r48, r8, null, false, r27);
    /*12eb3*/ r14 = "setTimeout";
    /*12eb3*/ r7 = r52(r7);
    /*12ec3*/ r7 = r14(r29, r28);
    /*12ec3*/ return undefined;
    /*12ed3*/ r13 = "window";
    /*12ed3*/ r17 = "_mssdk";
    /*12ed3*/ vm_throw_reference_error(84, 5, 85, 17, 3, 13);
    /*12ee1*/ r18 = "cacheOpts";
    /*12eef*/ r19 = "aid";
    /*12eef*/ r8 = r13[r17][r18];
    /*12efd*/ r7 = r8[r48[r19]];
    /*12f0b*/ goto_L_12f10();

L_12f10: ;
    /*12f1a*/ r13 = "window";
    /*12f1a*/ r17 = "_mssdk";
    /*12f1a*/ vm_throw_reference_error(84, 5, 85, 17, 3, 13);
    /*12f36*/ goto_L_12f41();

L_12f41: ;
}

