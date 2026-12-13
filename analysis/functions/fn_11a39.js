function fn_11a39() {
    /*11a39*/ r37 = 0;
    /*11a41*/ r38 = 5;
    /*11a41*/ r39 = 1;
    /*11a63*/ r10 = r38;
    /*11a63*/ goto_L_11a6c();

L_11a6c: ;
    /*11a6c*/ r21 = "Error";
    /*11a6c*/ r8 = new r21();
    /*11a78*/ r22 = "stack";
    /*11a78*/ r11 = r8[r22];
    /*11a86*/ r7 = !r11;
    /*11a98*/ return [];
    /*11a9e*/ r23 = "split";
    /*11a9e*/ r8 = r11[r23];
    /*11aac*/ r24 = "\n";
    /*11aac*/ r12 = r8.call(r11, r24);
    /*11abc*/ r25 = "(?:at\\s+.*?\\(|\\bat\\s+|@)((?:https?|file):\\/\\/[^\\s)]+|[^\\s)@(]+\\.[jt]sx?)";
    /*11abc*/ r26 = "g";
    /*11abc*/ vm_decode_dual_key(755, 637, 26, 3, 1, 25);
    /*11aca*/ vm_build_regexp(25, 13, 26);
    /*11ad2*/ r14 = [];
    /*11ad6*/ r15 = {};
    /*11ad6*/ r16 = r37;
    /*11ade*/ goto_L_11ae3();

L_11ae3: ;
    /*11ae3*/ r27 = "length";
    /*11ae3*/ r8 = r16;
    /*11aef*/ r7 = r8 < r12[r27];
    /*11b07*/ r17 = r12[r16];
    /*11b07*/ r18 = undefined;
    /*11b13*/ r28 = "lastIndex";
    /*11b13*/ vm_member_assign(28, 756, 13, 3, 37, 28, 7);
    /*11b23*/ goto_L_11b37();
    /*11b28*/ goto_L_11ae3();
    /*11b31*/ return r14;

L_11b37: ;
    /*11b37*/ r29 = "exec";
    /*11b43*/ r8 = r13[r29].call(r13, r17);
    /*11b53*/ r18 = r8;
    /*11b53*/ r7 = null !== r18;
    /*11b69*/ r30 = "replace";
    /*11b69*/ r8 = r18[r39];
    /*11b77*/ r31 = ":\\d+:\\d+$";
    /*11b77*/ r9 = r8[r30];
    /*11b85*/ r32 = "";
    /*11b85*/ vm_decode_key(3, 6, 32, 32, 31, 7);
    /*11b93*/ r8 = r9.call(r8, r7, "");
    /*11ba5*/ r30 = "replace";
    /*11ba5*/ r9 = r8[r30];
    /*11bb3*/ r33 = ":\\d+$";
    /*11bb3*/ r32 = "";
    /*11bb3*/ vm_decode_dual_key(759, 6, 32, 3, 1, 33);
    /*11bc1*/ vm_build_regexp(33, 7, 32);
    /*11bc9*/ r32 = "";
    /*11bc9*/ r19 = r9.call(r8, r7, r32);
    /*11bdb*/ r23 = "split";
    /*11be9*/ r34 = "/";
    /*11be9*/ r7 = r19[r23].call(r19, r34);
    /*11bf9*/ r35 = "pop";
    /*11c07*/ r7 = r7[r35].call(r7, );
    /*11c17*/ r27 = "length";
    /*11c35*/ r7 = r19;
    /*11c35*/ goto_L_11c3e();

L_11c3e: ;
    /*11c3e*/ r20 = r7;
    /*11c3e*/ r8 = r20;
    /*11c52*/ r36 = "push";
    /*11c52*/ vm_member_assign(7, 36, 15, 5, 64, 2, 20);
    /*11c62*/ r9 = r14[r36].call(r14, r20);
    /*11c72*/ goto_L_11c77();

L_11c77: ;
    /*11c77*/ r27 = "length";
    /*11c85*/ r7 = r14[r27] >= r10;
    /*11c95*/ r8 = !r15[r20];
    /*11ca1*/ goto_L_11ca6();

L_11ca6: ;
    /*11ca6*/ r9 = r8;
    /*11cb4*/ r33 = undefined;
    /*11cb4*/ r15 = 0;
    /*11cbb*/ r16 = 2;
    /*11cbb*/ r17 = fn_11d9f/*heap=53*/;
    /*11cc7*/ vm_parent_scope_dual_access(1, 1, 1138, 32, 1139, 31);
    /*11cdd*/ return null;
    /*11ce3*/ r31 = true;
    /*11ce3*/ r33 = r32(r16);
    /*11cf1*/ goto_L_11cf6();

L_11cf6: ;
    /*11cf6*/ r22 = 73023 /* 0x11d3f */;
    /*11d01*/ r11 = "undefined";
    /*11d01*/ r7 = r11;
    /*11d0d*/ r0 = "globalThis";
    /*11d0d*/ r12 = "window";
    /*11d0d*/ vm_throw_reference_error(28, 3, 84, 12, 5, 0);
    /*11d1b*/ r8 = null[r12];
    /*11d27*/ r11 = "undefined";
    /*11d27*/ r7 = r11 != r8;
    /*11d3f*/ vm_catch_pop(9);
    /*11d43*/ goto_L_11d48();

L_11d48: ;
    /*11d48*/ return r17;
    /*11d4e*/ r10 = "window";
    /*11d4e*/ r13 = "byted_acrawler";
    /*11d4e*/ vm_throw_reference_error(84, 5, 314, 13, 3, 10);
    /*11d5c*/ r14 = "registerWsSigner";
    /*11d6a*/ r7 = delete r10[r13][r14];
    /*11d72*/ goto_L_11d77();

L_11d77: ;
    /*11d77*/ goto_L_11d48();
    /*11d7c*/ r10 = "window";
    /*11d7c*/ r13 = "byted_acrawler";
    /*11d7c*/ vm_throw_reference_error(84, 5, 314, 13, 3, 10);
    /*11d8a*/ goto_L_11d95();

L_11d95: ;
}

