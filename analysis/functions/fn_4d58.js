function fn_4d58() {
    /*4d58*/ r24 = undefined;
    /*4d58*/ r25 = undefined;
    /*4d5e*/ r26 = undefined;
    /*4d5e*/ r11 = 1;
    /*4d65*/ r12 = fn_4dde/*heap=38*/;
    /*4d65*/ r13 = fn_4f6e/*heap=18*/;
    /*4d75*/ vm_parent_scope_dual_access(4, 4, 998, 23, 999, 22);
    /*4d81*/ r26 = r13;
    /*4d81*/ r25 = r12;
    /*4d99*/ r7 = r22();
    /*4d99*/ goto_L_4da4();

L_4da4: ;
    /*4da4*/ r24 = r12;
    /*4db0*/ r10 = "addEventListener";
    /*4db0*/ r8 = "window"[r10];
    /*4dbe*/ r9 = "window";
    /*4dbe*/ vm_throw_reference_error(9, 5, 84);
    /*4dc6*/ r7 = r8.call(r9, r23, r24, false);
    /*4dd8*/ return undefined;
}

