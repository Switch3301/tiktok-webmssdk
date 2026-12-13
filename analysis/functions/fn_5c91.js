function fn_5c91() {
    /*5c91*/ r9 = ARGS[0];
    /*5c91*/ r13 = 1;
    /*5c99*/ vm_parent_scope_dual_access(1, 2, 20, 22, 1010, 21);
    /*5ca5*/ r11 = "number";
    /*5ca5*/ vm_parent_scope_access(5, 11, 1, 21, 54, 23);
    /*5cb2*/ r7 = r11;
    /*5cb2*/ r8 = r21[r9];
    /*5cbe*/ r11 = "number";
    /*5cbe*/ vm_decode_key(8, 8, 11, 5, 54);
    /*5cca*/ r7 = r11 == r8;
    /*5cda*/ r10 = "Math";
    /*5cda*/ r12 = "floor";
    /*5cda*/ vm_throw_reference_error(31, 1, 34, 12, 1, 10);
    /*5cf6*/ r8 = r10[r12].call("Math", r21[r9]);
    /*5d06*/ goto_L_5d14();
    /*5d0b*/ goto_L_5d14();

L_5d14: ;
    /*5d24*/ return undefined;
}

