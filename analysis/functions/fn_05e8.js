function fn_5e8() {
    /*05e8*/ r9 = "navigator";
    /*05e8*/ r16 = 0;
    /*05f3*/ r11 = "userAgent";
    /*05f3*/ r7 = r9[r11];
    /*0601*/ r12 = "toLowerCase";
    /*060f*/ r13 = "indexOf";
    /*060f*/ r7 = r7[r12].call(r7, );
    /*061d*/ r14 = "MSIE";
    /*061d*/ r8 = r7[r13];
    /*062b*/ r7 = r8.call(r7, r14);
    /*062b*/ r7 = r7 >= r16;
    /*0645*/ r10 = "document";
    /*0645*/ r15 = "documentMode";
    /*0645*/ vm_throw_reference_error(25, 1, 26, 15, 5, 10);
    /*065f*/ goto_L_668();

L_668: ;
    /*0668*/ return !!r10[r15];
}

