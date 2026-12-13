function fn_1572() {
    /*1572*/ r21 = 0;
    /*157d*/ r15 = "createElement";
    /*157d*/ r7 = "document"[r15];
    /*158b*/ r14 = "document";
    /*158b*/ r16 = "canvas";
    /*158b*/ vm_throw_reference_error(25, 1, 98, 16, 1, 14);
    /*1599*/ r9 = r7.call(r14, r16);
    /*1599*/ r10 = null;
    /*15a7*/ r8 = {};
    /*15a7*/ r7 = true;
    /*15af*/ r17 = "stencil";
    /*15af*/ vm_decode_defprop(17, 7, 8, 99, 1, 17);
    /*15bd*/ r11 = r8;
    /*15bd*/ goto_L_15c6();

L_15c6: ;
    /*15c6*/ r24 = 5627;
    /*15d1*/ r18 = "getContext";
    /*15d1*/ r8 = r9[r18];
    /*15df*/ r19 = "webgl";
    /*15df*/ r7 = r8.call(r9, r19, r11);
    /*15fb*/ vm_catch_pop(12);
    /*15ff*/ goto_L_1604();

L_1604: ;
    /*1620*/ r20 = "experimental-webgl";
    /*1620*/ r7 = r9.getContext(r20, r11);
    /*1632*/ goto_L_1637();

L_1637: ;
    /*1637*/ r10 = r7;
    /*163d*/ goto_L_1604();

L_1642: ;
    /*1650*/ r30 = 5763;
    /*165b*/ r18 = "getContext";
    /*1669*/ r19 = "webgl";
    /*1669*/ r7 = r9[r18].call(r9, r19);
    /*1683*/ vm_catch_pop(13);
    /*1687*/ goto_L_1642();
    /*169a*/ r7 = r9.getContext("experimental-webgl");
    /*16aa*/ goto_L_16af();

L_16af: ;
    /*16b5*/ goto_L_1642();
    /*16ba*/ goto_L_16c3();

L_16c3: ;
    /*16c3*/ return null;
}

