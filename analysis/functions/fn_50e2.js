function fn_50e2() {
    /*50e2*/ r30 = 0;
    /*50e2*/ r31 = 2;
    /*50ea*/ r32 = 1;
    /*50ea*/ r33 = 3;
    /*50f2*/ r34 = 200;
    /*50f2*/ r35 = fn_5382/*heap=23*/;
    /*50fe*/ vm_parent_scope_dual_access(4, 4, 993, 58, 994, 57);
    /*510a*/ vm_parent_scope_dual_access(1, 4, 45, 60, 987, 59);
    /*5116*/ vm_parent_scope_dual_access(4, 4, 936, 62, 991, 61);
    /*512d*/ r7 = r30 === r57;
    /*513d*/ r14 = "Object";
    /*513d*/ r28 = "values";
    /*513d*/ vm_throw_reference_error(72, 5, 302, 28, 5, 14);
    /*514b*/ r7 = r14[r28];
    /*5167*/ r27 = "cacheOpts";
    /*5175*/ r14 = "Object";
    /*5175*/ r10 = r7.call(r14, "window"._mssdk[r27]);
    /*5185*/ r11 = r30;
    /*5185*/ goto_L_531e();
    /*518e*/ return undefined;
    /*5194*/ r58 = r31;
    /*5194*/ goto_L_519d();

L_519d: ;
    /*519d*/ r15 = "indexOf";
    /*51a9*/ r16 = "webmssdk_ex";
    /*51b7*/ r8 = r59[r15].call(r59, r16);
    /*51d1*/ r60 = r33;
    /*51dd*/ r7 = r35(r61.coreTiming);
    /*51fb*/ r12 = "window";
    /*51fb*/ r7 = r62(r61.coreTiming);
    /*520b*/ r18 = "_mssdk";
    /*5219*/ r19 = "_sharedCache";
    /*5219*/ r8 = r12[r18][r19];
    /*5227*/ r17 = "coreTiming";
    /*5227*/ vm_member_assign(17, 254, 8, 1, 7, 17, 7);
    /*5237*/ r21 = "status";
    /*5237*/ r7 = {};
    /*5241*/ r13 = "location";
    /*5241*/ vm_throw_reference_error(60, 13, 21, 1, 147, 7);
    /*524f*/ r23 = "href";
    /*524f*/ r8 = r13[r23];
    /*525d*/ r24 = "slice";
    /*525d*/ r9 = r8[r24];
    /*526b*/ r22 = "page";
    /*526b*/ r8 = r9.call(r8, r30, r34);
    /*527d*/ r20 = "exLoadStatus";
    /*527d*/ vm_decode_defprop(249, 7, 8, 5, 22, 20);
    /*528b*/ r7 = r63(r20, r7, r32);
    /*5299*/ r12 = "window";
    /*5299*/ r25 = "_xex";
    /*5299*/ vm_throw_reference_error(84, 5, 304, 25, 1, 12);
    /*52a7*/ r7 = r12[r25];

L_52b7: ;
    /*52c1*/ r12 = "window";
    /*52c1*/ r18 = "_mssdk";
    /*52c1*/ vm_throw_reference_error(84, 5, 85, 18, 3, 12);
    /*52cf*/ r27 = "cacheOpts";
    /*52dd*/ r7 = r12[r18][r27];
    /*52dd*/ goto_L_52e8();

L_52e8: ;
    /*52e8*/ goto_L_52b7();
    /*52ed*/ r12 = "window";
    /*52ed*/ r25 = "_xex";
    /*52ed*/ vm_throw_reference_error(84, 5, 304, 25, 1, 12);
    /*52fb*/ r26 = "i";
    /*5309*/ goto_L_5314();

L_5314: ;

L_531e: ;
    /*531e*/ r29 = "length";
    /*532a*/ r8 = r10[r29];
    /*532a*/ r7 = r11 < r8;
    /*5342*/ r12 = "window";
    /*5342*/ r25 = "_xex";
    /*5342*/ vm_throw_reference_error(84, 5, 304, 25, 1, 12);
    /*536c*/ r8 = r12[r25].i(r10[r11]);
    /*536c*/ goto_L_5379();

L_5379: ;
    /*5379*/ goto_L_531e();
}

