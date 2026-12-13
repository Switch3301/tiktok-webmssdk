function fn_17526() {
    /*17526*/ r11 = ARGS[0];
    /*1752d*/ r24 = ARGS[1];
    /*17532*/ r18 = fn_175bd/*heap=31*/;
    /*17532*/ r19 = fn_17696/*heap=23*/;
    /*17542*/ r10 = r23;
    /*1754d*/ r12 = "navigator";
    /*1754d*/ r13 = "permissions";
    /*1754d*/ vm_throw_reference_error(21, 1, 999, 13, 5, 12);
    /*1755b*/ r14 = "query";
    /*1755b*/ r8 = r12[r13];
    /*17569*/ r9 = r8[r14];
    /*17569*/ r7 = {};
    /*17573*/ r15 = "name";
    /*17573*/ vm_decode_defprop(15, 11, 7, 536, 3, 15);
    /*17581*/ r7 = r9.call(r8, r7);
    /*17591*/ r7 = r7.then(r18);
    /*175af*/ r7 = r7.catch(r19);
    /*175af*/ return r7;
}

