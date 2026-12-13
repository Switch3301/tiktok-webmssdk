function fn_6c95() {
    /*6c95*/ r26 = 0;
    /*6c95*/ r27 = 1;
    /*6c9d*/ r28 = 2;
    /*6c9d*/ r29 = 3;
    /*6ca5*/ vm_parent_scope_dual_access(2, 2, 1012, 37, 1013, 36);
    /*6cb1*/ goto_L_6cb6();

L_6cb6: ;
    /*6cb6*/ r32 = 28000;
    /*6cc1*/ r7 = {};
    /*6cc5*/ r13 = "characterSet";
    /*6cc5*/ r8 = [];
    /*6ccf*/ r14 = "compatMode";
    /*6ccf*/ r15 = "documentMode";
    /*6ccf*/ vm_decode_dual_key(144, 26, 15, 5, 1, 14);
    /*6cdd*/ r16 = "URL";
    /*6cdd*/ r8.push(r13);
    /*6cdd*/ r8.push(r14);
    /*6cdd*/ r8.push(r15);
    /*6ced*/ r12 = "str";
    /*6ced*/ r8.push(r16);
    /*6cf9*/ r8 = [];
    /*6d03*/ r17 = "num";
    /*6d03*/ vm_decode_defprop(17, 8, 7, 336, 5, 17);
    /*6d11*/ r19 = "layers";
    /*6d11*/ r8 = [];
    /*6d1b*/ r20 = "all";
    /*6d1b*/ r21 = "images";
    /*6d1b*/ vm_decode_dual_key(401, 146, 21, 5, 1, 20);
    /*6d29*/ r18 = "";
    /*6d29*/ r8.push(r19);
    /*6d29*/ r8.push(r20);
    /*6d29*/ r8.push(r21);
    /*6d39*/ r10 = "document";
    /*6d39*/ vm_throw_reference_error(8, 10, 18, 1, 25, 7);
    /*6d47*/ r11 = "document";
    /*6d47*/ r7 = r36(r10, r11, r7);
    /*6d5b*/ goto_L_6da3();
    /*6d60*/ vm_catch_pop(9);
    /*6d64*/ r22 = "push";
    /*6d64*/ r7 = r37[r22];
    /*6d72*/ r23 = "err";
    /*6d72*/ r8 = {};
    /*6d7c*/ r24 = "type";
    /*6d7c*/ r25 = "d_d";
    /*6d7c*/ vm_decode_dual_key(80, 402, 25, 1, 3, 24);
    /*6d8a*/ r7 = r7.call(r37, r8);
    /*6d9e*/ goto_L_6da3();

L_6da3: ;
    /*6da3*/ return undefined;
}

