function fn_16c72() {
    /*16c72*/ r10 = ARGS[0];
    /*16ca8*/ goto_L_16cc4();
    /*16cbf*/ goto_L_16cc4();

L_16cc4: ;
    /*16cde*/ r7 = "Number".isFinite(r10);
    /*16d10*/ goto_L_16d15();

L_16d15: ;
    /*16d1f*/ r7 = "String".call(undefined, r10);
    /*16d2f*/ goto_L_16d3d();
    /*16d34*/ goto_L_16d3d();

L_16d3d: ;
    /*16d3d*/ return "-1";
}

