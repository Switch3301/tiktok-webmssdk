function fn_27fb() {
    /*280b*/ r11 = new "ArrayBuffer"(2);
    /*2819*/ r8 = new "DataView"(r11);
    /*2835*/ r7 = r8.setUint16(0, ARGS[0], false);
    /*2843*/ r7 = new "Uint8Array"(r11);
    /*2851*/ return r7;
}

