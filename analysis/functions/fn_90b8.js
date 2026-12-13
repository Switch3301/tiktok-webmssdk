function fn_90b8() {
    /*90b8*/ r29 = 0;
    /*90b8*/ r30 = 2;
    /*90c0*/ r31 = 5;
    /*90c0*/ r32 = 1;
    /*90c8*/ r33 = 64;
    /*90c8*/ r34 = 128;
    /*90d0*/ r35 = 50;
    /*90d0*/ r36 = 16;
    /*90d8*/ r37 = 4;
    /*90d8*/ r38 = 8;
    /*90e0*/ r39 = 32;
    /*90e5*/ r66 = 0.5;
    /*90eb*/ vm_parent_scope_dual_access(1, 1, 1078, 79, 1079, 78);
    /*90f7*/ vm_parent_scope_dual_access(1, 1, 1077, 81, 1074, 80);
    /*9103*/ vm_parent_scope_dual_access(1, 1, 1080, 83, 1075, 82);
    /*910f*/ vm_parent_scope_dual_access(1, 1, 1081, 85, 936, 84);
    /*911b*/ vm_parent_scope_dual_access(1, 1, 1076, 87, 1082, 86);
    /*913c*/ r10 = r79(r80, r30);
    /*914c*/ r11 = r79(r81, r31, true);
    /*916c*/ return undefined;
    /*917e*/ r14 = "kFakeOperations";
    /*918c*/ goto_L_9197();

L_9197: ;
    /*9197*/ r15 = "isTrusted";
    /*91c1*/ goto_L_91ca();

L_91ca: ;
    /*91e0*/ r16 = "kUntrusted";
    /*91ee*/ goto_L_91f9();

L_91f9: ;
    /*9229*/ r18 = "kNoMove";
    /*9237*/ goto_L_925a();

L_925a: ;
    /*928a*/ r19 = "kMoveFast";
    /*9298*/ goto_L_92a3();

L_92a3: ;
    /*92a3*/ goto_L_925a();
    /*92b4*/ r20 = "kNoClickTouch";
    /*92c2*/ goto_L_92cd();

L_92cd: ;
    /*92cd*/ r17 = "length";
    /*92f1*/ r12 = r32 | r33 | r34 | r30 | r36 | r37 | r38;
    /*92f1*/ r8 = r29 | r84[r14] | r84[r16] | r84[r18] | r84[r19] | r84[r20];
    /*92fd*/ r21 = "kNoKeyboardEvent";
    /*930b*/ r9 = r8 | r84[r21];
    /*930b*/ goto_L_932e();
    /*9316*/ r7 = r11[r29] > r66;

L_932e: ;
    /*932e*/ r23 = "ubcode";
    /*932e*/ vm_member_assign(23, 531, 87, 1, 9, 23, 7);
    /*934a*/ r24 = "";
    /*9358*/ r25 = "encodedUbcode";
    /*9358*/ r7 = r88(r24 + r9);
    /*9368*/ r26 = "toString";
    /*9368*/ vm_member_assign(7, 26, 87, 5, 204, 7, 25);
    /*9378*/ r13 = r12[r26].call(r12, r39);
    /*93c6*/ goto_L_93d1();

L_93d1: ;
    /*93d1*/ goto_L_932e();
    /*93e4*/ goto_L_9411();

L_9411: ;
    /*9411*/ return "00" + r13;
    /*9427*/ goto_L_9432();

L_9432: ;
    /*9432*/ goto_L_9411();
}

