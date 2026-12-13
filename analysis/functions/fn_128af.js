function fn_128af() {
    /*128af*/ r9 = ARGS[0];
    /*128af*/ r13 = 1;
    /*128b7*/ r14 = 0;
    /*128c1*/ r11 = "length";
    /*128df*/ r7 = ARGS[r13];
    /*128df*/ goto_L_12911();
    /*128ea*/ r10 = "Date";
    /*128ea*/ r12 = "now";
    /*128ea*/ vm_throw_reference_error(33, 1, 153, 12, 3, 10);
    /*128f8*/ r10 = "Date";
    /*12906*/ r7 = r10[r12].call(r10, );
    /*12906*/ goto_L_12911();

L_12911: ;
    /*12911*/ r7 = r22(r9, r13, r7);
    /*12911*/ return undefined;
    /*1293b*/ goto_L_12940();

L_12940: ;
}

