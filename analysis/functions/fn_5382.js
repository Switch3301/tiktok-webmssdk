function fn_5382() {
    /*5382*/ r9 = ARGS[0];
    /*5382*/ r13 = 4;
    /*538a*/ r14 = 1;
    /*538a*/ r15 = 0;
    /*5392*/ r11 = "length";
    /*5392*/ vm_parent_scope_access(3, 11, 5, 988, 7, 23);
    /*53b7*/ r7 = ARGS[r14];
    /*53b7*/ goto_L_53e9();
    /*53c2*/ r10 = "Date";
    /*53c2*/ r12 = "now";
    /*53c2*/ vm_throw_reference_error(33, 1, 153, 12, 3, 10);
    /*53d0*/ r10 = "Date";
    /*53de*/ r7 = r10[r12].call(r10, );
    /*53de*/ goto_L_53e9();

L_53e9: ;
    /*53e9*/ r7 = r23(r9, r13, r7);
    /*53e9*/ return undefined;
    /*53fb*/ r8 = undefined;
    /*5405*/ r7 = r8 !== ARGS[r14];
    /*5413*/ goto_L_5418();

L_5418: ;
    /*5422*/ r29 = 2;
    /*5422*/ r30 = 3;
    /*542a*/ r31 = 1;
    /*542a*/ r32 = 0;
    /*5432*/ vm_parent_scope_dual_access(1, 1, 1002, 51, 900, 50);
    /*543e*/ vm_parent_scope_dual_access(1, 1, 1003, 53, 1004, 52);
    /*544a*/ goto_L_544f();

L_544f: ;
    /*544f*/ r35 = 21702;
    /*545a*/ r18 = "function";
    /*545a*/ r7 = r18;
    /*5466*/ r16 = "Object";
    /*5466*/ r19 = "getOwnPropertyDescriptor";
    /*5466*/ vm_throw_reference_error(72, 5, 306, 19, 5, 16);
    /*5474*/ r16 = "Object";
    /*5474*/ r8 = r16[r19];
    /*5482*/ r17 = "navigator";
    /*5482*/ r20 = "maxTouchPoints";
    /*5482*/ vm_throw_reference_error(21, 1, 117, 20, 5, 17);
    /*5490*/ r21 = "get";
    /*5490*/ r9 = r8.call(r16, r17, r20);
    /*54a2*/ r8 = r9[r21];
    /*54ae*/ r18 = "function";
    /*54ae*/ r7 = r18 == r8;
    /*54c6*/ vm_catch_pop(14);
    /*54ca*/ goto_L_54d3();

L_54d3: ;
    /*54d3*/ r17 = "navigator";
    /*54d3*/ r12 = r50(r17);
    /*54e3*/ goto_L_5505();
    /*54e8*/ goto_L_54fa();
    /*54f1*/ goto_L_54fa();

L_54fa: ;
    /*54fa*/ r10 = r30;
    /*5500*/ goto_L_54d3();

L_5505: ;
    /*5505*/ r41 = 21888;
    /*5510*/ r22 = "object";
    /*5510*/ r7 = r22;
    /*551c*/ r16 = "Object";
    /*551c*/ r19 = "getOwnPropertyDescriptor";
    /*551c*/ vm_throw_reference_error(72, 5, 306, 19, 5, 16);
    /*552a*/ r17 = "navigator";
    /*552a*/ r9 = r16[r19];
    /*5538*/ r23 = "connection";
    /*5538*/ r8 = r17[r23];
    /*5546*/ r16 = "Object";
    /*5546*/ r24 = "rtt";
    /*5546*/ vm_throw_reference_error(72, 5, 309, 24, 3, 16);
    /*5554*/ r8 = r9.call(r16, r8, r24);
    /*5560*/ r22 = "object";
    /*5560*/ r8 = r51(r8);
    /*5570*/ r7 = r22 === r8;
    /*5580*/ vm_catch_pop(15);
    /*5584*/ goto_L_558d();

L_558d: ;
    /*55c3*/ r52 = ("" + r10 + r12 + r30).includes("2");
    /*55ed*/ return {};
    /*55f3*/ goto_L_5605();
    /*55fc*/ goto_L_5605();

L_5605: ;
    /*560b*/ goto_L_558d();
}

