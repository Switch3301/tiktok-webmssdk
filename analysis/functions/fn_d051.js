function fn_d051() {
    /*d057*/ r23 = undefined;
    /*d05d*/ r21 = ARGS[0];
    /*d062*/ r10 = 1664525 /* 0x19660d */;
    /*d069*/ r11 = 2;
    /*d069*/ r12 = 32;
    /*d071*/ r13 = fn_d0b6/*heap=13*/;
    /*d07a*/ r15 = 1013904223 /* 0x3c6ef35f */;
    /*d080*/ r20 = r10;
    /*d080*/ r22 = r15;
    /*d08a*/ r8 = "Math";
    /*d08a*/ r9 = "pow";
    /*d08a*/ vm_throw_reference_error(31, 1, 173, 9, 3, 8);
    /*d098*/ r8 = "Math";
    /*d0a6*/ r23 = r8[r9].call(r8, r11, r12);
    /*d0a6*/ return r13;
}

