function fn_e803() {
    /*e803*/ r11 = ARGS[0];
    /*e80b*/ r20 = 15;
    /*e81f*/ r13 = "0123456789abcdef";
    /*e82b*/ r14 = 0;
    /*e82b*/ goto_L_e834();

L_e834: ;
    /*e896*/ goto_L_e8a1();

L_e8a1: ;
    /*e8a1*/ goto_L_e834();
    /*e8aa*/ return "" + (r13[r11[r14] >>> 4 & r20] + r13[r20 & r11[r14]]);
}

