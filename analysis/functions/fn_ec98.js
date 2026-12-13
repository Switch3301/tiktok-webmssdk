function fn_ec98() {
    /*ec9e*/ r10 = ARGS[0];
    /*eca5*/ r23 = 0;
    /*ece0*/ goto_L_ecf4();
    /*eceb*/ goto_L_ecf4();

L_ecf4: ;
    /*ed00*/ r11 = r10.reduce(fn_ede2/*heap=14*/, r23);
    /*ed12*/ r41 = new "Uint8Array"(r11);
    /*ed2c*/ r7 = r10.forEach(fn_ee15/*heap=21*/);
    /*ed48*/ goto_L_ed72();
    /*ed5d*/ goto_L_ed68();

L_ed68: ;

L_ed72: ;
    /*edbe*/ r7 = "String".fromCharCode(r41[r23]);
    /*edce*/ goto_L_edd3();

L_edd3: ;
    /*edd3*/ goto_L_ed72();
    /*eddc*/ return "" + r7;
}

