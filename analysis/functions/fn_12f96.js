function fn_12f96() {
    /*12f96*/ r11 = ARGS[0];
    /*12f96*/ r12 = ARGS[1];
    /*12f9e*/ r27 = 0;
    /*12f9e*/ r28 = 1;
    /*12fa6*/ r15 = "Array";
    /*12fa6*/ r18 = "isArray";
    /*12fa6*/ vm_throw_reference_error(60, 3, 61, 18, 5, 15);
    /*12fb4*/ r7 = r15[r18];
    /*12fde*/ r15 = "Array";
    /*12fde*/ r8 = r7.call(r15, "window"._mssdk._enablePathList);
    /*12ff8*/ r16 = "window";
    /*12ff8*/ r9 = [];
    /*13002*/ r19 = "_mssdk";
    /*13002*/ r8 = r16[r19];
    /*13010*/ r20 = "_enablePathList";
    /*13010*/ vm_member_assign(20, 783, 8, 1, 9, 20, 8);
    /*13020*/ r16 = "window";
    /*13020*/ r8 = [];
    /*1302a*/ r19 = "_mssdk";
    /*1302a*/ r7 = r16[r19];
    /*13038*/ r21 = "_enablePathListRegex";
    /*13038*/ vm_member_assign(21, 784, 7, 3, 8, 21, 10);
    /*13048*/ goto_L_1304d();

L_1304d: ;
    /*1304d*/ r13 = r27;
    /*1304d*/ goto_L_130b1();
    /*13056*/ r15 = "Array";
    /*13056*/ r18 = "isArray";
    /*13056*/ vm_throw_reference_error(60, 3, 61, 18, 5, 15);
    /*13064*/ r7 = r15[r18];
    /*13080*/ r21 = "_enablePathListRegex";
    /*1308e*/ r15 = "Array";
    /*1308e*/ r8 = r7.call(r15, "window"._mssdk[r21]);
    /*1309e*/ goto_L_130a3();

L_130a3: ;

L_130b1: ;
    /*130b1*/ r22 = "length";
    /*130d5*/ r8 = r12[r13];

L_130e5: ;
    /*130e5*/ r7 = r13++;
    /*130e5*/ goto_L_130b1();
    /*130f8*/ r16 = "window";
    /*130f8*/ r19 = "_mssdk";
    /*130f8*/ vm_throw_reference_error(84, 5, 85, 19, 3, 16);
    /*13106*/ r20 = "_enablePathList";
    /*13130*/ r7 = r16[r19][r20].push(r12[r13]);
    /*1314e*/ r21 = "_enablePathListRegex";
    /*1314e*/ r7 = "window"._mssdk[r21];
    /*1315c*/ r24 = "push";
    /*1316a*/ r17 = "RegExp";
    /*13178*/ r9 = new r17(r12[r13]);
    /*13180*/ r8 = r7[r24].call(r7, r9);
    /*13180*/ goto_L_130e5();
    /*1318d*/ r7 = -r28;
    /*13193*/ r16 = "window";
    /*13193*/ r19 = "_mssdk";
    /*13193*/ vm_throw_reference_error(84, 5, 85, 19, 3, 16);
    /*131a1*/ r20 = "_enablePathList";
    /*131af*/ r23 = "indexOf";
    /*131af*/ r9 = r16[r19][r20];
    /*131bd*/ r10 = r9[r23];
    /*131cb*/ r8 = r10.call(r9, r12[r13]);
    /*131d5*/ r8 = r7 === r8;
    /*131d5*/ goto_L_131e0();

L_131e0: ;
    /*131e0*/ r7 = r8;
    /*131ee*/ r15 = "Array";
    /*131ee*/ r18 = "isArray";
    /*131ee*/ vm_throw_reference_error(60, 3, 61, 18, 5, 15);
    /*131fc*/ r7 = r15[r18];
    /*13226*/ r15 = "Array";
    /*13226*/ r8 = r7.call(r15, "window"._mssdk._enableSDIPathList);
    /*13240*/ return undefined;
    /*13246*/ r16 = "window";
    /*13246*/ r9 = [];
    /*13250*/ r19 = "_mssdk";
    /*13250*/ r8 = r16[r19];
    /*1325e*/ r25 = "_enableSDIPathList";
    /*1325e*/ vm_member_assign(25, 785, 8, 1, 9, 25, 8);
    /*1326e*/ r16 = "window";
    /*1326e*/ r8 = [];
    /*13278*/ r19 = "_mssdk";
    /*13278*/ r7 = r16[r19];
    /*13286*/ r26 = "_enableSDIPathListRegex";
    /*13286*/ vm_member_assign(26, 786, 7, 1, 8, 26, 10);
    /*13296*/ goto_L_1329b();

L_1329b: ;
    /*1329b*/ r14 = r27;
    /*1329b*/ goto_L_132ff();
    /*132a4*/ r15 = "Array";
    /*132a4*/ r18 = "isArray";
    /*132a4*/ vm_throw_reference_error(60, 3, 61, 18, 5, 15);
    /*132b2*/ r7 = r15[r18];
    /*132ce*/ r26 = "_enableSDIPathListRegex";
    /*132dc*/ r15 = "Array";
    /*132dc*/ r8 = r7.call(r15, "window"._mssdk[r26]);
    /*132ec*/ goto_L_132f1();

L_132f1: ;

L_132ff: ;
    /*132ff*/ r22 = "length";
    /*13323*/ r8 = r12[r14];

L_13333: ;
    /*13333*/ r7 = r14++;
    /*13333*/ goto_L_132ff();
    /*1333c*/ r16 = "window";
    /*1333c*/ r19 = "_mssdk";
    /*1333c*/ vm_throw_reference_error(84, 5, 85, 19, 3, 16);
    /*1334a*/ r25 = "_enableSDIPathList";
    /*13374*/ r7 = r16[r19][r25].push(r12[r14]);
    /*13392*/ r26 = "_enableSDIPathListRegex";
    /*13392*/ r7 = "window"._mssdk[r26];
    /*133a0*/ r24 = "push";
    /*133ae*/ r17 = "RegExp";
    /*133bc*/ r9 = new r17(r12[r14]);
    /*133c4*/ r8 = r7[r24].call(r7, r9);
    /*133c4*/ goto_L_13333();
    /*133d1*/ r7 = -r28;
    /*133d7*/ r16 = "window";
    /*133d7*/ r19 = "_mssdk";
    /*133d7*/ vm_throw_reference_error(84, 5, 85, 19, 3, 16);
    /*1340f*/ r8 = r16[r19]._enableSDIPathList.indexOf(r12[r14]);
    /*13419*/ goto_L_13424();

L_13424: ;
}

