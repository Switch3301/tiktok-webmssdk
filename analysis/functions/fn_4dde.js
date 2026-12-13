function fn_4dde() {
    /*4dde*/ r10 = ARGS[0];
    /*4dde*/ r19 = 0;
    /*4de6*/ r20 = 1;
    /*4df0*/ vm_parent_scope_dual_access(5, 1, 999, 40, 24, 39);
    /*4dfc*/ vm_parent_scope_dual_access(5, 1, 998, 42, 25, 41);
    /*4e08*/ r9 = r42;
    /*4e2a*/ goto_L_4e38();
    /*4e33*/ goto_L_4e38();

L_4e38: ;
    /*4e38*/ r11 = {};
    /*4e42*/ r8 = undefined;
    /*4e66*/ r13 = "detail";
    /*4e74*/ goto_L_4e79();

L_4e79: ;
    /*4e83*/ r7 = r11.exBundleSeed;
    /*4e91*/ r14 = "exBundleSeed";
    /*4e91*/ vm_member_assign(14, 297, 38, 1, 7, 14, 7);
    /*4ea1*/ goto_L_4ea6();

L_4ea6: ;
    /*4ea6*/ r7 = "function";
    /*4eb2*/ r16 = "computeExProof";
    /*4eb2*/ r8 = r11[r16];
    /*4ec0*/ r15 = "function";
    /*4ec0*/ vm_decode_key(8, 8, 15, 5, 109);
    /*4edc*/ r7 = r11.computeExProof;
    /*4eea*/ r16 = "computeExProof";
    /*4eea*/ vm_member_assign(16, 298, 38, 3, 7, 16, 7);
    /*4efa*/ goto_L_4eff();

L_4eff: ;
    /*4f17*/ r7 = r11.exScmVersion;
    /*4f25*/ r17 = "exScmVersion";
    /*4f25*/ vm_member_assign(17, 299, 38, 5, 7, 17, 7);
    /*4f35*/ goto_L_4f3a();

L_4f3a: ;
    /*4f3a*/ r12 = "window";
    /*4f3a*/ r18 = "removeEventListener";
    /*4f3a*/ vm_throw_reference_error(84, 5, 300, 18, 1, 12);
    /*4f48*/ r12 = "window";
    /*4f56*/ r7 = r12[r18].call(r12, r39, r40, false);
    /*4f68*/ return undefined;
}

