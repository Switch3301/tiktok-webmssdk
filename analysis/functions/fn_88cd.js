function fn_88cd() {
    /*88cd*/ r30 = undefined;
    /*88cd*/ r10 = ARGS[0];
    /*88d4*/ r17 = 1;
    /*88d4*/ r18 = 0;
    /*88dc*/ r19 = fn_89b2/*heap=11*/;
    /*88ea*/ vm_parent_scope_dual_access(2, 2, 1070, 29, 1069, 28);
    /*88f6*/ r13 = "length";
    /*8904*/ r7 = r10[r13] <= r17;
    /*8916*/ return r18;
    /*891c*/ r14 = "map";
    /*891c*/ r30 = r27(r10);
    /*892c*/ r8 = r10[r14];
    /*892c*/ r11 = r8.call(r10, r19);
    /*893c*/ r12 = "Math";
    /*893c*/ r15 = "sqrt";
    /*893c*/ vm_throw_reference_error(31, 1, 508, 15, 5, 12);
    /*8958*/ r8 = r11.map(r28);
    /*8976*/ r8 = r8.reduce(r29);
    /*899c*/ r7 = r12[r15].call("Math", r8 / (r10.length - r17));
    /*89ac*/ return r7;
}

