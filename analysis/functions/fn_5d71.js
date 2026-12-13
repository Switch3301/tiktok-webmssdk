function fn_5d71() {
    /*5d71*/ r22 = 2;
    /*5d71*/ r23 = 10;
    /*5d79*/ r13 = "window";
    /*5d79*/ r14 = "ActiveXObject";
    /*5d79*/ vm_throw_reference_error(84, 5, 136, 14, 3, 13);
    /*5d97*/ r9 = r22;
    /*5d97*/ goto_L_5dac();

L_5da0: ;
    /*5da0*/ r21 = "0";
    /*5da0*/ return r21;

L_5dac: ;

L_5dc2: ;
    /*5dc2*/ r7 = r9++;
    /*5dc2*/ goto_L_5dac();
    /*5dcb*/ r30 = 24098;
    /*5dd6*/ r13 = "window";
    /*5dd6*/ r14 = "ActiveXObject";
    /*5dd6*/ vm_throw_reference_error(84, 5, 136, 14, 3, 13);
    /*5df2*/ r15 = "PDF.PdfCtrl.";
    /*5dfe*/ r8 = r15 + r9;
    /*5e06*/ r7 = new r13[r14](r8);
    /*5e14*/ r7 = !!r7;
    /*5e22*/ vm_catch_pop(10);
    /*5e26*/ goto_L_5dc2();
    /*5e2b*/ r16 = "toString";
    /*5e39*/ r7 = r9[r16].call(r9, );
    /*5e39*/ goto_L_5e44();

L_5e44: ;
    /*5e44*/ return r7;
    /*5e4a*/ r34 = 24205;
    /*5e55*/ r13 = "window";
    /*5e55*/ r14 = "ActiveXObject";
    /*5e55*/ vm_throw_reference_error(84, 5, 136, 14, 3, 13);
    /*5e63*/ r17 = "PDF.PdfCtrl.1";
    /*5e71*/ r7 = new r13[r14](r17);
    /*5e7f*/ r7 = !!r7;
    /*5e8d*/ vm_catch_pop(11);
    /*5e91*/ goto_L_5ead();
    /*5e96*/ r18 = "4";
    /*5e96*/ r7 = r18;
    /*5ea2*/ goto_L_5ea7();

L_5ea7: ;
    /*5ea7*/ return r7;

L_5ead: ;
    /*5ead*/ r38 = 24304;
    /*5eb8*/ r13 = "window";
    /*5eb8*/ r14 = "ActiveXObject";
    /*5eb8*/ vm_throw_reference_error(84, 5, 136, 14, 3, 13);
    /*5ec6*/ r19 = "AcroPDF.PDF.1";
    /*5ed4*/ r7 = new r13[r14](r19);
    /*5ee2*/ r7 = !!r7;
    /*5ef0*/ vm_catch_pop(12);
    /*5ef4*/ goto_L_5da0();
    /*5f05*/ goto_L_5f0a();

L_5f0a: ;
    /*5f0a*/ return "7";
}

