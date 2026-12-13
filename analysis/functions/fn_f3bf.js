function fn_f3bf() {
    /*f3bf*/ r8 = ARGS[0];
    /*f3c4*/ r12 = "location";
    /*f3c4*/ r13 = "href";
    /*f3c4*/ vm_throw_reference_error(147, 1, 247, 13, 1, 12);
    /*f3e0*/ r14 = "origin";
    /*f3e0*/ r7 = new "URL"(r12[r13]);
    /*f3ee*/ r9 = r7[r14];
    /*f3ee*/ goto_L_f3f9();

L_f3f9: ;
    /*f3f9*/ r22 = 62488;
    /*f404*/ r11 = "URL";
    /*f404*/ r7 = new r11(r8);
    /*f412*/ return r7;
    /*f418*/ vm_catch_pop(10);
    /*f42a*/ r16 = "//";
    /*f42a*/ r7 = r8.startsWith(r16);
    /*f450*/ r17 = "https:";
    /*f45e*/ r7 = new "URL"(r17 + r8);
    /*f46c*/ goto_L_f499();
    /*f471*/ r15 = "startsWith";
    /*f47f*/ r18 = "/";
    /*f47f*/ r7 = r8[r15].call(r8, r18);

L_f499: ;
    /*f499*/ return r7;
    /*f49f*/ r11 = "URL";
    /*f49f*/ vm_throw_reference_error(11, 1, 236);
    /*f4a7*/ r7 = new r11(r8, r9);
    /*f4b1*/ goto_L_f4e3();
    /*f4d0*/ r7 = new "URL"("https://" + r8);
    /*f4de*/ goto_L_f4e3();

L_f4e3: ;
    /*f4e3*/ goto_L_f499();
}

