function fn_66e() {
    /*066e*/ r9 = "undefined";
    /*066e*/ r7 = r9;
    /*067a*/ r0 = "globalThis";
    /*067a*/ r10 = "InstallTrigger";
    /*067a*/ vm_throw_reference_error(28, 3, 29, 10, 5, 0);
    /*0688*/ r8 = null[r10];
    /*0694*/ r9 = "undefined";
    /*06a2*/ return r9 != r8;
    /*06a8*/ r10 = ARGS[0];
    /*06a8*/ r21 = 0;
    /*06b0*/ r17 = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    /*06b0*/ r22 = 62;
    /*06bb*/ r18 = "";
    /*06bb*/ r11 = r17;
    /*06c7*/ r12 = r18;
    /*06c7*/ r13 = r21;
    /*06d1*/ goto_L_6d6();

L_6d6: ;
    /*06d6*/ r7 = r13 < r10;
    /*06ec*/ r15 = "Math";
    /*06ec*/ r19 = "random";
    /*06ec*/ vm_throw_reference_error(31, 1, 32, 19, 3, 15);
    /*06fa*/ r15 = "Math";
    /*0708*/ r7 = r15[r19].call(r15, );
    /*0710*/ r8 = new "Date"();
    /*0752*/ r8 = "Math".floor(r22 * (r7 + +r8));
    /*0772*/ goto_L_777();

L_777: ;
    /*0777*/ goto_L_6d6();
    /*0780*/ return r12 + r11[r8 % r22];
}

