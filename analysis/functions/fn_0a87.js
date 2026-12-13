function fn_a87() {
    /*0a87*/ r9 = ARGS[0];
    /*0a87*/ r10 = ARGS[1];
    /*0a8f*/ r11 = ARGS[2];
    /*0a8f*/ r29 = 0;
    /*0a97*/ r30 = 1;
    /*0a97*/ r31 = fn_d18/*heap=43*/;
    /*0aa3*/ r32 = fn_ed6/*heap=46*/;
    /*0ab1*/ r17 = "null";
    /*0ab1*/ vm_parent_scope_access(5, 17, 1, 900, 50, 67);
    /*0abe*/ r12 = r17;
    /*0abe*/ r13 = r11[r10];
    /*0ae0*/ goto_L_aff();

L_aff: ;
    /*0aff*/ return true === r13;
    /*0b05*/ r18 = "true";
    /*0b11*/ goto_L_b2c();

L_b2c: ;
    /*0b2c*/ goto_L_aff();
    /*0b31*/ r19 = "false";
    /*0b31*/ r7 = r19;
    /*0b3d*/ goto_L_b64();
    /*0b42*/ r20 = "string";
    /*0b42*/ r8 = r20;
    /*0b4e*/ vm_typeof_slot(7, 13);

L_b64: ;
    /*0b64*/ goto_L_b2c();
    /*0b69*/ r7 = r66(r13);
    /*0b69*/ goto_L_b98();
    /*0b76*/ r21 = "number";
    /*0b76*/ r8 = r21;
    /*0b82*/ vm_typeof_slot(7, 13);
    /*0b88*/ r7 = r8 == r7;

L_b98: ;
    /*0b98*/ goto_L_b64();
    /*0b9d*/ r14 = "Number";
    /*0b9d*/ r22 = "isFinite";
    /*0b9d*/ vm_throw_reference_error(55, 3, 56, 22, 1, 14);
    /*0bab*/ r14 = "Number";
    /*0bb9*/ r7 = r14[r22].call(r14, r13);
    /*0bcb*/ r24 = "bigint";
    /*0bcb*/ r8 = r24;
    /*0bd7*/ vm_typeof_slot(7, 13);

L_bed: ;
    /*0bed*/ goto_L_b98();
    /*0bfe*/ r23 = "";
    /*0c0c*/ goto_L_c1a();
    /*0c11*/ r7 = r12;
    /*0c11*/ goto_L_c1a();

L_c1a: ;
    /*0c1a*/ goto_L_bed();
    /*0c1f*/ r15 = "JSON";
    /*0c1f*/ r25 = "";
    /*0c1f*/ vm_throw_reference_error(48, 5, 49, 25, 5, 15);
    /*0c2d*/ r15 = "JSON";
    /*0c3b*/ r7 = r15[r25].call(r15, r13);
    /*0c3b*/ goto_L_c6e();
    /*0c48*/ r26 = "object";
    /*0c48*/ r8 = r26;
    /*0c54*/ r7 = r67(r13);

L_c6e: ;
    /*0c6e*/ goto_L_bed();
    /*0c73*/ r27 = "toJSON";
    /*0c8b*/ r7 = undefined;
    /*0c8b*/ goto_L_c94();

L_c94: ;
    /*0c94*/ goto_L_c6e();
    /*0c99*/ r15 = "JSON";
    /*0c99*/ r25 = "";
    /*0c99*/ vm_throw_reference_error(48, 5, 49, 25, 5, 15);
    /*0ca7*/ r15 = "JSON";
    /*0cb5*/ r7 = r15[r25].call(r15, r13);
    /*0cb5*/ goto_L_cf0();
    /*0cc2*/ r16 = "Array";
    /*0cc2*/ r28 = "isArray";
    /*0cc2*/ vm_throw_reference_error(60, 3, 61, 28, 5, 16);
    /*0cd0*/ r16 = "Array";
    /*0cde*/ r7 = r16[r28].call(r16, r13);

L_cf0: ;
    /*0cf0*/ goto_L_c94();
    /*0cf5*/ r7 = r31(r9, r13);
    /*0cf5*/ goto_L_d13();
    /*0d04*/ r7 = r32(r9, r13);
    /*0d04*/ goto_L_d13();

L_d13: ;
    /*0d13*/ goto_L_cf0();
}

