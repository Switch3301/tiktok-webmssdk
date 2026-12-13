function fn_e726() {
    /*e726*/ r13 = 0;
    /*e72e*/ r15 = 255;
    /*e736*/ r17 = 16;
    /*e75d*/ r10 = ARGS[0] >>> r13;
    /*e7cb*/ r7 = new "Uint8Array"([r10 >>> 24 & r15, r10 >>> r17 & r15, r10 >>> 8 & r15, r15 & r10]);
    /*e7d3*/ r7 = r24(r7);
    /*e7e3*/ r7 = r7.subarray(r13, r17);
    /*e7f5*/ r7 = fn_e803(r7);
    /*e7f5*/ return r7;
}

