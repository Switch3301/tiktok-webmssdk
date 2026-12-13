function fn_5704() {
    /*5704*/ r18 = 2;
    /*5704*/ r19 = 3;
    /*570c*/ r20 = 1;
    /*570c*/ r21 = 1000;
    /*5715*/ vm_parent_scope_dual_access(1, 1, 1006, 29, 1007, 28);
    /*5721*/ r12 = "Math";
    /*5721*/ vm_parent_scope_access(12, 1, 31, 1008, 30, 1);
    /*573c*/ r10 = r12.random.call("Math", );
    /*5758*/ r7 = r28.includes(r10);
    /*576a*/ goto_L_5773();

L_5773: ;
    /*5781*/ r7 = r28.push(r10);
    /*57b9*/ r9 = "Math".random();
    /*57dd*/ r11 = "Math".floor(r19 * r9 + r20);
    /*57f9*/ r7 = "setTimeout".call(undefined, r30, r21 * r11);
    /*57f9*/ return undefined;
}

