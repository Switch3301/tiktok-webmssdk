function fn_1ed7() {
    /*1ed7*/ r9 = ARGS[0];
    /*1ed7*/ r16 = 1;
    /*1edf*/ vm_parent_scope_dual_access(1, 1, 944, 29, 945, 28);
    /*1eeb*/ goto_L_1ef0();

L_1ef0: ;
    /*1ef0*/ r19 = 7941;
    /*1f05*/ vm_catch_pop(10);
    /*1f09*/ r7 = {};
    /*1f0d*/ r11 = "data";
    /*1f0d*/ r8 = -r16;
    /*1f19*/ vm_define_property(11, 7, 8);
    /*1f21*/ r13 = "err";
    /*1f21*/ r8 = {};
    /*1f2b*/ r14 = "type";
    /*1f2b*/ r15 = "c_c";
    /*1f2b*/ vm_decode_dual_key(80, 171, 15, 1, 3, 14);
    /*1f39*/ r12 = "error";
    /*1f39*/ vm_decode_defprop(8, 5, 14, 15, 13, 12, 10, 92);
    /*1f4b*/ return r7;
    /*1f6d*/ goto_L_1f7c();

L_1f7c: ;
    /*1f7c*/ return {};
    /*1f82*/ r8 = {};
    /*1f86*/ r11 = "data";
    /*1f86*/ r7 = -r16;
    /*1f92*/ vm_define_property(11, 8, 7);
    /*1f9a*/ goto_L_1fbe();
    /*1f9f*/ r8 = {};
    /*1fa3*/ r11 = "data";
    /*1fa3*/ r28 = r29();
    /*1fb1*/ vm_define_property(11, 8, 28);
    /*1fb9*/ goto_L_1fbe();

L_1fbe: ;
    /*1fbe*/ goto_L_1f7c();
}

