function fn_10f15() {
    /*10f15*/ r11 = ARGS[0];
    /*10f15*/ r26 = 0;
    /*10f1d*/ r27 = 1;
    /*10f1d*/ r28 = 2;
    /*10f25*/ vm_parent_scope_dual_access(4, 4, 1123, 48, 1124, 47);
    /*10f31*/ vm_parent_scope_dual_access(1, 1, 100, 50, 101, 49);
    /*10f3d*/ r13 = r26;
    /*10f3d*/ goto_L_10f46();

L_10f46: ;
    /*10f46*/ r31 = 69517 /* 0x10f8d */;
    /*10f51*/ r18 = "responseURL";
    /*10f5f*/ r16 = "URL";
    /*10f5f*/ r14 = new r16(THIS[r18]);
    /*10f6d*/ r19 = "href";
    /*10f7b*/ r7 = r47(r14[r19]);
    /*10f8d*/ vm_catch_pop(15);
    /*10f91*/ goto_L_10f96();

L_10f96: ;
    /*10fac*/ goto_L_10fb5();

L_10fb5: ;
    /*10ff9*/ r8 = r14.host.indexOf("window".location.host);
    /*11013*/ goto_L_1101c();

L_1101c: ;
    /*1101c*/ goto_L_10f96();
    /*1102f*/ r7 = r48(THIS._byted_url, r49, r12);
    /*1103d*/ goto_L_11042();

L_11042: ;
    /*1105e*/ r7 = THIS.getResponseHeader("x-ms-token");
    /*1106e*/ goto_L_11077();

L_11077: ;
    /*11081*/ r9 = r50(r11);
    /*11081*/ goto_L_1108e();

L_1108e: ;
    /*1108e*/ return undefined;
}

