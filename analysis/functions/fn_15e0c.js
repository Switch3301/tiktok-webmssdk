function fn_15e0c() {
    /*15e0c*/ r22 = 0;
    /*15e0c*/ r23 = 1;
    /*15e14*/ r24 = 2;
    /*15e19*/ r13 = "at .* \\(.+:\\d+:\\d+\\)";
    /*15e19*/ r7 = [];
    /*15e23*/ r14 = "";
    /*15e23*/ vm_decode_key(3, 6, 14, 14, 13, 9);
    /*15e31*/ r15 = "[^@]*@$";
    /*15e31*/ r7.push(r9);
    /*15e3d*/ r14 = "";
    /*15e3d*/ vm_decode_key(3, 6, 14, 14, 15, 8);
    /*15e4b*/ r16 = "@debugger eval code:\\d+:\\d+";
    /*15e4b*/ r7.push(r8);
    /*15e57*/ r14 = "";
    /*15e57*/ vm_decode_key(3, 6, 14, 14, 16, 8);
    /*15e65*/ r7.push(r8);
    /*15e7b*/ goto_L_15e84();

L_15e84: ;
    /*15ec2*/ r8 = r7[r22].test("");

L_15edc: ;
    /*15edc*/ goto_L_15e84();
    /*15eef*/ return {};
    /*15f07*/ goto_L_15f1d();
    /*15f18*/ goto_L_15f1d();

L_15f1d: ;
    /*15f1d*/ goto_L_15edc();
}

