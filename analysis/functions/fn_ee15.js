function fn_ee15() {
    /*ee15*/ r9 = ARGS[0];
    /*ee15*/ r10 = ARGS[1];
    /*ee1d*/ r15 = 255;
    /*ee1d*/ r16 = 8;
    /*ee25*/ vm_parent_scope_dual_access(1, 1, 40, 22, 41, 21);
    /*ee3c*/ r11 = r21 + r10;
    /*ee48*/ r13 = "length";
    /*ee56*/ r12 = r9[r13];
    /*eea0*/ r8 = r15 & r12;
    /*eea8*/ r7 = +r23;
    /*eeae*/ r14 = "set";
    /*eeae*/ vm_member_assign(7, 14, 22, 5, 541, 8, 7);
    /*eebe*/ r7 = r22[r14].call(r22, r9, r23);
    /*eed0*/ return undefined;
}

