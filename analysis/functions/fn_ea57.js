function fn_ea57() {
    /*ea57*/ r13 = ARGS[0];
    /*ea57*/ r25 = 2;
    /*ea5f*/ r26 = 6;
    /*ea5f*/ r27 = 0;
    /*ea67*/ r28 = 255;
    /*ea67*/ r29 = 165;
    /*ea6f*/ r30 = 102;
    /*ea6f*/ r31 = 170;
    /*ea77*/ r32 = 256;
    /*ea77*/ r33 = 1;
    /*ea80*/ r34 = 7;
    /*ea80*/ r35 = 187;
    /*ea88*/ r36 = 221;
    /*ea88*/ r37 = 8;
    /*ea90*/ r22 = "length";
    /*ea90*/ r14 = r13[r22];
    /*ea9e*/ r20 = "Math";
    /*ea9e*/ r23 = "max";
    /*ea9e*/ vm_throw_reference_error(31, 1, 289, 23, 5, 20);
    /*eaba*/ r15 = r20[r23].call("Math", r14 + r25, r26);
    /*eacc*/ r16 = new "Uint8Array"(r15);
    /*eada*/ goto_L_eae3();

L_eae3: ;
    /*eb07*/ r18 = r13.charCodeAt(r27);
    /*ebc5*/ goto_L_ebd2();

L_ebd2: ;
    /*ebd2*/ goto_L_eae3();
    /*ebdb*/ goto_L_ebe4();

L_ebe4: ;
    /*ec30*/ goto_L_ec35();

L_ec35: ;
    /*ec35*/ goto_L_ebe4();
    /*ec92*/ return r16;
}

