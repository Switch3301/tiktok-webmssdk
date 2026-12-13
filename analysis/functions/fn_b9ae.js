function fn_b9ae() {
    /*b9ae*/ r23 = 0;
    /*b9ae*/ r24 = 1;
    /*b9b6*/ r10 = "navigator";
    /*b9b6*/ r12 = "userAgent";
    /*b9b6*/ vm_throw_reference_error(21, 1, 22, 12, 1, 10);
    /*b9c4*/ r13 = "toLowerCase";
    /*b9c4*/ r7 = r10[r12];
    /*b9d2*/ r7 = r7[r13].call(r7, );
    /*b9e0*/ r14 = "indexOf";
    /*b9e0*/ r8 = r7[r14];
    /*b9ee*/ r15 = "electron";
    /*b9ee*/ r7 = r8.call(r7, r15);
    /*ba0e*/ return false;
    /*ba18*/ r7 = "window";
    /*ba2e*/ r11 = "window";
    /*ba2e*/ r16 = "location";
    /*ba2e*/ vm_throw_reference_error(84, 5, 147, 16, 1, 11);
    /*ba3c*/ r17 = "href";
    /*ba4a*/ r9 = r11[r16][r17];
    /*ba56*/ r14 = "indexOf";
    /*ba64*/ r18 = "file";
    /*ba64*/ r8 = r9[r14].call(r9, r18);
    /*ba84*/ r7 = false;
    /*ba84*/ return r7;
    /*ba8e*/ r11 = "window";
    /*ba8e*/ r16 = "location";
    /*ba8e*/ vm_throw_reference_error(84, 5, 147, 16, 1, 11);
    /*ba9c*/ r17 = "href";
    /*baaa*/ r7 = r11[r16][r17];
    /*baaa*/ goto_L_bab5();

L_bab5: ;
    /*babf*/ r11 = "window";
    /*babf*/ r16 = "location";
    /*babf*/ vm_throw_reference_error(84, 5, 147, 16, 1, 11);
    /*bacd*/ goto_L_bad8();

L_bad8: ;
    /*bae2*/ r7 = true;
    /*bae2*/ return r7;
    /*baec*/ r20 = "^https?:\\/\\/([0-9]{1,3}(\\.[0-9]{1,3}){3}|[a-f0-9]{1,4}(:[a-f0-9]{1,4}){7})";
    /*baec*/ r21 = "";
    /*baec*/ vm_decode_dual_key(640, 6, 21, 3, 3, 20);
    /*bafa*/ vm_build_regexp(20, 7, 21);
    /*bb10*/ r8 = r7.test(r9);
    /*bb10*/ goto_L_bb1d();

L_bb1d: ;
    /*bb41*/ r8 = r9.indexOf("http://localhost");
    /*bb4b*/ goto_L_bb56();

L_bb56: ;
}

