function fn_1294c() {
    /*1294c*/ r9 = ARGS[0];
    /*1294c*/ r22 = 0;
    /*12954*/ r23 = 1000;
    /*1295a*/ r24 = fn_12b85/*heap=14*/;
    /*12963*/ goto_L_12968();

L_12968: ;
    /*12968*/ r27 = 76191 /* 0x1299f */;
    /*12973*/ r11 = "window";
    /*12973*/ r14 = "_mssdk";
    /*12973*/ vm_throw_reference_error(84, 5, 85, 14, 3, 11);
    /*12981*/ r15 = "_loaderInit";
    /*1298f*/ r7 = r11[r14][r15];
    /*1299f*/ vm_catch_pop(10);
    /*129a3*/ goto_L_129a8();

L_129a8: ;
    /*129a8*/ return undefined;
    /*129ae*/ r11 = "window";
    /*129ae*/ r8 = true;
    /*129ba*/ r14 = "_mssdk";
    /*129ba*/ r7 = r11[r14];
    /*129c8*/ r15 = "_loaderInit";
    /*129c8*/ vm_member_assign(15, 777, 7, 5, 2, 15, 7);
    /*129d8*/ r11 = "window";
    /*129d8*/ r8 = {};
    /*129e2*/ r14 = "_mssdk";
    /*129e2*/ r7 = r11[r14];
    /*129f0*/ r16 = "cacheOpts";
    /*129f0*/ vm_member_assign(16, 303, 7, 5, 8, 16, 7);
    /*12a00*/ r12 = "setTimeout";
    /*12a00*/ r7 = r12(r24, r23);
    /*12a12*/ goto_L_12a17();

L_12a17: ;
    /*12a17*/ r13 = "Array";
    /*12a17*/ r17 = "isArray";
    /*12a17*/ vm_throw_reference_error(60, 3, 61, 17, 5, 13);
    /*12a25*/ r7 = r13[r17];
    /*12a4f*/ r13 = "Array";
    /*12a4f*/ r7 = r7.call(r13, "window"._mssdk.opts);
    /*12a69*/ r11 = "window";
    /*12a69*/ r8 = [];
    /*12a73*/ r14 = "_mssdk";
    /*12a73*/ r7 = r11[r14];
    /*12a81*/ r18 = "opts";
    /*12a81*/ vm_member_assign(18, 778, 7, 1, 8, 18, 7);
    /*12a91*/ goto_L_12a96();

L_12a96: ;
    /*12a96*/ r11 = "window";
    /*12a96*/ r19 = "_xex";
    /*12a96*/ vm_throw_reference_error(84, 5, 304, 19, 1, 11);
    /*12aa4*/ r7 = r11[r19];
    /*12ab4*/ r11 = "window";
    /*12ab4*/ r19 = "_xex";
    /*12ab4*/ vm_throw_reference_error(84, 5, 304, 19, 1, 11);
    /*12ac2*/ r20 = "i";
    /*12ac2*/ r7 = r11[r19];
    /*12ad0*/ r8 = r7[r20];
    /*12ad0*/ r7 = r8.call(r7, r9);
    /*12ae0*/ goto_L_12ae5();

L_12ae5: ;
    /*12ae5*/ r7 = r9;
    /*12af3*/ r11 = "window";
    /*12af3*/ r19 = "_xex";
    /*12af3*/ vm_throw_reference_error(84, 5, 304, 19, 1, 11);
    /*12b01*/ r20 = "i";
    /*12b0f*/ r7 = r11[r19][r20];
    /*12b0f*/ goto_L_12b1a();

L_12b1a: ;
    /*12b24*/ r11 = "window";
    /*12b24*/ r14 = "_mssdk";
    /*12b24*/ vm_throw_reference_error(84, 5, 85, 14, 3, 11);
    /*12b5e*/ goto_L_12b63();

L_12b63: ;
    /*12b63*/ goto_L_129a8();
    /*12b76*/ goto_L_12b7b();

L_12b7b: ;
}

