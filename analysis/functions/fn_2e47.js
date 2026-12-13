function fn_2e47() {
    /*2e47*/ r9 = ARGS[0];
    /*2e47*/ r19 = 2;
    /*2e4f*/ r20 = 1;
    /*2e54*/ goto_L_2e59();

L_2e59: ;
    /*2e59*/ r23 = 11939;
    /*2e64*/ r11 = "Date";
    /*2e64*/ r12 = "prototype";
    /*2e64*/ vm_throw_reference_error(33, 1, 88, 12, 5, 11);
    /*2e72*/ r13 = "toString";
    /*2e80*/ r14 = "call";
    /*2e80*/ r7 = r11[r12][r13];
    /*2e8e*/ r8 = r7[r14];
    /*2e8e*/ r7 = r8.call(r7, r9);
    /*2e9e*/ goto_L_2edd();
    /*2ea3*/ vm_catch_pop(10);
    /*2ec3*/ r8 = r10.stack.includes("Proxy.");

L_2edd: ;
    /*2edd*/ return r20;
    /*2ee3*/ goto_L_2ef5();
    /*2eec*/ goto_L_2ef5();

L_2ef5: ;
    /*2ef5*/ return r20;
    /*2f17*/ r8 = r10.stack.includes("proxy.");
    /*2f27*/ goto_L_2f2c();

L_2f2c: ;
}

