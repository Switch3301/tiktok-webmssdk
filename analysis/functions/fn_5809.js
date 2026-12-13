function fn_5809() {
    /*5809*/ r8 = ARGS[0];
    /*5809*/ r16 = 0;
    /*5811*/ r17 = 1;
    /*5816*/ goto_L_581b();

L_581b: ;
    /*581b*/ r20 = 22652;
    /*5826*/ r12 = "window";
    /*5826*/ vm_throw_reference_error(12, 5, 84);
    /*582e*/ r13 = "__web_idontknowwhyiwriteit__";
    /*582e*/ r9 = r12[r8];
    /*583c*/ r14 = "setItem";
    /*583c*/ r10 = r13;
    /*5848*/ r7 = r9[r14].call(r9, r10, r10);
    /*585a*/ r15 = "removeItem";
    /*5868*/ r7 = r9[r15].call(r9, r10);
    /*5868*/ r7 = true;
    /*5876*/ return r7;
    /*587c*/ vm_catch_pop(11);
    /*5880*/ return false;
}

