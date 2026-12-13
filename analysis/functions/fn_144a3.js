function fn_144a3() {
    /*144a3*/ r20 = 0;
    /*144a3*/ r21 = 1;
    /*144ab*/ r22 = 2;
    /*144b6*/ r10 = "window";
    /*144d0*/ r13 = "name";
    /*144d0*/ r8 = r10.eval[r13];
    /*144de*/ r12 = "eval";
    /*144f6*/ r19 = "data";
    /*144f6*/ r7 = {};
    /*14500*/ vm_define_property(19, 7, 21);
    /*14508*/ goto_L_14524();
    /*1450d*/ r19 = "data";
    /*1450d*/ r7 = {};
    /*14517*/ vm_define_property(19, 7, 22);
    /*1451f*/ goto_L_14524();

L_14524: ;
    /*14524*/ return r7;
    /*1452a*/ r11 = "Object";
    /*1452a*/ r14 = "prototype";
    /*1452a*/ vm_throw_reference_error(72, 5, 88, 14, 5, 11);
    /*1457e*/ r7 = r11[r14].toString.call("window".eval.prototype);
    /*1459c*/ r7 = r7.indexOf("Undefined");
    /*145ac*/ goto_L_145b1();

L_145b1: ;
}

