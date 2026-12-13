function fn_786() {
    /*0786*/ r9 = ARGS[0];
    /*0786*/ r18 = 0;
    /*078e*/ r19 = 1114111 /* 0x10ffff */;
    /*0795*/ r20 = 65535;
    /*079b*/ r21 = 65536 /* 0x10000 */;
    /*07a2*/ r22 = 1024;
    /*07a2*/ r23 = 55296;
    /*07ac*/ r24 = 56320;
    /*07b2*/ r8 = r18;
    /*07c8*/ r7 = !(r8 <= r9 <= r19);
    /*07d6*/ r12 = "Error";
    /*07d6*/ r15 = "Failed to encode code point";
    /*07d6*/ vm_throw_reference_error(35, 1, 36, 15, 1, 12);
    /*07e4*/ r8 = new r12(r15);
    /*07ec*/ vm_throw_slot(8);
    /*07f6*/ r7 = r9 <= r20;
    /*0808*/ r13 = "String";
    /*0808*/ r16 = "fromCharCode";
    /*0808*/ vm_throw_reference_error(37, 3, 38, 16, 3, 13);
    /*0816*/ r13 = "String";
    /*0824*/ r7 = r13[r16].call(r13, r9);
    /*0824*/ return r7;
    /*0832*/ r14 = "Math";
    /*0832*/ r17 = "floor";
    /*0832*/ vm_throw_reference_error(31, 1, 34, 17, 1, 14);
    /*085c*/ r7 = r14[r17].call("Math", (r9 - r21) / r22);
    /*08a4*/ r7 = "String".fromCharCode(r7 + r23, (r9 - r21) % r22 + r24);
    /*08b6*/ return r7;
}

