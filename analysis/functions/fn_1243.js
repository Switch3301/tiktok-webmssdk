function fn_1243() {
    /*1243*/ r12 = ARGS[0];
    /*1243*/ r13 = ARGS[1];
    /*124b*/ r24 = 0;
    /*1256*/ r7 = null == r12;
    /*1266*/ r17 = "TypeError";
    /*1266*/ r19 = "Cannot convert undefined or null to object";
    /*1266*/ vm_throw_reference_error(63, 3, 87, 19, 3, 17);
    /*1274*/ r9 = new r17(r19);
    /*127c*/ vm_throw_slot(9);
    /*1280*/ r14 = "Object".call(undefined, r12);
    /*12be*/ goto_L_12cd();
    /*12c7*/ return r14;

L_12cd: ;
    /*1315*/ r10 = "Object".prototype.hasOwnProperty.call(r13, $i[r24]);

L_132b: ;
    /*132b*/ goto_L_12cd();
    /*1344*/ goto_L_132b();
}

