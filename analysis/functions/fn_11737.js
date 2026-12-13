function fn_11737() {
    /*11737*/ r12 = ARGS[0];
    /*11737*/ r13 = ARGS[1];
    /*1173f*/ r34 = 1;
    /*1173f*/ r35 = 0;
    /*11747*/ r36 = 255;
    /*11751*/ r27 = "length";
    /*11751*/ vm_parent_scope_access(3, 27, 2, 965, 7, 45);
    /*1175e*/ r7 = r13[r27];
    /*1175e*/ r14 = r7;
    /*1176a*/ r23 = "ArrayBuffer";
    /*11778*/ r15 = new r23(r7 + r34);
    /*11780*/ r24 = "Uint8Array";
    /*11780*/ r16 = new r24(r15);
    /*1178e*/ r18 = r35;
    /*11798*/ goto_L_1179d();

L_1179d: ;
    /*117b3*/ r7 = r13[r18];
    /*117c3*/ r9 = r35;
    /*117cf*/ r17 = r9 ^ r13[r18];
    /*117d7*/ goto_L_117dc();

L_117dc: ;
    /*117dc*/ r10 = r18++;
    /*117dc*/ goto_L_1179d();
    /*117e5*/ r8 = r36;
    /*117f3*/ r25 = "Math";
    /*117f3*/ r28 = "floor";
    /*117f3*/ vm_throw_reference_error(31, 1, 34, 28, 1, 25);
    /*11801*/ r7 = r25[r28];
    /*11801*/ r11 = r36;
    /*1180d*/ r25 = "Math";
    /*1180d*/ r29 = "random";
    /*1180d*/ vm_throw_reference_error(31, 1, 32, 29, 3, 25);
    /*1181b*/ r25 = "Math";
    /*11829*/ r9 = r25[r29].call(r25, );
    /*11831*/ r25 = "Math";
    /*11831*/ r9 = r11 * r9;
    /*1183f*/ r10 = r7.call(r25, r9);
    /*1184f*/ r19 = r36 & r10;
    /*1185b*/ r7 = "String".fromCharCode;
    /*11869*/ r31 = "apply";
    /*11869*/ r8 = r7[r31];
    /*11877*/ r20 = r8.call(r7, null, r16);
    /*11897*/ r7 = "String".fromCharCode(r19);
    /*118a7*/ r32 = "";
    /*118a7*/ r21 = r44(r7, r20);
    /*118b9*/ r22 = r32;
    /*118b9*/ r10 = r22;
    /*118c3*/ r26 = "String";
    /*118c3*/ r30 = "fromCharCode";
    /*118c3*/ vm_throw_reference_error(37, 3, 38, 30, 3, 26);
    /*118d1*/ r26 = "String";
    /*118df*/ r7 = r26[r30].call(r26, r12);
    /*118ef*/ r9 = r10 + r7;
    /*11909*/ r10 = "String".fromCharCode(r19);
    /*11927*/ r7 = r45(r9 + r10 + r21, "s1");
    /*11939*/ return r7;
    /*1193f*/ r8 = ARGS[0];
    /*1193f*/ r15 = 0;
    /*11961*/ r10 = "X-MS-PAYLOAD";
    /*1197d*/ goto_L_11998();

L_11998: ;
    /*11998*/ r11 = fn_119d5(r15, r15, r8[r10]);
    /*11998*/ return r11;
    /*119aa*/ r7 = r25(r8[r10]);
    /*119ba*/ goto_L_119d0();
    /*119cb*/ goto_L_119d0();

L_119d0: ;
    /*119d0*/ goto_L_11998();
}

