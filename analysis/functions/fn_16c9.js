function fn_16c9() {
    /*16c9*/ r9 = ARGS[0];
    /*16ea*/ r8 = r9.getExtension("EXT_texture_filter_anisotropic");
    /*170a*/ r7 = r9.getExtension("MOZ_EXT_texture_filter_anisotropic");
    /*171a*/ goto_L_171f();

L_171f: ;
    /*173b*/ r8 = r9.getExtension("WEBKIT_EXT_texture_filter_anisotropic");
    /*174b*/ goto_L_1750();

L_1750: ;
    /*177a*/ r11 = r9.getParameter(r7.MAX_TEXTURE_MAX_ANISOTROPY_EXT);
    /*1794*/ return null;
    /*179a*/ goto_L_17a3();

L_17a3: ;
    /*17a3*/ return 2;
}

