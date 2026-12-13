function fn_15f28() {
    /*15f2e*/ r23 = 1;
    /*15f2e*/ r24 = fn_1602c/*heap=14*/;
    /*15f3a*/ r32 = r24;
    /*15f3a*/ r31 = r23;
    /*15f44*/ goto_L_15f49();

L_15f49: ;
    /*15f49*/ r27 = 90125 /* 0x1600d */;
    /*15f54*/ r12 = "window";
    /*15f54*/ r13 = "Error";
    /*15f54*/ vm_throw_reference_error(84, 5, 35, 13, 1, 12);
    /*15f6a*/ r9 = new r12[r13]();
    /*15f70*/ r14 = "configurable";
    /*15f70*/ r7 = {};
    /*15f7a*/ r8 = false;
    /*15f86*/ r15 = "enumerable";
    /*15f86*/ r16 = "get";
    /*15f86*/ vm_decode_dual_key(539, 307, 16, 5, 5, 15);
    /*15f94*/ vm_define_property(7, 24, 16, 3, 15);
    /*15fa0*/ r10 = r7;
    /*15fac*/ r17 = "Object";
    /*15fac*/ r8 = "window"[r17];
    /*15fba*/ r18 = "defineProperty";
    /*15fc8*/ r19 = "stack";
    /*15fc8*/ r7 = r8[r18].call(r8, r9, r19, r10);
    /*15fdc*/ r12 = "window";
    /*15fdc*/ r20 = "console";
    /*15fdc*/ vm_throw_reference_error(84, 5, 91, 20, 3, 12);
    /*15fea*/ r21 = "debug";
    /*15fea*/ r7 = r12[r20];
    /*15ff8*/ r8 = r7[r21];
    /*15ff8*/ r7 = r8.call(r7, r9);
    /*16008*/ goto_L_16016();
    /*1600d*/ vm_catch_pop(11);
    /*16011*/ goto_L_16016();

L_16016: ;
    /*16020*/ return {};
}

