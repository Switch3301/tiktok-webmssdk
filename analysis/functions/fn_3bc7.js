function fn_3bc7() {
    /*3bc7*/ r9 = ARGS[0];
    /*3bc7*/ r13 = 2;
    /*3bcf*/ r14 = 1;
    /*3bcf*/ r15 = 0;
    /*3bd7*/ r11 = "length";
    /*3bd7*/ vm_parent_scope_access(3, 11, 2, 988, 7, 23);
    /*3bfc*/ r7 = ARGS[r14];
    /*3bfc*/ goto_L_3c2e();
    /*3c07*/ r10 = "Date";
    /*3c07*/ r12 = "now";
    /*3c07*/ vm_throw_reference_error(33, 1, 153, 12, 3, 10);
    /*3c15*/ r10 = "Date";
    /*3c23*/ r7 = r10[r12].call(r10, );
    /*3c23*/ goto_L_3c2e();

L_3c2e: ;
    /*3c2e*/ r7 = r23(r9, r13, r7);
    /*3c2e*/ return undefined;
    /*3c58*/ goto_L_3c5d();

L_3c5d: ;
}

