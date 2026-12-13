function fn_4112() {
    /*4112*/ r9 = ARGS[0];
    /*4112*/ r16 = 2;
    /*411a*/ r17 = 120000 /* 0x1d4c0 */;
    /*4121*/ r18 = 1;
    /*4121*/ r19 = 0;
    /*4129*/ r20 = 3;
    /*4129*/ r21 = fn_42a1/*heap=14*/;
    /*4135*/ vm_parent_scope_dual_access(1, 1, 41, 40, 42, 39);
    /*4141*/ vm_parent_scope_dual_access(2, 2, 993, 42, 994, 41);
    /*414d*/ vm_parent_scope_dual_access(2, 1, 990, 44, 43, 43);
    /*4159*/ r10 = "document";
    /*4159*/ r12 = "body";
    /*4159*/ vm_throw_reference_error(25, 1, 220, 12, 1, 10);
    /*4167*/ r13 = "removeChild";
    /*4167*/ r7 = r10[r12];
    /*4175*/ r8 = r7[r13];
    /*4175*/ r7 = r8.call(r7, r39);
    /*4193*/ r7 = r40.interval * r16;
    /*419b*/ r14 = "interval";
    /*419b*/ vm_member_assign(14, 250, 40, 5, 7, 14, 7);
    /*41b9*/ r7 = r40.interval >= r17;
    /*41c9*/ r14 = "interval";
    /*41c9*/ vm_member_assign(14, 250, 40, 5, 17, 14, 7);
    /*41d9*/ goto_L_41de();

L_41de: ;
    /*4218*/ goto_L_4237();

L_4237: ;
    /*425b*/ goto_L_4264();

L_4264: ;
    /*4264*/ goto_L_4237();
    /*4277*/ r7 = "setTimeout".call(undefined, r21, r40.interval);
    /*4289*/ goto_L_429b();
    /*428e*/ r7 = r43(r44);
    /*428e*/ goto_L_429b();

L_429b: ;
    /*429b*/ return undefined;
}

