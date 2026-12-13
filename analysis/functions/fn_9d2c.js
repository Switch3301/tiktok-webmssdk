function fn_9d2c() {
    /*9d2c*/ r24 = 0;
    /*9d2c*/ r25 = 1;
    /*9d34*/ r26 = 91;
    /*9d3e*/ r7 = r24 === r35;
    /*9d54*/ r35 = -r25;
    /*9d5a*/ r13 = "navigator";
    /*9d5a*/ r15 = "userAgent";
    /*9d5a*/ vm_throw_reference_error(21, 1, 22, 15, 1, 13);
    /*9d68*/ r16 = "toLowerCase";
    /*9d68*/ r7 = r13[r15];
    /*9d76*/ r8 = r7[r16].call(r7, );
    /*9d84*/ r17 = "match";
    /*9d84*/ r9 = r8[r17];
    /*9d92*/ r18 = "chrome\\/\\d+\\.";
    /*9d92*/ r19 = "gi";
    /*9d92*/ vm_decode_dual_key(551, 552, 19, 1, 3, 18);
    /*9da0*/ vm_build_regexp(18, 7, 19);
    /*9da8*/ r10 = r9.call(r8, r7);

L_9dba: ;
    /*9dc6*/ return r25 === r35;
    /*9dcc*/ r31 = 40525;
    /*9dd7*/ r7 = r10[r24];
    /*9de5*/ r21 = "chrome/";
    /*9df3*/ r8 = r7.replace(r21, "");
    /*9e05*/ r20 = "replace";
    /*9e05*/ r9 = r8[r20];
    /*9e13*/ r23 = ".";
    /*9e13*/ r22 = "";
    /*9e13*/ vm_decode_dual_key(555, 6, 22, 3, 1, 23);
    /*9e21*/ r14 = "parseInt";
    /*9e21*/ r11 = r9.call(r8, r23, r22);
    /*9e33*/ r8 = r14(r11);
    /*9e33*/ r7 = r8 >= r26;
    /*9e4d*/ vm_catch_pop(12);
    /*9e51*/ goto_L_9dba();
    /*9e56*/ goto_L_9e5f();

L_9e5f: ;
    /*9e5f*/ goto_L_9dba();
}

