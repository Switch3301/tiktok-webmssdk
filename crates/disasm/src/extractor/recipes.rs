use crate::ir::op::OpKind;

fn sq(x: &str) -> String {
    crate::strings::squeeze(x)
}

fn has(hay: &str, needle: &str) -> bool {
    hay.contains(&sq(needle))
}

fn eq(hay: &str, needle: &str) -> bool {
    hay == sq(needle)
}

fn cnt(hay: &str, needle: &str) -> usize {
    hay.matches(&sq(needle)).count()
}

pub fn name_from_source(src: &str) -> Option<&'static str> {
    let s = crate::strings::squeeze(src);

    if has(&s, "n.o.pop()") && has(&s, "n.N.pop().v") {
        return Some("catch_pop");
    }
    if has(&s, "throw J(n,") && s.len() < 60 {
        return Some("throw_slot");
    }

    if has(&s, "Q(n, N(n), t(J(n, N(n))))") || (has(&s, "(J(n, N(n)))") && s.len() < 60) {
        return Some("typeof_slot");
    }
    if has(&s, "n.N.push({") && has(&s, "v: J(n,") {
        return Some("exc_push");
    }

    if has(&s, "n.M = ") && has(&s, "= D(n)") && !has(&s, "n.o.") && !has(&s, "J(n,") && s.len() < 70 {
        return Some("jump_abs");
    }
    if has(&s, "n.o.pop(); n.M =") && has(&s, "= D(n)") {
        return Some("frame_pop_jump");
    }
    if has(&s, "n.o.push(") && has(&s, "n.M =") {
        return Some("frame_push_jump");
    }

    {
        let loads = cnt(&s, "M[") + cnt(&s, "b[");
        if loads >= 2 && has(&s, "Q(n,") && !has(&s, "w[") && !has(&s, "m[") {
            return Some("load_const_b_dual");
        }
        if loads == 1 && has(&s, "Q(n,") && !has(&s, "w[") && !has(&s, "m[") && s.len() < 110 {
            return Some("load_const_b");
        }
    }

    if has(&s, ".A;") && has(&s, "j(") && has(&s, "S(n,") {
        if cnt(&s, "for (") >= 2 {
            return Some("parent_scope_dual_access");
        }
        return Some("parent_scope_access");
    }

    if has(&s, "J(n,") && has(&s, ")[J(n,") && has(&s, "] = J(n,") {
        if has(&s, "n.M =") {
            return Some("member_assign_jump");
        }
        return Some("member_assign");
    }

    if has(&s, "n.o.pop();") && has(&s, "Q(n, t, n.N.pop().v)") { return Some("catch_pop"); }
    if eq(&s, "function(n) { n.o.pop(); }") { return Some("frame_pop"); }
    if has(&s, "n.o.push({") { return Some("frame_push"); }

    if eq(&s, "function(n) { throw J(n, N(n)); }") { return Some("throw_slot"); }
    if has(&s, "throw new ReferenceError(") && has(&s, "is not defined") && has(&s, "h[") { return Some("global_get_or_throw"); }
    if has(&s, "new ReferenceError(") && !has(&s, "in h") { return Some("throw_reference_error"); }

    if eq(&s, "function(n) { var t = N(n), r = N(n); Q(n, t, b[r]); }") { return Some("load_const_b"); }

    if has(&s, " = m[") && has(&s, " + \":\" + ") && has(&s, "w[") && has(&s, " = p(") {
        if has(&s, "Object.defineProperty(") && has(&s, "h[") { return Some("decode_defprop_globalget"); }
        if has(&s, "Object.defineProperty(") { return Some("decode_defprop"); }
        if has(&s, "h[") && has(&s, "is not defined") { return Some("decode_global_get"); }
        if cnt(&s, " = m[") >= 4 { return Some("decode_dual_key"); }
        return Some("decode_key");
    }

    if has(&s, "Object.defineProperty(J(n,") && has(&s, "value: J(n,") { return Some("define_property"); }

    if has(&s, "Q(n, N(n), I(n))") && s.len() < 80 { return Some("load_u8_imm"); }
    if has(&s, "Q(n, N(n), C(n,") { return Some("post_increment"); }

    if has(&s, "for (var c = n, f = 0; f < ") && has(&s, "c = c.A") && has(&s, "j(n,") && has(&s, "S(c,") {
        return Some("parent_scope_dual_access");
    }
    if has(&s, "c = c.A") && has(&s, "j(n, ") && has(&s, "S(c,") { return Some("parent_scope_access"); }

    if has(&s, "Uint8Array") && has(&s, "r.length >> 1") && has(&s, "charCodeAt(c++)") { return Some("hex_to_bytes"); }
    if has(&s, "regeneratorRuntime") || has(&s, "\"function\" == typeof Symbol ? Symbol") && has(&s, "Object.defineProperty") { return Some("regenerator_runtime_init"); }
    if has(&s, "(o >>> 5 ^ i << 2)") && has(&s, "(i >>> 3 ^ o << 4)") { return Some("xxtea_mix"); }
    if has(&s, "& 0xFFFFFFFF") || has(&s, "4294967295 & r") { return Some("u32_mask"); }
    if has(&s, "String.fromCharCode.apply(null") && has(&s, "(t, r, i) {") {
        return Some("string_pack_to_chars");
    }
    if has(&s, "String.fromCharCode.apply(null") && has(&s, "u.length < r.length") {
        return Some("strdata_generate");
    }
    if has(&s, "String.fromCharCode.apply(null") { return Some("str_from_codes"); }
    if has(&s, "\"[object Boolean]\"") && has(&s, "\"[object Array]\"") { return Some("js_typeof_tag"); }
    if has(&s, "window.localStorage") && has(&s, "getItem") { return Some("localstorage_get"); }
    if has(&s, "sessionStorage") && has(&s, "getItem") { return Some("storage_get_layered"); }
    if has(&s, "navigator.plugins") && has(&s, "suffixes") { return Some("plugin_fingerprint"); }
    if has(&s, "new Uint8Array") && has(&s, "b64") || has(&s, "charCodeAt(c++)") && has(&s, "Math.floor(n.length / 4 * 3)") { return Some("base64_decode"); }
    if has(&s, "RTCPeerConnection") { return Some("webrtc_check"); }
    if has(&s, "_ztcaPDPoP") { return Some("ztca_hook"); }
    if has(&s, "document.cookie.split") && has(&s, "__ac_testid") { return Some("cookie_extract_actestid"); }
    if has(&s, "_mssdk._enablePathListRegex") { return Some("path_enabled_check"); }
    if has(&s, "\"ConfigException\"") { return Some("config_exception_set"); }
    if has(&s, "\"passive\"") && has(&s, "addEventListener") { return Some("passive_listener_check"); }
    if has(&s, "window.RTCPeerConnection") { return Some("webrtc_features"); }
    if has(&s, "new URL(") && has(&s, "serviceHostname") { return Some("service_url_init"); }
    if has(&s, "fetchBundleURL") { return Some("fetch_bundle_url"); }
    if has(&s, "content-type") && has(&s, "Request") { return Some("request_content_type"); }
    if has(&s, "t.A.u[838].v.WEBGL") { return Some("webgl_fingerprint"); }
    if has(&s, "t.A.u[842].v.call") && has(&s, ".webglData") { return Some("webgl_data_extract"); }
    if has(&s, "(1048576") || has(&s, "1 << 20") { return Some("math_unknown"); }
    if has(&s, "Math.random()") && has(&s, "sendEvent") { return Some("sample_and_send_event"); }
    if has(&s, "SIZE")  && has(&s, "getParameter") { return Some("webgl_getparameter"); }
    if has(&s, "window.dispatchEvent") || has(&s, "document.dispatchEvent") { return Some("dispatch_event"); }
    if has(&s, "__esModule") && has(&s, "Reflect.construct") { return Some("import_interop"); }
    if has(&s, "Array.isArray") && has(&s, "Symbol.iterator") && has(&s, "@@iterator") { return Some("iterable_to_array"); }
    if has(&s, "null == i || i > r.length") && has(&s, "new Array(i)") { return Some("array_slice_copy"); }
    if has(&s, "function(n) { if (Array.isArray(n)) return n; }") { return Some("unwrap_array"); }
    if has(&s, "/^[\\x00-\\x7f]*$/.test(r)") { return Some("ascii_check_or_utf8"); }
    if has(&s, "String.fromCharCode(255 & n[r], n[r] >>> 8)") || has(&s, "String.fromCharCode(n[r] >>> 24 & 255") { return Some("uint32_to_string"); }
    if has(&s, "i.length >> 2") && has(&s, "<< 24") { return Some("string_to_uint32_array"); }
    if has(&s, "scmVersion") && has(&s, "sdkVersion") { return Some("send_versioned_event"); }
    if has(&s, "get: function(n) { return i[n]; }") && has(&s, "push: function(n)") { return Some("ringbuffer_create"); }
    if has(&s, "Math.floor((i.length + 3) / 4)") { return Some("str_to_u32_array"); }
    if has(&s, "\"&\" + e + \"=\" + i[u]") { return Some("build_querystring"); }
    if has(&s, "setTimeout(function() { document.dispatchEvent") { return Some("dispatch_after_load"); }
    if has(&s, "removeEventListener") { return Some("remove_listeners"); }
    if has(&s, "t.A.A.u[880].v.regionConf") { return Some("region_url_select"); }
    if has(&s, "t.A.u[1003].v.apply(t.u[5], t.u[6])") { return Some("call_slot_1003_apply"); }
    if has(&s, "t.A.u[1048].v = r") && has(&s, "t.A.u[1049].v = 0") { return Some("prng_init"); }
    if has(&s, "t.A.u[856].v.call(undefined, t.A.u[1048].v, 8)") { return Some("prng_next_double"); }
    if has(&s, "u[t] = { v: undefined }") && has(&s, "for") && has(&s, "i < 1064") { return Some("init_heap_slots_808_1064"); }
    if has(&s, "t.A.A.u[1062].v.call(undefined)") { return Some("call_fn_1062"); }
    if has(&s, "t.A.A.u[844].v.__ac_testid") { return Some("store_actestid"); }
    if has(&s, "t.A.u[997].v =") && has(&s, ".u[23].v.call(undefined, function(t)") { return Some("install_bundle_fetcher"); }
    if has(&s, "(n.A.u[1003].v = n.A.u[831].v.call") { return Some("install_async_runner"); }
    if has(&s, "t.A.u[953].v.fromSetTimeout") { return Some("signals_sentinel_check"); }
    if has(&s, "ztcaConfig") && has(&s, "serviceURL") { return Some("ztca_config_fetch"); }
    if has(&s, "t.A.u[1023].v = r") { return Some("store_slot_1023"); }
    if has(&s, "t.A.u[826].v") && has(&s, "t.A.u[825].v") { return Some("load_dispatch_flag"); }

    if has(&s, "\"X-Bogus\"") && has(&s, "\"X-Gnarly\"") { return Some("xsign_build_query"); }
    if has(&s, "\"X-Tts-Oec-Bsid\"") { return Some("strip_bsid_from_query"); }
    if has(&s, "\"X-Bogus\"") { return Some("xbogus_header_append"); }
    if has(&s, "\"X-Gnarly\"") { return Some("xgnarly_header_append"); }
    if has(&s, "r[u] ^ r[i]") && has(&s, "16)") && has(&s, "12)") && has(&s, "8)") && has(&s, "7)") { return Some("chacha20_quarter_round"); }
    if has(&s, "e[f] = f") && has(&s, "i.charCodeAt(a % i.length)") && has(&s, "for (var a = 0; a < 256; a++)") { return Some("rc4_encrypt"); }
    if has(&s, "1e5") && has(&s, "0x5bd1e995") { return Some("murmur_like_hash"); }
    if has(&s, "3735928559") { return Some("djb2_hash"); }
    if has(&s, "(1732584193)") || has(&s, "1732584193") { return Some("md5_init"); }
    if has(&s, "1779033703") || has(&s, "-205731576") { return Some("sha256_init"); }
    if has(&s, "new Array(u + 1)") && has(&s, "e >> 2") { return Some("str_to_uint32_array_xxtea"); }
    if has(&s, "Math.floor(n.length / 4 * 3)") { return Some("base64_decode"); }

    if has(&s, "\"mmmmmmmmmmlli\"") { return Some("font_fingerprint"); }
    if has(&s, "window._mssdk.cacheOpts") && has(&s, "not bee initialized") { return Some("mssdk_cacheopts_check"); }
    if has(&s, "window._mssdk._enableSDIPathListRegex") { return Some("sdi_path_check"); }
    if has(&s, "sf16-website-login") || has(&s, "tiktokcdn") { return Some("loader_bundle_url_validate"); }
    if has(&s, "Object.getOwnPropertyNames(window).some") { return Some("window_prop_detect"); }

    if has(&s, "n.N.length > 0") && has(&s, "n.o.length > 0") && has(&s, "\"0\" == t.t") { return Some("control_flow_dispatcher"); }

    if eq(&s, "function(n) { Q(n, N(n), D(n)); }") { return Some("set_slot_u24"); }
    if eq(&s, "function(n) { Q(n, N(n), N(n)); }") { return Some("set_slot_u16"); }
    if eq(&s, "function(n) { Q(n, N(n), I(n)); }") { return Some("set_slot_u8"); }
    if eq(&s, "function(n) { n.u[4] = undefined; }") { return Some("clear_return"); }

    if has(&s, "t.A.u[849].v.call(undefined, t.A.u[850].v, r)") { return Some("dispatch_logger_sink"); }
    if has(&s, "t.A.u[833].v.push") { return Some("push_to_slot_833_chain"); }

    if has(&s, "n.u[4] = n.A.u[997].v.apply") { return Some("call_async_runner"); }
    if has(&s, "t.A.u[1043].v[r[e++]]") { return Some("bytes_to_hex_using_lut"); }
    if has(&s, "n.A.u[858].v.call(undefined, t, r, o)") { return Some("call_chacha_stream"); }
    if has(&s, "n.A.u[855].v.call") && has(&s, "t, 0, 4, 8, 12") { return Some("chacha20_double_round"); }
    if has(&s, "t.A.u[1061].v") { return Some("touch_slot_1061"); }
    if has(&s, "(function() { x(") && has(&s, ", t, this, arguments, 0, 11); })()") { return Some("invoke_inner_handler"); }

    if has(&s, "\"undefined\" == typeof exports") && has(&s, "byted_acrawler") { return Some("umd_export_byted_acrawler"); }

    if has(&s, "t.u[4] = t.A.u[997].v.apply(t.u[5], t.u[6])") { return Some("apply_fn_997_to_args"); }

    if has(&s, "t.A.A.u[850].v") && has(&s, "t.A.A.u[948].v.call") { return Some("call_fn_948_on_slot_850"); }
    if has(&s, "r << i | r >>> 32 - i") { return Some("u32_rotate_left"); }
    if has(&s, "r[12] = r[12] + 1 & 4294967295") { return Some("chacha_counter_inc"); }
    if has(&s, "(1<<8) - 1 | r >>> 24") || has(&s, "new RegExp(J(n, t)") { return Some("build_regexp"); }
    if has(&s, "__esModule && Object.prototype.hasOwnProperty.call(r, \"default\")") { return Some("import_default"); }
    if has(&s, "magic: 538969122") { return Some("build_signed_payload"); }
    if has(&s, "cacheOpts") && has(&s, "enablePat") { return Some("cacheopts_enabled_paths"); }
    if has(&s, "XMLHttpRequest()") && has(&s, "POST") { return Some("http_post_retry"); }
    if has(&s, "t.A.u[1002].v.apply") { return Some("apply_fn_1002_to_args"); }
    if has(&s, "window._xex && window._xex.r") { return Some("xex_signal"); }
    if has(&s, "true !== r.isTrusted") { return Some("check_istrusted"); }
    if has(&s, "\"complete\" === document.readyState") { return Some("readystate_complete_dispatch"); }
    if has(&s, "t.A.A.u[880].v.regionConf.host") && has(&s, "r.indexOf(i)") { return Some("region_host_matches"); }
    if has(&s, "n.A.u[1024].v") && has(&s, "\"next\":") { return Some("observer_setup"); }
    if has(&s, "function(n) { n.u[4] = \"\"; }") { return Some("load_empty_string"); }
    if has(&s, "function(n) { Q(n, N(n), function(n, t)") && has(&s, "n.u[t].v--") { return Some("post_decrement"); }
    if has(&s, "function(n) { var r = N(n); N(n); N(n); Q(n, N(n), J(n, t)[J(n, i)]") { return Some("propset_cross_scope"); }
    if has(&s, "for (var t = N(n), r = N(n), i = I(n), o = n, e = 0; e < i; e++) o = o.A;") && has(&s, "j(n, t, S(o, r))") { return Some("load_from_parent_scope_n_steps"); }
    if has(&s, "enableSlardar") && has(&s, "enableLazyload") { return Some("assemble_slardar_config"); }
    if has(&s, "\"init\"") && has(&s, "bid: \"webmssdk\"") { return Some("slardar_init_call"); }
    if has(&s, "function(n, t) { c.forEach") { return Some("observer_emit_to_all"); }
    if has(&s, "r[0] = r[0]") && has(&s, "r[1] = r[1]") { return Some("md5_like_padding"); }
    if has(&s, "dataType: r, strData: i") { return Some("build_payload_envelope"); }
    if has(&s, "window.sessionStorage && window.sessionStorage.setItem") && has(&s, "document.cookie") { return Some("storage_set_tri"); }
    if has(&s, "Object.prototype.toString.call") && has(&s, "slice(8, -1)") && has(&s, "\"Object\"") { return Some("typeof_object_deep"); }
    if has(&s, "XMLHttpRequest()") { return Some("xhr_post_with_retry"); }
    if has(&s, "function(n) { var t = n, r = t.u[6][0]; t.u[4] = r && r.__esModule") { return Some("resolve_esmodule_default"); }
    if eq(&s, "function(n) { n.u[4] = undefined; }") { return Some("clear_return"); }

    if has(&s, "new Promise(function(i) { setTimeout(function() { try") { return Some("observer_subscribe"); }
    if has(&s, "n[r] >>> 16 & 255, n[r] >>> 24 & 255") { return Some("uint32_array_to_str"); }
    if has(&s, "n.A.A.u[1028].v[i]") && has(&s, "lastChanceUrl") { return Some("resolve_report_urls"); }
    if has(&s, "n.A.u[1024].v = true") && has(&s, "n.A.u[909].v") { return Some("install_one_shot_observer"); }
    if has(&s, "r.PLUGIN") && has(&s, "navigator.plugins") { return Some("plugin_list_collect"); }
    if has(&s, "function(n) { var r = N(n), o = N(n), u = N(n), f = N(n); N(n); N(n); N(n); N(n); Q(n, r, J(n, t)[J(n, i)] = J(n, f))") { return Some("dual_propset_scope"); }
    if has(&s, "n.u[t].v--") { return Some("post_decrement_inline"); }
    if has(&s, "window.localStorage && window.localStorage.setItem") && !has(&s, "sessionStorage") { return Some("localstorage_set"); }
    if has(&s, "Object.create(null)") && has(&s, "String.fromCharCode(e)") && has(&s, "finalize") { return Some("lzw_compress"); }
    if has(&s, "var r = N(t); Q(t, N(t), n(J(t, r)))") { return Some("typeof_of_slot"); }
    if has(&s, "regionConf.host") && has(&s, "-1 === r.indexOf(i)") { return Some("is_region_host"); }
    if has(&s, "\"[object Array]\" === Object.prototype.toString") { return Some("classify_value_type"); }

    None
}

pub fn into_op(name: &str) -> OpKind {
    OpKind::Custom { tag: name.to_string() }
}
