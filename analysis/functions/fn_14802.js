function fn_14802() {
    /*14802*/ r53 = 0;
    /*14802*/ r54 = 1;
    /*1480a*/ r55 = 2;
    /*1480a*/ r56 = 4;
    /*14812*/ r57 = 8;
    /*14812*/ r58 = 16;
    /*1481a*/ r59 = 32;
    /*1481a*/ r60 = 64;
    /*14822*/ vm_parent_scope_access(116, 1, 84012, 1009);
    /*14822*/ goto_L_1482c();

L_1482c: ;
    /*1482c*/ r63 = 84059 /* 0x1485b */;
    /*14837*/ r19 = "window";
    /*14837*/ r10 = r53;
    /*14843*/ r22 = "opera";
    /*14843*/ r8 = r19[r22];
    /*1485b*/ vm_catch_pop(18);
    /*1485f*/ r7 = {};
    /*14863*/ r48 = "data";
    /*14863*/ r8 = -r54;
    /*1486f*/ vm_define_property(48, 7, 8);
    /*14877*/ r50 = "err";
    /*14877*/ r8 = {};
    /*14881*/ r51 = "type";
    /*14881*/ r52 = "d_w_b";
    /*14881*/ vm_decode_dual_key(80, 818, 52, 5, 3, 51);
    /*1488f*/ r49 = "error";
    /*1488f*/ vm_decode_defprop(8, 5, 51, 52, 50, 49, 18, 92);
    /*148a1*/ return r7;
    /*148ad*/ r26 = "Opera";
    /*148b9*/ goto_L_148c7();
    /*148be*/ goto_L_148c7();

L_148c7: ;
    /*148c7*/ r11 = r53;
    /*148d3*/ r0 = "globalThis";
    /*148d3*/ r7 = "undefined";
    /*148df*/ r28 = "InstallTrigger";
    /*148df*/ r8 = null[r28];
    /*148ed*/ r27 = "undefined";
    /*148ed*/ vm_decode_key(8, 8, 27, 1, 27);
    /*148f9*/ r7 = r27 != r8;
    /*14909*/ r20 = "navigator";
    /*14909*/ r23 = "userAgent";
    /*14909*/ vm_throw_reference_error(21, 1, 22, 23, 1, 20);
    /*14917*/ r24 = "indexOf";
    /*14917*/ r7 = r20[r23];
    /*14925*/ r25 = " OPR/";
    /*14933*/ r7 = r7[r24].call(r7, r25);
    /*14943*/ goto_L_14948();

L_14948: ;
    /*14952*/ r29 = "Firefox";
    /*1495e*/ goto_L_1496c();
    /*14963*/ goto_L_1496c();

L_1496c: ;
    /*1496c*/ r21 = "Object";
    /*1496c*/ r12 = r53;
    /*14978*/ r30 = "prototype";
    /*14978*/ r7 = r21[r30];
    /*14986*/ r31 = "toString";
    /*14986*/ r8 = r7[r31];
    /*14994*/ r32 = "call";
    /*14994*/ r9 = r8[r32];
    /*149a2*/ r19 = "window";
    /*149a2*/ r33 = "HTMLElement";
    /*149a2*/ vm_throw_reference_error(84, 5, 568, 33, 1, 19);
    /*149b0*/ r7 = r9.call(r8, r19[r33]);
    /*149c0*/ r24 = "indexOf";
    /*149c0*/ r8 = r7[r24];
    /*149ce*/ r34 = "Constructor";
    /*149ce*/ r7 = r8.call(r7, r34);
    /*149de*/ r7 = r7 > r53;
    /*149ee*/ r19 = "window";
    /*149ee*/ r38 = "ApplePaySession";
    /*149ee*/ vm_throw_reference_error(84, 5, 823, 38, 5, 19);
    /*149fc*/ r7 = r19[r38];
    /*149fc*/ goto_L_14a07();

L_14a07: ;
    /*14a07*/ r13 = r7;
    /*14a15*/ r19 = "window";
    /*14a15*/ r35 = "safari";
    /*14a15*/ vm_throw_reference_error(84, 5, 570, 35, 3, 19);

L_14a33: ;
    /*14a3d*/ r37 = "[object SafariRemoteNotification]";
    /*14a3d*/ r7 = r37;
    /*14a49*/ r19 = "window";
    /*14a49*/ r35 = "safari";
    /*14a49*/ vm_throw_reference_error(84, 5, 570, 35, 3, 19);
    /*14a57*/ r36 = "pushNotification";
    /*14a65*/ r31 = "toString";
    /*14a65*/ r8 = r19[r35][r36];
    /*14a73*/ r9 = r8[r31];
    /*14a73*/ r8 = r9.call(r8, );
    /*14a81*/ r37 = "[object SafariRemoteNotification]";
    /*14a81*/ r7 = r37 === r8;
    /*14a8f*/ goto_L_14a94();

L_14a94: ;
    /*14a94*/ goto_L_14a33();
    /*14a99*/ r19 = "window";
    /*14a99*/ r35 = "safari";
    /*14a99*/ vm_throw_reference_error(84, 5, 570, 35, 3, 19);
    /*14aa7*/ r36 = "pushNotification";
    /*14ab5*/ goto_L_14ac0();

L_14ac0: ;
    /*14aca*/ r42 = "Chrome IOS";
    /*14ad6*/ goto_L_14ae4();
    /*14adb*/ goto_L_14ae4();

L_14ae4: ;
    /*14ae4*/ r19 = "window";
    /*14ae4*/ r14 = r53;
    /*14af0*/ r43 = "chrome";
    /*14af0*/ r7 = r19[r43];
    /*14b08*/ r20 = "navigator";
    /*14b08*/ r23 = "userAgent";
    /*14b08*/ vm_throw_reference_error(21, 1, 22, 23, 1, 20);
    /*14b16*/ r40 = "match";
    /*14b16*/ r7 = r20[r23];
    /*14b24*/ r41 = "CriOS";
    /*14b32*/ r7 = r7[r40].call(r7, r41);
    /*14b32*/ goto_L_14b3f();

L_14b3f: ;
    /*14b49*/ r39 = "Safari";
    /*14b55*/ goto_L_14b63();
    /*14b5a*/ goto_L_14b63();

L_14b63: ;
    /*14b63*/ r13 = r53;
    /*14b71*/ r44 = "Chrome";
    /*14b7d*/ goto_L_14b8b();
    /*14b82*/ goto_L_14b8b();

L_14b8b: ;
    /*14b8b*/ r15 = r53;
    /*14b91*/ r7 = r116();
    /*14ba1*/ goto_L_14baa();

L_14baa: ;
    /*14bb4*/ r45 = "IE";
    /*14bc0*/ goto_L_14bce();
    /*14bc5*/ goto_L_14bce();

L_14bce: ;
    /*14bce*/ r16 = r53;
    /*14be2*/ r47 = "Edge";
    /*14bee*/ goto_L_14bfc();
    /*14bf3*/ r7 = r53;
    /*14bf3*/ goto_L_14bfc();

L_14bfc: ;
    /*14bfc*/ r17 = r7;
    /*14bfc*/ r8 = r11;
    /*14c10*/ r19 = "window";
    /*14c10*/ r46 = "StyleMedia";
    /*14c10*/ vm_throw_reference_error(84, 5, 830, 46, 1, 19);
    /*14c1e*/ goto_L_14c29();

L_14c29: ;
    /*14c39*/ goto_L_14c44();

L_14c44: ;
    /*14c58*/ goto_L_14c63();

L_14c63: ;
    /*14c71*/ goto_L_14c7c();

L_14c7c: ;
    /*14c8a*/ goto_L_14c95();

L_14c95: ;
    /*14ca3*/ goto_L_14cae();

L_14cae: ;
    /*14cc2*/ goto_L_14ccd();

L_14ccd: ;
    /*14ce1*/ goto_L_14cec();

L_14cec: ;
    /*14cf6*/ return {};
}

