function fn_bb64() {
    /*bb64*/ r56 = 5;
    /*bb64*/ r57 = 0;
    /*bb6c*/ r58 = 4;
    /*bb6c*/ r59 = 1;
    /*bb74*/ r60 = 2;
    /*bb74*/ r61 = 3;
    /*bb7c*/ vm_parent_scope_dual_access(2, 2, 935, 169, 936, 168);
    /*bb88*/ vm_parent_scope_dual_access(2, 2, 914, 171, 934, 170);
    /*bb94*/ r20 = "navigator";
    /*bb94*/ r22 = "userAgent";
    /*bb94*/ vm_throw_reference_error(21, 1, 22, 22, 1, 20);
    /*bba2*/ r23 = "toLowerCase";
    /*bba2*/ r8 = r20[r22];
    /*bbb0*/ r7 = r8[r23];
    /*bbb0*/ r9 = r7.call(r8, );
    /*bbbe*/ r20 = "navigator";
    /*bbbe*/ r24 = "platform";
    /*bbbe*/ vm_throw_reference_error(21, 1, 112, 24, 1, 20);
    /*bbda*/ r10 = r20[r24].toLowerCase();
    /*bbe8*/ r25 = "android";
    /*bbf4*/ r26 = "linux";
    /*bbf4*/ r12 = r25;
    /*bc00*/ r27 = "iphone";
    /*bc00*/ r13 = r26;
    /*bc0c*/ r28 = "ipad";
    /*bc0c*/ r14 = r27;
    /*bc18*/ r29 = "ipod";
    /*bc18*/ r15 = r28;
    /*bc24*/ r16 = r29;
    /*bc30*/ r31 = "macintosh";
    /*bc3e*/ r8 = r9.indexOf(r31);
    /*bc58*/ return true;
    /*bc70*/ r7 = r10.indexOf(r13);
    /*bc8a*/ goto_L_bcc1();
    /*bca1*/ r33 = "windows";
    /*bca1*/ r7 = r9.indexOf(r33);

L_bcc1: ;
    /*bcc1*/ r11 = r7 >= r57;
    /*bcdb*/ r7 = r10.indexOf("win");
    /*bd03*/ r32 = "mac_powerpc)";
    /*bd03*/ r7 = r9.indexOf(r32);
    /*bd13*/ goto_L_bd1e();

L_bd1e: ;
    /*bd28*/ goto_L_bd59();
    /*bd3f*/ r7 = r9.indexOf(r12);

L_bd59: ;
    /*bd59*/ goto_L_bcc1();
    /*bd5e*/ goto_L_bd8f();
    /*bd75*/ r7 = r9.indexOf(r13);

L_bd8f: ;
    /*bd8f*/ goto_L_bd59();
    /*bd94*/ goto_L_bdc5();
    /*bdab*/ r7 = r9.indexOf(r14);

L_bdc5: ;
    /*bdc5*/ goto_L_bd8f();
    /*bdd8*/ r35 = "x11";
    /*bdd8*/ r7 = r9.indexOf(r35);
    /*bde8*/ goto_L_bdf3();

L_bdf3: ;
    /*be0b*/ r34 = "cros";
    /*be0b*/ r7 = r9.indexOf(r34);
    /*be1b*/ goto_L_be26();

L_be26: ;
    /*be30*/ goto_L_be42();
    /*be39*/ goto_L_be42();

L_be42: ;
    /*be42*/ goto_L_bdc5();
    /*be55*/ r37 = "fxios";
    /*be55*/ r7 = r9.indexOf(r37);
    /*be65*/ goto_L_be70();

L_be70: ;
    /*be88*/ r36 = "crios";
    /*be88*/ r7 = r9.indexOf(r36);
    /*be98*/ goto_L_bea3();

L_bea3: ;
    /*bebb*/ r7 = r9.indexOf(r16);
    /*becb*/ goto_L_bed0();

L_bed0: ;
    /*bee8*/ r7 = r9.indexOf(r15);
    /*bef8*/ goto_L_befd();

L_befd: ;
    /*bf13*/ goto_L_bf18();

L_bf18: ;
    /*bf22*/ return true;
    /*bf3a*/ r8 = r10.indexOf("mac");
    /*bf66*/ goto_L_bf6b();

L_bf6b: ;
    /*bf81*/ goto_L_bf86();

L_bf86: ;
    /*bf9e*/ r39 = "pike";
    /*bf9e*/ r7 = r10.indexOf(r39);
    /*bfae*/ goto_L_bfb9();

L_bfb9: ;
    /*bfd5*/ r7 = r10.indexOf(r12);
    /*bfe5*/ goto_L_bfea();

L_bfea: ;
    /*bff8*/ return true;
    /*c010*/ r38 = "win";
    /*c010*/ r7 = r10.indexOf(r38);
    /*c03c*/ goto_L_c041();

L_c041: ;
    /*c057*/ goto_L_c05c();

L_c05c: ;
    /*c074*/ r7 = r10.indexOf(r14);
    /*c084*/ goto_L_c089();

L_c089: ;
    /*c0a5*/ r7 = r10.indexOf(r16);
    /*c0b5*/ goto_L_c0ba();

L_c0ba: ;
    /*c0d6*/ r7 = r10.indexOf(r15);
    /*c0e6*/ goto_L_c0eb();

L_c0eb: ;
    /*c0f9*/ return true;
    /*c10f*/ r41 = "firefox/";
    /*c11d*/ r8 = r9.indexOf(r41);
    /*c145*/ r7 = r10.indexOf(r16);
    /*c155*/ goto_L_c15a();

L_c15a: ;
    /*c18a*/ r7 = r10.indexOf(r15);
    /*c19a*/ goto_L_c19f();

L_c19f: ;
    /*c1bb*/ r7 = r10.indexOf(r14);
    /*c1cb*/ goto_L_c1d0();

L_c1d0: ;
    /*c1ec*/ r40 = "mac";
    /*c1ec*/ r7 = r10.indexOf(r40);
    /*c1fc*/ goto_L_c207();

L_c207: ;
    /*c223*/ r7 = r10.indexOf(r13);
    /*c233*/ goto_L_c238();

L_c238: ;
    /*c246*/ goto_L_c27d();
    /*c25d*/ r42 = "opera/";
    /*c25d*/ r7 = r9.indexOf(r42);

L_c27d: ;
    /*c27d*/ r48 = "slardarErrs";
    /*c27d*/ r17 = r7 >= r57;
    /*c289*/ r8 = r168(r169, r170[r48]);
    /*c2a9*/ r18 = r8.toLowerCase();
    /*c2b5*/ r49 = "data";
    /*c2b5*/ r7 = r171(false);
    /*c2c5*/ r50 = "gpu";
    /*c2d3*/ r23 = "toLowerCase";
    /*c2d3*/ r8 = r7[r49][r50];
    /*c2e1*/ r19 = r8[r23].call(r8, );
    /*c309*/ goto_L_c340();
    /*c320*/ r45 = "chrome/";
    /*c320*/ r7 = r9.indexOf(r45);

L_c340: ;
    /*c340*/ goto_L_c27d();
    /*c353*/ r44 = " opt/";
    /*c353*/ r8 = r9.indexOf(r44);
    /*c363*/ goto_L_c368();

L_c368: ;
    /*c380*/ r43 = " opr/";
    /*c380*/ r7 = r9.indexOf(r43);
    /*c390*/ goto_L_c39b();

L_c39b: ;
    /*c3a9*/ goto_L_c3e0();
    /*c3c0*/ r46 = "trident/";
    /*c3c0*/ r7 = r9.indexOf(r46);

L_c3e0: ;
    /*c3e0*/ goto_L_c340();
    /*c3e5*/ goto_L_c3f7();
    /*c3ee*/ goto_L_c3f7();

L_c3f7: ;
    /*c3f7*/ goto_L_c3e0();
    /*c3fc*/ r30 = "indexOf";
    /*c40a*/ r47 = "msie";
    /*c40a*/ r7 = r9[r30].call(r9, r47);
    /*c41a*/ goto_L_c425();

L_c425: ;
    /*c42f*/ r8 = r58;

L_c445: ;
    /*c445*/ return r8 === r17;
    /*c44b*/ r7 = r57 !== r17;

L_c461: ;
    /*c46b*/ r21 = "window";
    /*c46b*/ r51 = "chrome";
    /*c46b*/ vm_throw_reference_error(84, 5, 625, 51, 1, 21);

L_c489: ;
    /*c497*/ r8 = r59 === r17;
    /*c497*/ goto_L_c4a2();

L_c4a2: ;
    /*c4a2*/ r7 = r8;
    /*c4b0*/ r20 = "navigator";
    /*c4b0*/ r52 = "vendor";
    /*c4b0*/ vm_throw_reference_error(21, 1, 119, 52, 5, 20);
    /*c4cc*/ r7 = r20[r52].toString();
    /*c4e8*/ r7 = r7.indexOf("Google");
    /*c4f8*/ goto_L_c503();

L_c503: ;
    /*c503*/ goto_L_c489();
    /*c51a*/ r7 = r18.indexOf("chrome");
    /*c52a*/ goto_L_c535();

L_c535: ;
    /*c535*/ goto_L_c461();
    /*c546*/ goto_L_c54b();

L_c54b: ;
    /*c56f*/ goto_L_c578();

L_c578: ;
    /*c578*/ goto_L_c445();
}

