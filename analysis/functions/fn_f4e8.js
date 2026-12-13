function fn_f4e8() {
    /*f4e8*/ r9 = ARGS[0];
    /*f4e8*/ r10 = ARGS[1];
    /*f4f0*/ r11 = ARGS[2];
    /*f4f0*/ r21 = 0;
    /*f4f8*/ r22 = 2000;
    /*f4f8*/ r23 = 10;
    /*f501*/ r24 = 1;
    /*f501*/ r25 = fn_f735/*heap=27*/;
    /*f50d*/ r26 = fn_f737/*heap=19*/;
    /*f51b*/ vm_parent_scope_dual_access(1, 1, 936, 50, 1120, 49);
    /*f527*/ vm_parent_scope_dual_access(1, 1, 1121, 52, 914, 51);
    /*f533*/ r12 = r25(r9);
    /*f533*/ r8 = r12;
    /*f541*/ r14 = "sec";
    /*f54f*/ r7 = r8 === r48[r14];
    /*f55f*/ r15 = "msToken";
    /*f55f*/ vm_member_assign(15, 682, 49, 5, 11, 15, 7);
    /*f56f*/ r16 = "msStatus";
    /*f56f*/ vm_member_assign(16, 697, 49, 1, 12, 16, 7);
    /*f57f*/ r7 = r50("msToken", r11);
    /*f591*/ r7 = r51(r11);
    /*f5af*/ r16 = "msStatus";

L_f5d3: ;
    /*f5d3*/ r19 = "init";
    /*f5d3*/ r8 = r10;
    /*f5f7*/ r13 = "setTimeout";
    /*f5f7*/ r7 = r13(r26, r22);
    /*f609*/ goto_L_f60e();

L_f60e: ;
    /*f60e*/ goto_L_f5d3();
    /*f613*/ r17 = "msNewTokenList";
    /*f621*/ r18 = "length";
    /*f62f*/ r7 = r49[r17][r18] > r21;
    /*f62f*/ goto_L_f63a();

L_f63a: ;
    /*f644*/ r15 = "msToken";
    /*f644*/ vm_member_assign(15, 682, 49, 5, 11, 15, 7);
    /*f654*/ goto_L_f659();

L_f659: ;
    /*f659*/ goto_L_f5d3();
    /*f67a*/ r7 = r49.msNewTokenList.push(r11);
    /*f698*/ r7 = r52.msNewTokenList.push(r11);

L_f6da: ;
    /*f6da*/ return undefined;
    /*f6fc*/ goto_L_f707();

L_f707: ;
    /*f711*/ r7 = r51(r11);
    /*f721*/ r7 = r50("msToken", r11);
    /*f721*/ goto_L_f730();

L_f730: ;
    /*f730*/ goto_L_f6da();
}

