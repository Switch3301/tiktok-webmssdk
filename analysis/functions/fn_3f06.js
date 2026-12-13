function fn_3f06() {
    /*3f06*/ r9 = ARGS[0];
    /*3f06*/ r13 = 3;
    /*3f0e*/ r14 = 1;
    /*3f0e*/ r15 = 0;
    /*3f16*/ r11 = "length";
    /*3f16*/ vm_parent_scope_access(3, 11, 3, 988, 7, 23);
    /*3f3b*/ r7 = ARGS[r14];
    /*3f3b*/ goto_L_3f6d();
    /*3f46*/ r10 = "Date";
    /*3f46*/ r12 = "now";
    /*3f46*/ vm_throw_reference_error(33, 1, 153, 12, 3, 10);
    /*3f54*/ r10 = "Date";
    /*3f62*/ r7 = r10[r12].call(r10, );
    /*3f62*/ goto_L_3f6d();

L_3f6d: ;
    /*3f6d*/ r7 = r23(r9, r13, r7);
    /*3f6d*/ return undefined;
    /*3f97*/ goto_L_3f9c();

L_3f9c: ;
}

