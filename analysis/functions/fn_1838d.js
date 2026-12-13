function fn_1838d() {
    /*1838d*/ r9 = ARGS[0];
    /*1838d*/ r18 = 0;
    /*183a1*/ r12 = "cefSharp";
    /*183b9*/ return true;
    /*183cf*/ r15 = "eoWebBrowserDispatcher";
    /*183dd*/ goto_L_183e2();

L_183e2: ;
    /*183f8*/ r14 = "eoapi";
    /*18406*/ goto_L_1840f();

L_1840f: ;
    /*18419*/ r13 = "CefSharp";
    /*18419*/ r8 = r13;
    /*18425*/ r7 = r8 === r9;
    /*18425*/ goto_L_18430();

L_18430: ;
    /*1843a*/ r28 = 99421 /* 0x1845d */;
    /*18445*/ r11 = "window";
    /*18445*/ vm_throw_reference_error(11, 5, 84);
    /*1844d*/ r7 = r11[r9];
    /*1845d*/ vm_catch_pop(10);
    /*18461*/ goto_L_18466();

L_18466: ;
    /*18466*/ return undefined;
    /*1846c*/ return true;
    /*18476*/ goto_L_18466();

L_184ad: ;
    /*184df*/ goto_L_184e4();

L_184e4: ;
    /*184e4*/ goto_L_184ad();
}

