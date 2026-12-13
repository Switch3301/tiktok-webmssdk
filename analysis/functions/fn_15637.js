function fn_15637() {
    /*15637*/ r37 = undefined;
    /*15637*/ r38 = undefined;
    /*1563d*/ r26 = 1;
    /*1563d*/ r27 = 2;
    /*15645*/ r28 = fn_15751/*heap=20*/;
    /*15653*/ r13 = "Object";
    /*15653*/ r16 = "getOwnPropertyNames";
    /*15653*/ vm_throw_reference_error(72, 5, 601, 16, 1, 13);
    /*15661*/ r13 = "Object";
    /*1566f*/ r14 = "window";
    /*1566f*/ r12 = r13[r16].call(r13, r14);
    /*1567f*/ r37 = -r26;
    /*15685*/ r17 = "forEach";
    /*15685*/ r38 = -r26;
    /*15691*/ r7 = r12[r17].call(r12, r28);
    /*156a1*/ r8 = {};
    /*156a1*/ r7 = {};
    /*156a7*/ r19 = "a";
    /*156a7*/ r20 = "b";
    /*156a7*/ vm_decode_dual_key(67, 788, 20, 3, 3, 19);
    /*156b5*/ r22 = "test";
    /*156b5*/ vm_decode_defprop(7, 3, 20, 38, 19, 22, 37, 205);
    /*156c7*/ r15 = "HTMLMediaElement";
    /*156d5*/ r23 = "prototype";
    /*156e3*/ r24 = "play";
    /*156e3*/ r10 = r15[r23][r24];
    /*156f1*/ r25 = "toString";
    /*156f1*/ r11 = r10[r25];
    /*156ff*/ r10 = r11.call(r10, );
    /*15707*/ r9 = r36[r22].call(r36, r10);
    /*15719*/ goto_L_1572b();
    /*15722*/ r9 = r27;
    /*15722*/ goto_L_1572b();

L_1572b: ;
    /*1572b*/ r21 = "c";
    /*1572b*/ vm_decode_defprop(21, 9, 7, 789, 5, 21);
    /*15739*/ r18 = "data";
    /*15739*/ vm_decode_defprop(18, 7, 8, 83, 5, 18);
    /*15747*/ return r8;
}

