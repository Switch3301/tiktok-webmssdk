function fn_c57d() {
    /*c57d*/ r10 = ARGS[0];
    /*c57d*/ r11 = ARGS[1];
    /*c585*/ r13 = 16;
    /*c585*/ r14 = 65535;
    /*c5cf*/ r9 = r14 & r11;
    /*c5f9*/ r8 = r17.envcode << r13;
    /*c5f9*/ r7 = r10 >> r13 & r14 ^ r11 >> r13 & r14 ^ (r14 & r10 ^ r9) | r8;
    /*c607*/ return r7;
    /*c60d*/ r18 = 1000;
    /*c613*/ r20 = 2147483648 /* 0x80000000 */;
    /*c619*/ r12 = "Math";
    /*c619*/ r14 = "floor";
    /*c619*/ vm_throw_reference_error(31, 1, 34, 14, 1, 12);
    /*c627*/ r12 = "Math";
    /*c627*/ r7 = r12[r14];
    /*c635*/ r15 = "abs";
    /*c635*/ r8 = r12[r15];
    /*c643*/ r9 = r18;
    /*c64f*/ r16 = "now";
    /*c65d*/ r13 = "Date";
    /*c65d*/ r10 = "Date"[r16].call(r13, );
    /*c66b*/ r12 = "Math";
    /*c66b*/ r17 = "random";
    /*c66b*/ vm_throw_reference_error(31, 1, 32, 17, 3, 12);
    /*c679*/ r12 = "Math";
    /*c687*/ r11 = r12[r17].call(r12, );
    /*c68f*/ r10 = r10 + r11;
    /*c6ab*/ r11 = "Math".random();
    /*c6d1*/ r8 = r8.call("Math", r18 * (r10 + r11) % r20);
    /*c6e1*/ r7 = r7.call("Math", r8);
    /*c6f1*/ return r7;
}

