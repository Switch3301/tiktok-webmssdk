function fn_f8e3() {
    /*f8e3*/ r11 = ARGS[0];
    /*f8e3*/ r25 = 1;
    /*f8eb*/ vm_parent_scope_dual_access(3, 3, 1123, 39, 1124, 38);
    /*f8f7*/ r16 = "ok";
    /*f8f7*/ vm_parent_scope_access(1, 16, 1, 20, 703, 40);

L_f930: ;
    /*f930*/ return r11;
    /*f936*/ return r11;
    /*f94a*/ r12 = new "URL"(r11.url);
    /*f99c*/ r8 = r12.host.indexOf("window".location.host);
    /*f9d2*/ r7 = r11.headers.get("x-ms-token");
    /*f9e2*/ r13 = r7;
    /*f9fe*/ r7 = r38(r12.href);
    /*f9fe*/ goto_L_fa0b();

L_fa0b: ;
    /*fa23*/ r7 = r39(r11.url, r40, r13);
    /*fa31*/ goto_L_f930();
}

