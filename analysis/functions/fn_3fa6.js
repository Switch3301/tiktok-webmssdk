function fn_3fa6() {
    /*3fa6*/ r41 = undefined;
    /*3fb2*/ r43 = ARGS[0];
    /*3fb9*/ r44 = ARGS[1];
    /*3fb9*/ r45 = ARGS[2];
    /*3fc6*/ r24 = 1000;
    /*3fc6*/ r25 = 0;
    /*3fcf*/ r26 = fn_4112/*heap=39*/;
    /*3fdd*/ r7 = ARGS[3];
    /*3feb*/ r10 = "interval";
    /*3feb*/ r42 = {};
    /*3ff5*/ r11 = "times";
    /*3ff5*/ vm_member_assign(7, 11, 42, 3, 251, 24, 10);
    /*4005*/ goto_L_4012();

L_4012: ;
    /*4012*/ r9 = "document";
    /*4012*/ r12 = "createElement";
    /*4012*/ vm_throw_reference_error(25, 1, 97, 12, 1, 9);
    /*4020*/ r9 = "document";
    /*4020*/ r7 = r9[r12];
    /*402e*/ r13 = "script";
    /*402e*/ r41 = r7.call(r9, r13);
    /*403e*/ r15 = "type";
    /*403e*/ r14 = "text/javascript";
    /*403e*/ vm_decode_dual_key(80, 264, 14, 3, 3, 15);
    /*405a*/ r7 = null !== r44;
    /*406a*/ r16 = "integrity";
    /*406a*/ vm_member_assign(16, 265, 41, 5, 44, 16, 7);
    /*407a*/ r18 = "crossOrigin";
    /*407a*/ r17 = "anonymous";
    /*407a*/ vm_decode_dual_key(266, 267, 17, 1, 1, 18);
    /*4088*/ goto_L_4095();

L_4095: ;
    /*4095*/ r19 = "src";
    /*4095*/ vm_member_assign(19, 268, 41, 1, 43, 19, 7);
    /*40a5*/ r20 = "onerror";
    /*40a5*/ vm_member_assign(20, 269, 41, 3, 26, 20, 7);
    /*40b5*/ r21 = "onload";
    /*40b5*/ vm_member_assign(21, 270, 41, 5, 45, 21, 7);
    /*40c5*/ r9 = "document";
    /*40c5*/ r22 = "body";
    /*40c5*/ vm_throw_reference_error(25, 1, 220, 22, 1, 9);
    /*40e1*/ r7 = r9[r22].appendChild(r41);
    /*40f1*/ return undefined;
    /*4103*/ goto_L_4108();

L_4108: ;
}

