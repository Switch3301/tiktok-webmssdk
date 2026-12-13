function fn_5655() {
    /*5655*/ r14 = 0;
    /*5655*/ r15 = 10;
    /*565d*/ r16 = 2;
    /*5667*/ r8 = r14;
    /*5672*/ goto_L_5677();

L_5677: ;
    /*5677*/ r7 = r8 < r15;
    /*568d*/ r10 = "Math";
    /*568d*/ r11 = "random";
    /*568d*/ vm_throw_reference_error(31, 1, 32, 11, 3, 10);
    /*569b*/ r10 = "Math";
    /*56a9*/ r9 = r10[r11].call(r10, );
    /*56b7*/ r7 = r26.includes(r9);

L_56d1: ;
    /*56d1*/ goto_L_5677();
    /*56da*/ return undefined;
    /*56e0*/ goto_L_56e9();

L_56e9: ;
    /*56f7*/ r7 = r26.push(r9);
    /*56f7*/ goto_L_56d1();
}

