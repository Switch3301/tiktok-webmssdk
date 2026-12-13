function fn_32e9() {
    /*32e9*/ r9 = ARGS[0];
    /*32e9*/ r21 = 0;
    /*32f1*/ r14 = "document";
    /*32f1*/ vm_parent_scope_access(1, 14, 1, 980, 25, 34);
    /*32fe*/ r10 = r9[r14];
    /*32fe*/ r7 = !r10;
    /*3314*/ return null;
    /*331a*/ r17 = "innerHTML";
    /*331a*/ r11 = r34(r10);
    /*332a*/ r16 = "<div><iframe></iframe></div>";
    /*332a*/ vm_member_assign(16, 219, 11, 5, 16, 17, 7);
    /*3356*/ r7 = r10.body.appendChild(r11);
    /*338c*/ goto_L_3395();

L_3395: ;
    /*33ad*/ goto_L_33c1();
    /*33b8*/ goto_L_33c1();

L_33c1: ;
    /*33dd*/ goto_L_33eb();
    /*33e2*/ goto_L_33eb();

L_33eb: ;
    /*33eb*/ return null;
}

