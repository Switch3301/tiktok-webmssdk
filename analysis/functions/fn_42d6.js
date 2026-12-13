function fn_42d6() {
    /*42d6*/ r20 = fn_43de/*heap=151*/;
    /*42e4*/ vm_parent_scope_dual_access(1, 1, 985, 27, 986, 26);
    /*42f0*/ r12 = "regionConf";
    /*42fe*/ r13 = "host";
    /*430c*/ r14 = "/web/resource";
    /*431a*/ r15 = "?eq=";
    /*431a*/ r7 = r26[r12][r13] + r14 + r15;
    /*4328*/ r8 = {};
    /*4332*/ r16 = "aid";
    /*4332*/ r9 = r26[r16];
    /*4340*/ r17 = "region";
    /*4340*/ vm_decode_defprop(234, 8, 9, 1, 16, 17);
    /*434e*/ r17 = "region";
    /*434e*/ r9 = r26[r17];
    /*435c*/ r11 = "window";
    /*435c*/ vm_throw_reference_error(9, 11, 17, 5, 84, 8);
    /*4378*/ r13 = "host";
    /*4378*/ r9 = r11.location[r13];
    /*4386*/ r11 = "window";
    /*4386*/ r18 = "location";
    /*4386*/ vm_throw_reference_error(84, 5, 147, 18, 1, 11);
    /*4394*/ r19 = "pathname";
    /*43a2*/ r10 = r11[r18][r19];
    /*43a2*/ r9 = r9 + r10;
    /*43b0*/ r18 = "location";
    /*43b0*/ vm_decode_defprop(18, 9, 8, 147, 1, 18);
    /*43be*/ r8 = r27(r8);
    /*43ce*/ r7 = r25(r7 + r8, r20);
    /*43ce*/ return undefined;
}

