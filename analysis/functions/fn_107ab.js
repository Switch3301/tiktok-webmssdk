function fn_107ab() {
    /*107ab*/ r10 = ARGS[0];
    /*107ab*/ r11 = ARGS[1];
    /*107b3*/ r27 = 0;
    /*107bd*/ r12 = "_send";

L_107ed: ;
    /*107ed*/ r26 = "apply";
    /*107fb*/ r7 = r36[r26].call(r36, THIS, ARGS);
    /*107fb*/ return r7;
    /*10815*/ goto_L_10822();

L_10822: ;
    /*10822*/ r13 = "_byted_intercept_list";
    /*10822*/ r8 = THIS[r13];
    /*10830*/ r14 = "push";
    /*10830*/ r9 = r8[r14];
    /*1083e*/ r15 = "func";
    /*1083e*/ r7 = {};
    /*10848*/ r16 = "setRequestHeader";
    /*10848*/ r17 = "arguments";
    /*10848*/ vm_decode_dual_key(724, 736, 17, 3, 5, 16);
    /*10856*/ r7 = r9.call(r8, r7);
    /*1086a*/ r18 = "^content-type$";
    /*1086a*/ r19 = "i";
    /*1086a*/ vm_decode_dual_key(737, 305, 19, 3, 3, 18);
    /*10878*/ vm_build_regexp(18, 7, 19);
    /*1088e*/ r7 = r7.test(r10);
    /*108ae*/ r7 = r11.toString();
    /*108bc*/ r7 = r7.toLowerCase();
    /*108d8*/ r7 = r7.split(";");
    /*108f6*/ goto_L_10903();

L_10903: ;
    /*10903*/ goto_L_107ed();
}

