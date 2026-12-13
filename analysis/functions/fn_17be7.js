function fn_17be7() {
    /*17be7*/ r7 = "";
    /*17be7*/ return r7;
    /*17bf3*/ r21 = 1000;
    /*17bf3*/ r22 = 3000;
    /*17bfd*/ r23 = 1;
    /*17bfd*/ r24 = 0;
    /*17c05*/ r25 = fn_17d83/*heap=39*/;
    /*17c05*/ r26 = fn_18056/*heap=15*/;
    /*17c15*/ r27 = fn_18058/*heap=10*/;
    /*17c15*/ r28 = fn_1838b/*heap=16*/;
    /*17c25*/ r29 = fn_184e9/*heap=30*/;
    /*17c33*/ vm_parent_scope_dual_access(1, 1, 953, 42, 936, 41);
    /*17c3f*/ vm_parent_scope_dual_access(1, 1, 1119, 44, 1152, 43);
    /*17c4b*/ r7 = r25();
    /*17c53*/ r10 = "Array";
    /*17c53*/ r13 = "isArray";
    /*17c53*/ vm_throw_reference_error(60, 3, 61, 13, 5, 10);
    /*17c61*/ r8 = r10[r13];
    /*17c7d*/ r10 = "Array";
    /*17c7d*/ r7 = r8.call(r10, "window"._mssdk);
    /*17c97*/ r11 = "window";
    /*17c97*/ r7 = [];
    /*17ca1*/ r14 = "_mssdk";
    /*17ca1*/ vm_member_assign(14, 85, 11, 3, 7, 14, 7);
    /*17cb1*/ goto_L_17cb6();

L_17cb6: ;
    /*17cb6*/ r11 = "window";
    /*17cb6*/ r14 = "_mssdk";
    /*17cb6*/ vm_throw_reference_error(84, 5, 85, 14, 3, 11);
    /*17cc4*/ r15 = "_sharedCache";
    /*17cc4*/ r8 = r11[r14];
    /*17cd2*/ vm_member_assign(15, 40, 8, 7);
    /*17cdc*/ r7 = r41();
    /*17cdc*/ r7 = r26();
    /*17cea*/ r9 = r7;
    /*17cf8*/ r16 = "msToken";
    /*17cf8*/ vm_member_assign(16, 682, 42, 5, 9, 16, 7);
    /*17d08*/ r17 = "asgw";
    /*17d08*/ r7 = r43[r17];
    /*17d16*/ r18 = "msStatus";
    /*17d16*/ vm_member_assign(18, 697, 42, 1, 7, 18, 7);
    /*17d26*/ goto_L_17d2b();

L_17d2b: ;
    /*17d2b*/ r7 = "setTimeout".call(undefined, r27, r21);
    /*17d3d*/ r7 = "setTimeout".call(undefined, r28, r22);
    /*17d4f*/ r7 = r29();
    /*17d73*/ r7 = r44(false, ["/web/report", "/web/common"]);
    /*17d73*/ return undefined;
}

