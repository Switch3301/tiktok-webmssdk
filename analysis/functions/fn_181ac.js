function fn_181ac() {
    /*181ac*/ r25 = 1;
    /*181ac*/ r26 = 0;
    /*181b4*/ vm_parent_scope_dual_access(2, 2, 30, 44, 31, 43);
    /*181c0*/ vm_parent_scope_access(45, 1, 10);

L_181d1: ;
    /*181d1*/ r23 = "length";
    /*181d1*/ r9 = ARGS[r23];
    /*181df*/ r15 = "Array";
    /*181df*/ r10 = new r15(r9);
    /*181ed*/ r11 = r26;
    /*181ed*/ goto_L_182d8();
    /*181f6*/ r30 = 98843 /* 0x1821b */;
    /*18201*/ r13 = "Error";
    /*18201*/ r16 = "test err";
    /*18201*/ vm_throw_reference_error(35, 1, 1039, 16, 5, 13);
    /*1820f*/ r7 = new r13(r16);
    /*18217*/ vm_throw_slot(7);
    /*1821b*/ vm_catch_pop(12);
    /*1821f*/ r17 = "stack";
    /*1821f*/ r7 = r12[r17];
    /*18237*/ r14 = "window";
    /*18237*/ r21 = "_mssdk";
    /*18237*/ vm_throw_reference_error(84, 5, 85, 21, 3, 14);
    /*18255*/ r17 = "stack";
    /*18255*/ r7 = r12[r17];
    /*18263*/ r18 = "toString";
    /*18271*/ r19 = "includes";
    /*18271*/ r7 = r7[r18].call(r7, );
    /*1827f*/ r20 = "puppeteer";
    /*1827f*/ r8 = r7[r19];
    /*1828d*/ r7 = r8.call(r7, r20);
    /*1828d*/ goto_L_1829a();

L_1829a: ;
    /*182a4*/ r14 = "window";
    /*182a4*/ r21 = "_mssdk";
    /*182a4*/ vm_throw_reference_error(84, 5, 85, 21, 3, 14);
    /*182c0*/ goto_L_182cd();

L_182cd: ;
    /*182cd*/ r7 = r44();
    /*182cd*/ goto_L_181d1();

L_182d8: ;
    /*182fe*/ goto_L_18303();

L_18303: ;
    /*18303*/ goto_L_182d8();
    /*1831a*/ r7 = r45.apply(THIS, r10);
    /*1831a*/ return r7;
}

