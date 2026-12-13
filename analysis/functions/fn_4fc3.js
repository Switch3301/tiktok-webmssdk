function fn_4fc3() {
    /*4fc3*/ r24 = undefined;
    /*4fc3*/ r25 = undefined;
    /*4fc9*/ r26 = undefined;
    /*4fc9*/ r11 = 1;
    /*4fd0*/ r12 = fn_5049/*heap=16*/;
    /*4fd0*/ r13 = fn_508d/*heap=18*/;
    /*4fe0*/ vm_parent_scope_dual_access(4, 4, 1000, 23, 1001, 22);
    /*4fec*/ r26 = r13;
    /*4fec*/ r24 = r12;
    /*5004*/ r7 = r22();
    /*5004*/ goto_L_500f();

L_500f: ;
    /*500f*/ r25 = r12;
    /*501b*/ r10 = "addEventListener";
    /*501b*/ r8 = "window"[r10];
    /*5029*/ r9 = "window";
    /*5029*/ vm_throw_reference_error(9, 5, 84);
    /*5031*/ r7 = r8.call(r9, r23, r25, false);
    /*5043*/ return undefined;
}

