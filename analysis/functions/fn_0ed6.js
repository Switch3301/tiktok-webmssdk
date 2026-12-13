function fn_ed6() {
    /*0ed6*/ r9 = ARGS[0];
    /*0ed6*/ r10 = ARGS[1];
    /*0ede*/ r32 = 0;
    /*0ee8*/ r20 = "includes";
    /*0ee8*/ vm_parent_scope_access(3, 20, 2, 912, 62, 47);
    /*0ef5*/ r8 = r9[r20];
    /*0ef5*/ r7 = r8.call(r9, r10);
    /*0f0f*/ r18 = "TypeError";
    /*0f0f*/ r7 = new r18();
    /*0f1b*/ vm_throw_slot(7);
    /*0f2d*/ r7 = r9.push(r10);
    /*0f4b*/ r11 = "Object".keys(r10);
    /*0f5b*/ r12 = [];
    /*0f5f*/ goto_L_f68();

L_f68: ;
    /*0f8c*/ r14 = r11[r32];
    /*0f8c*/ r15 = r46(r9, r14, r10);

L_fb6: ;
    /*0fb6*/ goto_L_f68();
    /*0fef*/ r8 = r47(r14);
    /*101b*/ r7 = r12.push(r8 + ":" + r15);
    /*101b*/ goto_L_fb6();
    /*1034*/ goto_L_1084();
    /*1053*/ r8 = r12.join(",");
    /*107f*/ goto_L_1084();

L_1084: ;
    /*1090*/ r7 = r9.pop();
    /*109e*/ return "{" + r8 + "}";
}

