function fn_4bdf() {
    /*4bdf*/ r45 = undefined;
    /*4bdf*/ r22 = 1;
    /*4be6*/ r23 = fn_4d58/*heap=22*/;
    /*4be6*/ r24 = fn_4fc3/*heap=22*/;
    /*4bf6*/ r25 = fn_50e2/*heap=57*/;
    /*4c04*/ vm_parent_scope_dual_access(1, 1, 155, 42, 156, 41);
    /*4c10*/ vm_parent_scope_dual_access(3, 1, 995, 44, 157, 43);
    /*4c1c*/ r13 = "";
    /*4c1c*/ r9 = r44;
    /*4c4a*/ r14 = "object";
    /*4c4a*/ r8 = r40(r41[r42]);
    /*4c6a*/ r15 = "URL";
    /*4c86*/ r16 = "Hash";
    /*4c86*/ r10 = r41[r42][r16];
    /*4c94*/ r17 = "TS";
    /*4c94*/ r7 = r41[r42];
    /*4ca2*/ r11 = r7[r17];
    /*4ca2*/ goto_L_4cb8();
    /*4cad*/ r45 = r41[r42];
    /*4cad*/ goto_L_4cb8();

L_4cb8: ;
    /*4cb8*/ r12 = "window";
    /*4cb8*/ r18 = "_mssdk";
    /*4cb8*/ vm_throw_reference_error(84, 5, 85, 18, 3, 12);
    /*4cc6*/ r7 = r12[r18];
    /*4cd6*/ r12 = "window";
    /*4cd6*/ r18 = "_mssdk";
    /*4cd6*/ vm_throw_reference_error(84, 5, 85, 18, 3, 12);
    /*4cf2*/ goto_L_4cff();

L_4cff: ;
    /*4d19*/ r8 = r45.indexOf("webmssdk_ex");
    /*4d33*/ r7 = r23();
    /*4d33*/ r7 = r24();
    /*4d41*/ goto_L_4d46();

L_4d46: ;
    /*4d46*/ r7 = r43(r45, r10, r25);
    /*4d46*/ return undefined;
}

