function fn_1400d() {
    /*1400d*/ r21 = 1;
    /*1400d*/ r22 = 0;
    /*14015*/ r13 = "constructor";
    /*1401f*/ r11 = [][r13];
    /*1401f*/ goto_L_1402a();

L_1402a: ;
    /*1402a*/ r25 = 82014 /* 0x1405e */;
    /*14035*/ r14 = "toFixed";
    /*14035*/ r9 = -r21;
    /*14049*/ r8 = -r21;
    /*1404f*/ r7 = r9[r14].call(r9, r8);
    /*14059*/ goto_L_140ee();
    /*1405e*/ vm_catch_pop(12);
    /*140a6*/ r8 = (r11 + "").split(r11.name);
    /*140c4*/ r8 = r8.join("");
    /*140e2*/ return r12.message.length + r8.length;

L_140ee: ;
    /*140ee*/ return r22;
}

