function fn_171ec() {
    /*171ec*/ r13 = 0;
    /*171ec*/ r14 = 1;
    /*171f4*/ r15 = 3;
    /*171f4*/ r16 = 2;
    /*171fc*/ vm_parent_scope_dual_access(1, 1, 35, 22, 36, 21);
    /*17208*/ r10 = "drawImage";
    /*17208*/ vm_parent_scope_access(5, 10, 1, 37, 998, 23);
    /*17215*/ r7 = r21[r10].call(r21, r22, r13, r13);
    /*17229*/ r11 = "getImageData";
    /*17235*/ r8 = r21[r11].call(r21, r13, r13, r14, r14);
    /*17259*/ r9 = r13 === r8.data[r15];
    /*17267*/ r7 = {};
    /*1726f*/ r12 = "data";
    /*1726f*/ r8 = r16 + r9;
    /*1727d*/ vm_define_property(12, 7, 8);
    /*17285*/ r7 = r23(r7);
    /*17285*/ return undefined;
}

