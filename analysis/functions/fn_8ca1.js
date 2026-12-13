function fn_8ca1() {
    /*8ca1*/ r9 = ARGS[0];
    /*8ca1*/ r10 = ARGS[1];
    /*8ca9*/ r30 = 0;
    /*8ca9*/ r31 = 1;
    /*8cb1*/ r32 = 2;
    /*8cc9*/ r28 = "pageY";
    /*8cc9*/ r8 = r9[r28];
    /*8cd7*/ r25 = "screenY";
    /*8ce5*/ r7 = r8 == r9[r25];

L_8cf5: ;
    /*8cf5*/ return undefined;
    /*8cfb*/ r14 = "document";
    /*8cfb*/ r17 = "activeElement";
    /*8cfb*/ vm_throw_reference_error(25, 1, 516, 17, 5, 14);
    /*8d09*/ r18 = "srcElement";

L_8d2f: ;
    /*8d39*/ r12 = "outerHeight";
    /*8d45*/ r13 = "innerHeight";
    /*8d51*/ r8 = r12 - r13;
    /*8d59*/ r7 = r31 >= r8;
    /*8d59*/ goto_L_8d64();

L_8d64: ;
    /*8d6e*/ r11 = "navigator";
    /*8d6e*/ r15 = "userAgentData";
    /*8d6e*/ vm_throw_reference_error(21, 1, 518, 15, 3, 11);
    /*8d7c*/ r16 = "mobile";
    /*8d8a*/ goto_L_8d95();

L_8d95: ;
    /*8d9f*/ r7 = undefined;
    /*8d9f*/ r8 = undefined;
    /*8da9*/ r11 = "navigator";
    /*8da9*/ r15 = "userAgentData";
    /*8da9*/ vm_throw_reference_error(21, 1, 518, 15, 3, 11);
    /*8dc5*/ goto_L_8dca();

L_8dca: ;
    /*8dd4*/ r27 = "clientY";
    /*8dee*/ goto_L_8df3();

L_8df3: ;
    /*8df3*/ goto_L_8d2f();
    /*8df8*/ r26 = "clientX";
    /*8e12*/ goto_L_8e17();

L_8e17: ;
    /*8e21*/ r25 = "screenY";
    /*8e3b*/ goto_L_8e40();

L_8e40: ;
    /*8e4a*/ r24 = "screenX";
    /*8e64*/ goto_L_8e69();

L_8e69: ;
    /*8e73*/ r23 = "y";
    /*8e8d*/ goto_L_8e92();

L_8e92: ;
    /*8e9c*/ r22 = "x";
    /*8eb6*/ goto_L_8ebb();

L_8ebb: ;
    /*8ec5*/ r20 = "click";
    /*8ec5*/ r8 = r20;
    /*8ed1*/ r21 = "type";
    /*8edf*/ r7 = r8 === r9[r21];
    /*8edf*/ goto_L_8eea();

L_8eea: ;
    /*8ef4*/ r14 = "document";
    /*8ef4*/ r17 = "activeElement";
    /*8ef4*/ vm_throw_reference_error(25, 1, 516, 17, 5, 14);
    /*8f02*/ r19 = "target";
    /*8f1e*/ goto_L_8f23();

L_8f23: ;
    /*8f2d*/ r65 = r32;
    /*8f2d*/ goto_L_8f36();

L_8f36: ;
    /*8f36*/ goto_L_8cf5();
    /*8f3b*/ r29 = "pageX";
    /*8f3b*/ r8 = r9[r29];
    /*8f57*/ r7 = r8 == r9.screenX;
    /*8f5f*/ goto_L_8f64();

L_8f64: ;
    /*8f6e*/ r10 = ARGS[0];
    /*8f6e*/ r24 = 0;
    /*8f76*/ vm_parent_scope_dual_access(1, 1, 1072, 34, 936, 33);
    /*8f82*/ vm_parent_scope_dual_access(1, 1, 1075, 36, 1073, 35);
    /*8f8e*/ vm_parent_scope_access(37, 1, 1077);
    /*8f95*/ r7 = r33(r10, r34);
    /*8fa5*/ r14 = "touchmove";
    /*8fb1*/ r15 = "type";
    /*8fcf*/ r35 = true;
    /*8fd9*/ r16 = "changedTouches";
    /*8fe7*/ r11 = r10[r16][r24];
    /*8fe7*/ goto_L_8ff2();

L_8ff2: ;
    /*8ff2*/ r7 = {};
    /*8ffc*/ r18 = "now";
    /*900a*/ r12 = "Date";
    /*900a*/ r8 = "Date"[r18].call(r12, );
    /*9018*/ r17 = "d";
    /*9018*/ vm_decode_defprop(17, 8, 7, 507, 3, 17);
    /*9026*/ r13 = "Math";
    /*9026*/ r20 = "floor";
    /*9026*/ vm_throw_reference_error(31, 1, 34, 20, 1, 13);
    /*9034*/ r21 = "clientX";
    /*9034*/ r9 = r13[r20];
    /*9050*/ r19 = "x";
    /*9050*/ r8 = r9.call("Math", r11[r21]);
    /*9060*/ r13 = "Math";
    /*9060*/ vm_throw_reference_error(8, 13, 19, 1, 31, 7);
    /*906e*/ r20 = "floor";
    /*906e*/ r9 = r13[r20];
    /*907c*/ r23 = "clientY";
    /*908a*/ r13 = "Math";
    /*908a*/ r8 = r9.call(r13, r11[r23]);
    /*909a*/ r22 = "y";
    /*909a*/ vm_decode_defprop(22, 8, 7, 510, 5, 22);
    /*90a8*/ r7 = r36(r37, r7);
    /*90a8*/ return undefined;
}

