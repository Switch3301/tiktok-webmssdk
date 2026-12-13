function fn_9437() {
    /*9437*/ r21 = 0;
    /*9437*/ r22 = fn_95de/*heap=27*/;
    /*9443*/ vm_parent_scope_dual_access(1, 1, 1080, 43, 1078, 42);
    /*944f*/ r14 = "document";
    /*944f*/ vm_parent_scope_access(14, 1, 25, 1084, 44, 1);
    /*945c*/ r7 = r14;

L_946a: ;
    /*946a*/ return undefined;
    /*9470*/ r14 = "document";
    /*9470*/ r16 = "addEventListener";
    /*9470*/ vm_throw_reference_error(25, 1, 295, 16, 5, 14);
    /*947e*/ goto_L_9489();

L_9489: ;
    /*9493*/ r28 = 38068;
    /*949e*/ r14 = "document";
    /*949e*/ r7 = r14;
    /*94b4*/ vm_catch_pop(13);
    /*94b8*/ goto_L_94bd();

L_94bd: ;
    /*94bd*/ r9 = r22();
    /*94c5*/ r7 = !r43;
    /*94d3*/ r14 = "document";
    /*94d3*/ r17 = "createEvent";
    /*94d3*/ vm_throw_reference_error(25, 1, 392, 17, 1, 14);
    /*94e1*/ r14 = "document";
    /*94e1*/ r8 = r14[r17];
    /*94ef*/ r18 = "TouchEvent";
    /*94ef*/ r7 = r8.call(r14, r18);
    /*94ff*/ r7 = true;
    /*94ff*/ r42 = r7;
    /*9509*/ goto_L_950e();

L_950e: ;
    /*950e*/ goto_L_94bd();
    /*9513*/ r14 = "document";
    /*9513*/ r17 = "createEvent";
    /*9513*/ vm_throw_reference_error(25, 1, 392, 17, 1, 14);
    /*9521*/ goto_L_952c();

L_952c: ;
    /*9550*/ r11 = "Object".keys(r44);
    /*9560*/ goto_L_9565();

L_9565: ;
    /*9589*/ r12 = r11[r21];
    /*95b3*/ r7 = "document".addEventListener(r12, r44[r12], r9);
    /*95c1*/ goto_L_95c6();

L_95c6: ;
    /*95c6*/ goto_L_9565();
    /*95d9*/ goto_L_946a();
}

