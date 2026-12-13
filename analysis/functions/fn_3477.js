function fn_3477() {
    /*3477*/ r32 = 1;
    /*3477*/ r33 = 0;
    /*347f*/ r34 = 2;
    /*3489*/ vm_parent_scope_dual_access(2, 2, 979, 63, 981, 62);
    /*3495*/ r7 = {};
    /*349e*/ r21 = "win";
    /*349e*/ r22 = "host";
    /*349e*/ vm_decode_dual_key(224, 148, 22, 5, 5, 21);
    /*34ac*/ vm_define_property(7, 0, 22, 0, 21);
    /*34b8*/ r9 = r7;
    /*34b8*/ goto_L_34c1();

L_34c1: ;
    /*34c1*/ r37 = 13782;
    /*34cc*/ r19 = "self";
    /*34cc*/ r23 = "length";
    /*34cc*/ vm_throw_reference_error(225, 5, 7, 23, 3, 19);
    /*34da*/ r10 = r19[r23];
    /*34e8*/ r24 = "createDocumentFragment";
    /*34e8*/ r7 = "document"[r24];
    /*34f6*/ r11 = r7.call("document", );
    /*3504*/ r20 = "document";
    /*3504*/ r12 = r61(r20);
    /*3514*/ r22 = "host";
    /*3514*/ vm_member_assign(22, 148, 9, 5, 12, 22, 7);
    /*3524*/ r25 = "appendChild";
    /*3532*/ r7 = r11[r25].call(r11, r12);
    /*3542*/ r26 = "<div style=\"";
    /*354e*/ r27 = "\"><iframe></iframe></div>";
    /*354e*/ r8 = r26 + r62;
    /*355c*/ r28 = "innerHTML";
    /*355c*/ r7 = r8 + r27;
    /*356a*/ r20 = "document";
    /*356a*/ vm_member_assign(28, 20, 7, 1, 12, 25, 7);
    /*357a*/ r29 = "body";
    /*357a*/ r7 = r20[r29];
    /*3588*/ r25 = "appendChild";
    /*3588*/ r8 = r7[r25];
    /*3596*/ r7 = r8.call(r7, r11);
    /*3596*/ r13 = null;
    /*35a4*/ r19 = "self";
    /*35a4*/ r23 = "length";
    /*35a4*/ vm_throw_reference_error(225, 5, 7, 23, 3, 19);
    /*35be*/ r8 = r10 + r32;
    /*35c6*/ r7 = r19[r23] === r8;
    /*35d6*/ vm_catch_pop(18);
    /*35da*/ goto_L_35df();

L_35df: ;
    /*35df*/ return r9;
    /*35e5*/ r30 = "childNodes";
    /*35e5*/ r8 = r12[r30];
    /*35f3*/ r14 = r8[r33];

L_3603: ;
    /*3603*/ r7 = !r13;
    /*3611*/ r19 = "self";
    /*3611*/ vm_throw_reference_error(19, 5, 225);
    /*3619*/ goto_L_3624();

L_3624: ;
    /*3632*/ r30 = "childNodes";
    /*3640*/ goto_L_3654();
    /*364b*/ goto_L_3654();

L_3654: ;
    /*3654*/ r15 = null;
    /*3662*/ r31 = "contentWindow";
    /*3670*/ goto_L_367e();
    /*3675*/ r7 = null;
    /*3675*/ goto_L_367e();

L_367e: ;
    /*367e*/ r13 = r7;
    /*367e*/ goto_L_3603();
    /*3687*/ return r9;
    /*368d*/ r21 = "win";
    /*368d*/ vm_member_assign(21, 224, 9, 5, 13, 21, 7);
    /*36ab*/ r16 = r33;
    /*36ab*/ goto_L_36b9();
    /*36b4*/ goto_L_35df();

L_36b9: ;
    /*36cf*/ r8 = r9.win;
    /*36dd*/ r17 = r64(r8);

L_36f5: ;
    /*36f5*/ r7 = r16++;
    /*36f5*/ goto_L_36b9();
    /*36fe*/ r21 = "win";
    /*36fe*/ vm_member_assign(21, 224, 9, 5, 17, 21, 7);
    /*370e*/ goto_L_36f5();
}

