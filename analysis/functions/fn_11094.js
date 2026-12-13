function fn_11094() {
    /*11094*/ r10 = ARGS[0];
    /*11094*/ r20 = 1;
    /*1109c*/ vm_parent_scope_dual_access(3, 1, 1051, 32, 53, 31);
    /*110a8*/ vm_parent_scope_dual_access(3, 1, 1127, 34, 52, 33);
    /*110b4*/ r12 = "txr";
    /*110b4*/ vm_parent_scope_access(3, 12, 1, 54, 469, 35);
    /*110c1*/ r8 = r31[r12];
    /*110c9*/ r12 = "txr";
    /*110c9*/ r7 = r8 + r20;
    /*110d7*/ vm_member_assign(12, 7, 31, 7);
    /*110e1*/ r13 = "indexOf";
    /*110ed*/ r14 = "_byted_method";
    /*110ed*/ r9 = r32[r13];
    /*110fb*/ r7 = r9.call(r32, THIS[r14]);
    /*1110b*/ r11 = -r20 !== r7;
    /*11113*/ r15 = "_byted_url";
    /*11121*/ r7 = r33(THIS[r15]);
    /*11139*/ r16 = "apply";
    /*11147*/ r7 = r34[r16].call(r34, THIS, ARGS);
    /*11147*/ return r7;
    /*11157*/ r7 = r31.ixr;
    /*11165*/ r17 = "ixr";
    /*11165*/ r8 = r7 + r20;
    /*11173*/ r18 = "_doRestOfXHRSend";
    /*11173*/ vm_member_assign(7, 18, 31, 1, 732, 8, 17);
    /*11191*/ r7 = r35[r18].call(THIS, r10);
    /*111a3*/ return undefined;
    /*111a9*/ goto_L_111b2();

L_111b2: ;
}

