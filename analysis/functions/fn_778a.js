function fn_778a() {
    /*778a*/ r28 = 0;
    /*778a*/ r29 = 1;
    /*7792*/ r30 = 2;
    /*779c*/ vm_parent_scope_dual_access(2, 2, 1054, 51, 1013, 50);
    /*77a8*/ r13 = "PluginArray";
    /*77a8*/ vm_parent_scope_access(13, 2, 481, 1055, 52, 5);
    /*77b5*/ r16 = "prototype";
    /*77b5*/ r8 = r13[r16];
    /*77c3*/ r14 = "navigator";
    /*77c3*/ r17 = "plugins";
    /*77c3*/ vm_throw_reference_error(21, 1, 151, 17, 1, 14);
    /*77d1*/ r18 = "__proto__";
    /*77df*/ r7 = r14[r17][r18];
    /*77df*/ r10 = r8 === r7;
    /*77ed*/ goto_L_77f2();

L_77f2: ;
    /*77f2*/ r33 = 30771;
    /*77fd*/ r14 = "navigator";
    /*77fd*/ r17 = "plugins";
    /*77fd*/ vm_throw_reference_error(21, 1, 151, 17, 1, 14);
    /*780b*/ r7 = r49(r14[r17]);
    /*781b*/ r19 = "object";
    /*781b*/ r9 = r19 === r7;
    /*7833*/ vm_catch_pop(12);
    /*7837*/ r24 = "push";
    /*7837*/ r8 = r51[r24];
    /*7845*/ r25 = "err";
    /*7845*/ r7 = {};
    /*784f*/ r26 = "type";
    /*784f*/ r27 = "d_p";
    /*784f*/ vm_decode_dual_key(80, 483, 27, 5, 3, 26);
    /*785d*/ r8 = r8.call(r51, r7);
    /*7871*/ return {};
    /*7879*/ r11 = r28;
    /*7879*/ goto_L_78f7();

L_7882: ;
    /*7882*/ r9 = {};
    /*7886*/ r21 = "plugin";
    /*7886*/ r8 = r50(r51);
    /*7896*/ vm_define_property(21, 9, 8);
    /*789e*/ r22 = "pv";
    /*789e*/ r8 = r52();
    /*78ac*/ vm_define_property(22, 9, 8);
    /*78be*/ r14 = "navigator";
    /*78be*/ r17 = "plugins";
    /*78be*/ vm_throw_reference_error(21, 1, 151, 17, 1, 14);
    /*78da*/ r9 = r14[r17].length > r28;
    /*78e8*/ goto_L_78ed();

L_78ed: ;

L_78f7: ;
    /*78f7*/ r14 = "navigator";
    /*7903*/ r17 = "plugins";
    /*7911*/ r20 = "length";
    /*7911*/ r8 = r14[r17][r20];
    /*791f*/ r7 = r11 < r8;
    /*792f*/ r15 = "Plugin";
    /*792f*/ r16 = "prototype";
    /*792f*/ vm_throw_reference_error(486, 1, 88, 16, 5, 15);
    /*793d*/ r14 = "navigator";
    /*794b*/ r17 = "plugins";
    /*7959*/ r18 = "__proto__";
    /*797f*/ goto_L_78f7();
    /*7988*/ r8 = r10;
    /*7988*/ r10 = r8 & false;
    /*7994*/ goto_L_7882();
    /*7999*/ goto_L_79ab();
    /*79a2*/ r7 = r30;
    /*79a2*/ goto_L_79ab();

L_79ab: ;
    /*79ab*/ r23 = "proto";
    /*79ab*/ vm_decode_defprop(23, 7, 9, 487, 3, 23);
    /*79b9*/ return r9;
}

