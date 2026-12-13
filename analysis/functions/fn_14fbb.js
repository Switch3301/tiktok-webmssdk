function fn_14fbb() {
    /*14fbb*/ r16 = 2;
    /*14fbb*/ r17 = 0;
    /*14fc3*/ r18 = 1;
    /*14fcd*/ r11 = "object";
    /*14fcd*/ r7 = r11;
    /*14fd9*/ r10 = "navigator";
    /*14fd9*/ r12 = "connection";
    /*14fd9*/ vm_throw_reference_error(21, 1, 308, 12, 1, 10);
    /*14fe7*/ r8 = r29(r10[r12]);
    /*14ff7*/ r11 = "object";
    /*1500f*/ r15 = "data";
    /*1500f*/ r7 = {};
    /*15019*/ vm_define_property(15, 7, 16);
    /*15021*/ goto_L_15062();
    /*15026*/ r7 = {};
    /*15026*/ r8 = r17;
    /*1502e*/ r10 = "navigator";
    /*1502e*/ r12 = "connection";
    /*1502e*/ vm_throw_reference_error(21, 1, 308, 12, 1, 10);
    /*1503c*/ r14 = "rtt";
    /*1504a*/ r9 = r10[r12][r14];
    /*1504a*/ r8 = r17 === r9;

L_15062: ;
    /*15062*/ return r7;
    /*15068*/ r13 = "number";
    /*15068*/ r7 = r13;
    /*15074*/ r10 = "navigator";
    /*15074*/ r12 = "connection";
    /*15074*/ vm_throw_reference_error(21, 1, 308, 12, 1, 10);
    /*15082*/ r14 = "rtt";
    /*1509c*/ r13 = "number";
    /*1509c*/ r7 = r13 != r10[r12][r14];
    /*150aa*/ goto_L_150af();

L_150af: ;
    /*150b9*/ goto_L_150cb();
    /*150c2*/ r8 = r16;
    /*150c2*/ goto_L_150cb();

L_150cb: ;
    /*150cb*/ r15 = "data";
    /*150cb*/ vm_decode_defprop(15, 8, 7, 83, 5, 15);
    /*150d9*/ goto_L_15062();
}

