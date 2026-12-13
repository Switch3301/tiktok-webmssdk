function fn_9b92() {
    /*9b92*/ r15 = 1;
    /*9b9c*/ vm_parent_scope_dual_access(1, 1, 114, 25, 115, 24);
    /*9ba8*/ r9 = r25;
    /*9ba8*/ r23 = r23 + r15;
    /*9bb4*/ r10 = "Object";
    /*9bb4*/ r11 = "prototype";
    /*9bb4*/ vm_throw_reference_error(72, 5, 88, 11, 5, 10);
    /*9bec*/ r7 = r10[r11].hasOwnProperty.call(THIS, "__ownErrorName");
    /*9c10*/ goto_L_9c30();
    /*9c23*/ r7 = r24.call(THIS);
    /*9c23*/ goto_L_9c30();

L_9c30: ;
    /*9c30*/ return r7;
}

