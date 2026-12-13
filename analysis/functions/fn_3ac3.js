function fn_3ac3() {
    /*3ac3*/ r33 = undefined;
    /*3acf*/ r35 = ARGS[0];
    /*3acf*/ r36 = ARGS[1];
    /*3adc*/ r20 = 1000;
    /*3adc*/ r21 = 0;
    /*3ae5*/ r22 = fn_3bc7/*heap=23*/;
    /*3ae5*/ r23 = fn_3c67/*heap=57*/;
    /*3af5*/ r7 = ARGS[2];
    /*3b0a*/ r10 = "interval";
    /*3b0a*/ r34 = {};
    /*3b14*/ r11 = "times";
    /*3b14*/ vm_member_assign(7, 11, 34, 3, 251, 20, 10);
    /*3b24*/ goto_L_3b31();

L_3b31: ;
    /*3b31*/ r9 = "XMLHttpRequest";
    /*3b31*/ r33 = new r9();
    /*3b3d*/ r12 = "withCredentials";
    /*3b3d*/ vm_member_assign(12, 242, 33, 5, 2, 12, 7);
    /*3b4d*/ r13 = "open";
    /*3b4d*/ r8 = r33[r13];
    /*3b5b*/ r14 = "GET";
    /*3b5b*/ r7 = r8.call(r33, r14, r35, true);
    /*3b6f*/ r16 = "responseType";
    /*3b6f*/ r15 = "json";
    /*3b6f*/ vm_decode_dual_key(252, 253, 15, 3, 5, 16);
    /*3b7d*/ r17 = "coreTiming";
    /*3b7d*/ vm_member_assign(7, 17, 33, 1, 254, 15, 16);
    /*3b8d*/ r7 = r22(r32[r17]);
    /*3b9d*/ r18 = "onreadystatechange";
    /*3b9d*/ vm_member_assign(18, 255, 33, 5, 23, 18, 7);
    /*3bbb*/ r7 = r33.send();
    /*3bbb*/ return undefined;
}

