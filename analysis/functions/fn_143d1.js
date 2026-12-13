function fn_143d1() {
    /*143d1*/ r9 = ARGS[0];
    /*143d1*/ r17 = 2;
    /*143d9*/ r18 = 0;
    /*143d9*/ r19 = 1;
    /*143e1*/ vm_parent_scope_dual_access(2, 2, 1168, 24, 1171, 23);
    /*143ed*/ r14 = "Object";
    /*143ed*/ r15 = "getOwnPropertyNames";
    /*143ed*/ vm_throw_reference_error(72, 5, 601, 15, 1, 14);
    /*143fb*/ r14 = "Object";
    /*14409*/ r10 = r14[r15].call(r14, r9);
    /*14409*/ r7 = r24(r9, r10);
    /*1441d*/ r11 = r23(r7, r17);
    /*14453*/ return [r10.length, r11[r18], r11[r19]];
}

