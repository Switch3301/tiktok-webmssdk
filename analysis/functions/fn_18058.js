function fn_18058() {
    /*18058*/ vm_op115();
    /*1805a*/ r30 = undefined;
    /*18060*/ r32 = undefined;
    /*18060*/ r33 = undefined;
    /*18066*/ r16 = 0;
    /*18066*/ r17 = 2;
    /*1806e*/ r18 = 3000;
    /*18074*/ r19 = fn_18198/*heap=10*/;
    /*18074*/ r20 = fn_1832a/*heap=18*/;
    /*18084*/ r8 = r19;
    /*18084*/ r31 = r20;
    /*1808e*/ r9 = "document";
    /*1808e*/ r12 = "querySelector";
    /*1808e*/ vm_throw_reference_error(25, 1, 814, 12, 3, 9);
    /*1809c*/ r9 = "document";
    /*1809c*/ r32 = r9[r12];
    /*180aa*/ r13 = "evaluate";
    /*180aa*/ r33 = r9[r13];
    /*180b8*/ r7 = true;
    /*180b8*/ r30 = true;
    /*180c2*/ r10 = "window";
    /*180c2*/ r14 = "_mssdk";
    /*180c2*/ vm_throw_reference_error(84, 5, 85, 14, 3, 10);
    /*180d0*/ r7 = r10[r14];
    /*180e0*/ r10 = "window";
    /*180e0*/ r14 = "_mssdk";
    /*180e0*/ vm_throw_reference_error(84, 5, 85, 14, 3, 10);
    /*180ee*/ r15 = "pppt";
    /*180fc*/ goto_L_18109();

L_18109: ;
    /*18109*/ r9 = "document";
    /*18109*/ r7 = r8(r32);
    /*18119*/ r12 = "querySelector";
    /*18119*/ vm_member_assign(12, 814, 9, 3, 7, 12, 7);
    /*18129*/ r9 = "document";
    /*18129*/ r7 = r8(r33);
    /*18139*/ r13 = "evaluate";
    /*18139*/ vm_member_assign(13, 1038, 9, 5, 7, 13, 7);
    /*18149*/ r11 = "setTimeout";
    /*18149*/ r7 = r11(r31, r18);
    /*1815b*/ return undefined;
    /*18161*/ r10 = "window";
    /*18161*/ r14 = "_mssdk";
    /*18161*/ vm_throw_reference_error(84, 5, 85, 14, 3, 10);
    /*18189*/ goto_L_1818e();

L_1818e: ;
}

