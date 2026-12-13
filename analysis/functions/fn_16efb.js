function fn_16efb() {
    /*16efb*/ r11 = ARGS[0];
    /*16efb*/ r19 = 1;
    /*16f03*/ r20 = 2;
    /*16f03*/ r21 = 100;
    /*16f0b*/ r7 = {};
    /*16f25*/ goto_L_16f37();
    /*16f2e*/ r8 = r20;
    /*16f2e*/ goto_L_16f37();

L_16f37: ;
    /*16f37*/ r13 = "charging";
    /*16f37*/ vm_decode_defprop(13, 8, 7, 992, 3, 13);
    /*16f45*/ r12 = "Math";
    /*16f45*/ r15 = "round";
    /*16f45*/ vm_throw_reference_error(31, 1, 993, 15, 1, 12);
    /*16f53*/ r8 = r12[r15];
    /*16f53*/ r10 = r21;
    /*16f6d*/ r12 = "Math";
    /*16f6d*/ r9 = r10 * r11.level;
    /*16f7b*/ r14 = "level";
    /*16f7b*/ r8 = r8.call(r12, r9);
    /*16f8b*/ r17 = "";
    /*16f8b*/ vm_decode_defprop(6, 7, 8, 3, 14, 17);
    /*16f99*/ r9 = r17;
    /*16fb3*/ r16 = "chargingTime";
    /*16fb3*/ r8 = "" + r11.chargingTime;
    /*16fc1*/ r17 = "";
    /*16fc1*/ vm_decode_defprop(6, 7, 8, 3, 16, 17);
    /*16fcf*/ r9 = r17;
    /*16fdb*/ r8 = r9 + r11.dischargingTime;
    /*16fe9*/ r18 = "dischargingTime";
    /*16fe9*/ vm_decode_defprop(18, 8, 7, 996, 5, 18);
    /*16ff7*/ return r7;
}

