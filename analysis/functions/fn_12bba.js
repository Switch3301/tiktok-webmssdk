function fn_12bba() {
    /*12bba*/ r11 = ARGS[0];
    /*12bba*/ r21 = 0;
    /*12bc2*/ r13 = "Array";
    /*12bc2*/ r22 = 1;
    /*12bcd*/ r16 = "isArray";
    /*12bcd*/ r8 = r13[r16];
    /*12bdb*/ r14 = "window";
    /*12bdb*/ r17 = "_mssdk";
    /*12bdb*/ vm_throw_reference_error(84, 5, 85, 17, 3, 14);
    /*12bf7*/ r13 = "Array";
    /*12c05*/ r7 = r8.call(r13, r14[r17]._urlRewriteRules);
    /*12c17*/ r14 = "window";
    /*12c17*/ r8 = [];
    /*12c21*/ r17 = "_mssdk";
    /*12c21*/ r7 = r14[r17];
    /*12c2f*/ r18 = "_urlRewriteRules";
    /*12c2f*/ vm_member_assign(18, 779, 7, 3, 8, 18, 7);
    /*12c3f*/ goto_L_12c44();

L_12c44: ;
    /*12c5e*/ r12 = r21;
    /*12c5e*/ goto_L_12c6d();
    /*12c67*/ return undefined;

L_12c6d: ;
    /*12c6d*/ r19 = "length";
    /*12c79*/ r8 = r11[r19];
    /*12c79*/ r7 = r12 < r8;
    /*12c91*/ r14 = "window";
    /*12c91*/ r17 = "_mssdk";
    /*12c91*/ vm_throw_reference_error(84, 5, 85, 17, 3, 14);
    /*12cc3*/ r8 = [];
    /*12cd5*/ r10 = new "RegExp"(r11[r12][r21]);
    /*12ce3*/ r8.push(r10);
    /*12cf7*/ r8.push(r11[r12][r22]);
    /*12cfd*/ r7 = r14[r17]._urlRewriteRules.push(r8);
    /*12cfd*/ goto_L_12d0a();

L_12d0a: ;
    /*12d0a*/ goto_L_12c6d();
}

