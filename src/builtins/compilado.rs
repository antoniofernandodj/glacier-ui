//! Gerado de `src/builtins`; não edite. Ver `mod.rs`.

pub(crate) static TEXTOS: &[crate::aot::Texto] = {
#[allow(warnings, clippy::all)]
mod gerado {
use crate::aot::{self as a, C, Op, V};
fn t0(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".faixas");  }
fn t1(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".filme");  }
fn t2(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".menu_audio");  }
fn t3(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".menu_legenda");  }
fn t4(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".menu_velocidade");  }
fn t5(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".parado");  }
fn t6(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".sob");  }
fn t7(c: &C<'_>, o: &mut String) { o.push_str("accordion-body "); a::poe(c, "body_class", o);  }
fn t8(c: &C<'_>, o: &mut String) { o.push_str("accordion-head "); a::poe(c, "head_class", o);  }
fn t9(c: &C<'_>, o: &mut String) { o.push_str("accordion-mark "); a::poe(c, "mark_class", o);  }
fn t10(c: &C<'_>, o: &mut String) { o.push_str("accordion-sub "); a::poe(c, "sub_class", o);  }
fn t11(c: &C<'_>, o: &mut String) { o.push_str("alert alert-"); a::poe_ou(c, "variant", "info", o);  }
fn t12(c: &C<'_>, o: &mut String) { o.push_str("alert-description "); a::poe(c, "description_class", o);  }
fn t13(c: &C<'_>, o: &mut String) { o.push_str("alert-icon alert-icon-"); a::poe_ou(c, "variant", "info", o);  }
fn t14(c: &C<'_>, o: &mut String) { o.push_str("alert-title "); a::poe(c, "title_class", o);  }
fn t15(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_accept", o);  }
fn t16(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_action", o);  }
fn t17(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_click", o);  }
fn t18(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_close", o);  }
fn t19(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_destructive", o);  }
fn t20(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_reject", o);  }
fn t21(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_select", o); o.push_str(":"); a::poe(c, "cmd.id", o);  }
fn t22(c: &C<'_>, o: &mut String) { o.push_str("avatar-fallback "); a::poe(c, "fallback_class", o);  }
fn t23(c: &C<'_>, o: &mut String) { o.push_str("avatar-initials "); a::poe(c, "initials_class", o);  }
fn t24(c: &C<'_>, o: &mut String) { o.push_str("badge-text "); a::poe(c, "text_class", o);  }
fn t25(c: &C<'_>, o: &mut String) { o.push_str("bbox-accept "); a::poe(c, "accept_class", o);  }
fn t26(c: &C<'_>, o: &mut String) { o.push_str("bbox-destructive "); a::poe(c, "destructive_class", o);  }
fn t27(c: &C<'_>, o: &mut String) { o.push_str("bbox-reject "); a::poe(c, "reject_class", o);  }
fn t28(c: &C<'_>, o: &mut String) { o.push_str("card-subtitle "); a::poe(c, "subtitle_class", o);  }
fn t29(c: &C<'_>, o: &mut String) { o.push_str("chip-close "); a::poe(c, "close_class", o);  }
fn t30(c: &C<'_>, o: &mut String) { o.push_str("chip-label "); a::poe(c, "label_class", o);  }
fn t31(c: &C<'_>, o: &mut String) { o.push_str("command-hint "); a::poe(c, "hint_class", o);  }
fn t32(c: &C<'_>, o: &mut String) { o.push_str("command-item "); a::poe(c, "item_class", o);  }
fn t33(c: &C<'_>, o: &mut String) { o.push_str("commandlink-desc "); a::poe(c, "desc_class", o);  }
fn t34(c: &C<'_>, o: &mut String) { o.push_str("commandlink-title "); a::poe(c, "title_class", o);  }
fn t35(c: &C<'_>, o: &mut String) { o.push_str("dec:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t36(c: &C<'_>, o: &mut String) { o.push_str("dl-label "); a::poe(c, "label_class", o);  }
fn t37(c: &C<'_>, o: &mut String) { o.push_str("dl-value "); a::poe(c, "value_class", o);  }
fn t38(c: &C<'_>, o: &mut String) { o.push_str("drawer-panel "); a::poe(c, "panel_class", o);  }
fn t39(c: &C<'_>, o: &mut String) { o.push_str("edit:"); a::poe(c, "value", o);  }
fn t40(c: &C<'_>, o: &mut String) { o.push_str("edit:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t41(c: &C<'_>, o: &mut String) { o.push_str("field-description "); a::poe(c, "description_class", o);  }
fn t42(c: &C<'_>, o: &mut String) { o.push_str("field-error "); a::poe(c, "error_class", o);  }
fn t43(c: &C<'_>, o: &mut String) { o.push_str("field-label "); a::poe(c, "label_class", o);  }
fn t44(c: &C<'_>, o: &mut String) { o.push_str("fontselect-item fontselect-item-sel "); a::poe(c, "item_class", o); o.push_str(" "); a::poe(c, "selected_class", o);  }
fn t45(c: &C<'_>, o: &mut String) { o.push_str("fontselect-item "); a::poe(c, "item_class", o);  }
fn t46(c: &C<'_>, o: &mut String) { o.push_str("frame-box "); a::poe(c, "box_class", o);  }
fn t47(c: &C<'_>, o: &mut String) { o.push_str("frame-filled "); a::poe(c, "box_class", o);  }
fn t48(c: &C<'_>, o: &mut String) { o.push_str("groupbox-frame "); a::poe(c, "frame_class", o);  }
fn t49(c: &C<'_>, o: &mut String) { o.push_str("groupbox-title "); a::poe(c, "title_class", o);  }
fn t50(c: &C<'_>, o: &mut String) { o.push_str("inc:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t51(c: &C<'_>, o: &mut String) { o.push_str("inputgroup-addon "); a::poe(c, "addon_class", o);  }
fn t52(c: &C<'_>, o: &mut String) { o.push_str("kbd-text "); a::poe(c, "text_class", o);  }
fn t53(c: &C<'_>, o: &mut String) { o.push_str("listview-item listview-item-sel "); a::poe(c, "item_class", o); o.push_str(" "); a::poe(c, "selected_class", o);  }
fn t54(c: &C<'_>, o: &mut String) { o.push_str("listview-item "); a::poe(c, "item_class", o);  }
fn t55(c: &C<'_>, o: &mut String) { o.push_str("listview-sub "); a::poe(c, "sub_class", o);  }
fn t56(c: &C<'_>, o: &mut String) { o.push_str("notification-dot "); a::poe(c, "dot_class", o);  }
fn t57(c: &C<'_>, o: &mut String) { o.push_str("only:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "id", o);  }
fn t58(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe_ou(c, "mode", "single", o); o.push_str("|"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "it.id", o);  }
fn t59(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "fam", o);  }
fn t60(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "opt.id", o);  }
fn t61(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "tab.id", o);  }
fn t62(c: &C<'_>, o: &mut String) { o.push_str("player "); a::poe(c, "class", o);  }
fn t63(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if (a::ler(c, "f.selected")).verdadeiro() { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t64(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(0.5f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t65(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(0.75f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t66(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(1.0f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t67(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(1.25f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t68(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(1.5f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t69(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(2.0f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t70(c: &C<'_>, o: &mut String) { o.push_str("player-"); a::poe(c, "name", o);  }
fn t71(c: &C<'_>, o: &mut String) { o.push_str("sizegrip "); a::poe(c, "grip_class", o);  }
fn t72(c: &C<'_>, o: &mut String) { o.push_str("spinbox-step "); a::poe(c, "step_class", o);  }
fn t73(c: &C<'_>, o: &mut String) { o.push_str("splash-panel "); a::poe(c, "panel_class", o);  }
fn t74(c: &C<'_>, o: &mut String) { o.push_str("stackview-page "); a::poe(c, "page_class", o);  }
fn t75(c: &C<'_>, o: &mut String) { o.push_str("statusbar "); a::poe(c, "bar_class", o);  }
fn t76(c: &C<'_>, o: &mut String) { o.push_str("statusbar-message "); a::poe(c, "message_class", o);  }
fn t77(c: &C<'_>, o: &mut String) { o.push_str("tab tab-active "); a::poe(c, "tab_class", o); o.push_str(" "); a::poe(c, "tab_active_class", o);  }
fn t78(c: &C<'_>, o: &mut String) { o.push_str("tab "); a::poe(c, "tab_class", o);  }
fn t79(c: &C<'_>, o: &mut String) { o.push_str("tabs-page "); a::poe(c, "page_class", o);  }
fn t80(c: &C<'_>, o: &mut String) { o.push_str("toggle:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "id", o);  }
fn t81(c: &C<'_>, o: &mut String) { o.push_str("toolbar "); a::poe(c, "bar_class", o);  }
fn t82(c: &C<'_>, o: &mut String) { o.push_str("toolbutton-icon "); a::poe(c, "icon_class", o);  }
fn t83(c: &C<'_>, o: &mut String) { o.push_str("toolbutton-label "); a::poe(c, "label_class", o);  }
fn t84(c: &C<'_>, o: &mut String) { o.push_str("video:next_audio:"); a::poe(c, "name", o);  }
fn t85(c: &C<'_>, o: &mut String) { o.push_str("video:pause:"); a::poe(c, "name", o);  }
fn t86(c: &C<'_>, o: &mut String) { o.push_str("video:play:"); a::poe(c, "name", o);  }
fn t87(c: &C<'_>, o: &mut String) { o.push_str("video:seek:"); a::poe(c, "name", o);  }
fn t88(c: &C<'_>, o: &mut String) { o.push_str("video:select:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("audio")).texto()); o.push_str(":"); a::poe(c, "f.id", o);  }
fn t89(c: &C<'_>, o: &mut String) { o.push_str("video:select:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("subtitles")).texto());  }
fn t90(c: &C<'_>, o: &mut String) { o.push_str("video:select:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("subtitles")).texto()); o.push_str(":"); a::poe(c, "f.id", o);  }
fn t91(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-5.0f64)).texto());  }
fn t92(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-600.0f64)).texto());  }
fn t93(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-60.0f64)).texto());  }
fn t94(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(5.0f64)).texto());  }
fn t95(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(600.0f64)).texto());  }
fn t96(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(60.0f64)).texto());  }
fn t97(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(0.5f64)).texto());  }
fn t98(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(0.75f64)).texto());  }
fn t99(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.25f64)).texto());  }
fn t100(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.5f64)).texto());  }
fn t101(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.0f64)).texto());  }
fn t102(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(2.0f64)).texto());  }
fn t103(c: &C<'_>, o: &mut String) { o.push_str("video:speed_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-1.0f64)).texto());  }
fn t104(c: &C<'_>, o: &mut String) { o.push_str("video:speed_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.0f64)).texto());  }
fn t105(c: &C<'_>, o: &mut String) { o.push_str("video:toggle:"); a::poe(c, "name", o);  }
fn t106(c: &C<'_>, o: &mut String) { o.push_str("video:toggle_mute:"); a::poe(c, "name", o);  }
fn t107(c: &C<'_>, o: &mut String) { o.push_str("video:toggle_subtitles:"); a::poe(c, "name", o);  }
fn t108(c: &C<'_>, o: &mut String) { o.push_str("video:volume:"); a::poe(c, "name", o);  }
fn t109(c: &C<'_>, o: &mut String) { o.push_str("video:volume_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-0.05f64)).texto());  }
fn t110(c: &C<'_>, o: &mut String) { o.push_str("video:volume_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(0.05f64)).texto());  }
fn t111(c: &C<'_>, o: &mut String) { o.push_str("window:resize:"); a::poe_ou(c, "corner", "se", o);  }
fn t112(c: &C<'_>, o: &mut String) { o.push_str("window:toggle_fullscreen:"); o.push_str(&({ let mut s = String::new(); s.push_str("player-"); a::junta(c, "name", &mut s); V::Texto(s) }).texto());  }
fn t113(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && ((a::ler(c, "title")).verdadeiro() || (a::ler(c, "slot_top")).verdadeiro())))).texto()); }
fn v113(c: &C<'_>) -> Option<V> { Some(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && ((a::ler(c, "title")).verdadeiro() || (a::ler(c, "slot_top")).verdadeiro())))) }
fn b113(c: &C<'_>) -> bool { (!((a::ler(c, "parado")).verdadeiro()) && ((a::ler(c, "title")).verdadeiro() || (a::ler(c, "slot_top")).verdadeiro())) }
fn t114(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("error")))))).texto()); }
fn v114(c: &C<'_>) -> Option<V> { Some(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("error")))))) }
fn b114(c: &C<'_>) -> bool { (!((a::ler(c, "parado")).verdadeiro()) && a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("error")))) }
fn t115(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::contido(&(a::txt("audio")), &(a::ler(c, "features"))) && a::cmp(Op::Maior, &(a::chama(c, "len", &[a::ler(c, "faixas.audio")], &[])), &(V::Num(1.0f64)))))).texto()); }
fn v115(c: &C<'_>) -> Option<V> { Some(V::Bool((a::contido(&(a::txt("audio")), &(a::ler(c, "features"))) && a::cmp(Op::Maior, &(a::chama(c, "len", &[a::ler(c, "faixas.audio")], &[])), &(V::Num(1.0f64)))))) }
fn b115(c: &C<'_>) -> bool { (a::contido(&(a::txt("audio")), &(a::ler(c, "features"))) && a::cmp(Op::Maior, &(a::chama(c, "len", &[a::ler(c, "faixas.audio")], &[])), &(V::Num(1.0f64)))) }
fn t116(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("fullscreen")), &(a::ler(c, "features"))))).texto()); }
fn v116(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("fullscreen")), &(a::ler(c, "features"))))) }
fn b116(c: &C<'_>) -> bool { a::contido(&(a::txt("fullscreen")), &(a::ler(c, "features"))) }
fn t117(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("play")), &(a::ler(c, "features"))))).texto()); }
fn v117(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("play")), &(a::ler(c, "features"))))) }
fn b117(c: &C<'_>) -> bool { a::contido(&(a::txt("play")), &(a::ler(c, "features"))) }
fn t118(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("speed")), &(a::ler(c, "features"))))).texto()); }
fn v118(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("speed")), &(a::ler(c, "features"))))) }
fn b118(c: &C<'_>) -> bool { a::contido(&(a::txt("speed")), &(a::ler(c, "features"))) }
fn t119(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::contido(&(a::txt("subtitles")), &(a::ler(c, "features"))) && !(a::ler(c, "faixas.subtitles")).vazio()))).texto()); }
fn v119(c: &C<'_>) -> Option<V> { Some(V::Bool((a::contido(&(a::txt("subtitles")), &(a::ler(c, "features"))) && !(a::ler(c, "faixas.subtitles")).vazio()))) }
fn b119(c: &C<'_>) -> bool { (a::contido(&(a::txt("subtitles")), &(a::ler(c, "features"))) && !(a::ler(c, "faixas.subtitles")).vazio()) }
fn t120(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("time")), &(a::ler(c, "features"))))).texto()); }
fn v120(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("time")), &(a::ler(c, "features"))))) }
fn b120(c: &C<'_>) -> bool { a::contido(&(a::txt("time")), &(a::ler(c, "features"))) }
fn t121(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("volume")), &(a::ler(c, "features"))))).texto()); }
fn v121(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("volume")), &(a::ler(c, "features"))))) }
fn b121(c: &C<'_>) -> bool { a::contido(&(a::txt("volume")), &(a::ler(c, "features"))) }
fn t122(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::txt("glacier:exit-fullscreen") } else { a::txt("glacier:fullscreen") }).texto()); }
fn v122(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::txt("glacier:exit-fullscreen") } else { a::txt("glacier:fullscreen") }) }
fn b122(c: &C<'_>) -> bool { (if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::txt("glacier:exit-fullscreen") } else { a::txt("glacier:fullscreen") }).verdadeiro() }
fn t123(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.exit_fullscreen")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.fullscreen")], &[]) }).texto()); }
fn v123(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.exit_fullscreen")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.fullscreen")], &[]) }) }
fn b123(c: &C<'_>) -> bool { (if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.exit_fullscreen")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.fullscreen")], &[]) }).verdadeiro() }
fn t124(c: &C<'_>, o: &mut String) { a::poe(c, "app.glacier_window_fullscreen", o); }
fn v124(c: &C<'_>) -> Option<V> { a::lida(c, "app.glacier_window_fullscreen") }
fn b124(c: &C<'_>) -> bool { a::lida(c, "app.glacier_window_fullscreen").is_some_and(|v| v.verdadeiro()) }
fn t125(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "f.title")).verdadeiro() { { let mut s = String::new(); a::junta(c, "f.title", &mut s); s.push_str(" "); a::junta(c, "f.lang", &mut s); V::Texto(s) } } else { if (a::ler(c, "f.lang")).verdadeiro() { a::ler(c, "f.lang") } else { a::chama(c, "t", &[a::txt("glacier.player.track")], &[("n", a::ler(c, "f.id"))]) } }).texto()); }
fn v125(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "f.title")).verdadeiro() { { let mut s = String::new(); a::junta(c, "f.title", &mut s); s.push_str(" "); a::junta(c, "f.lang", &mut s); V::Texto(s) } } else { if (a::ler(c, "f.lang")).verdadeiro() { a::ler(c, "f.lang") } else { a::chama(c, "t", &[a::txt("glacier.player.track")], &[("n", a::ler(c, "f.id"))]) } }) }
fn b125(c: &C<'_>) -> bool { (if (a::ler(c, "f.title")).verdadeiro() { { let mut s = String::new(); a::junta(c, "f.title", &mut s); s.push_str(" "); a::junta(c, "f.lang", &mut s); V::Texto(s) } } else { if (a::ler(c, "f.lang")).verdadeiro() { a::ler(c, "f.lang") } else { a::chama(c, "t", &[a::txt("glacier.player.track")], &[("n", a::ler(c, "f.id"))]) } }).verdadeiro() }
fn t126(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Maior, &(a::ler(c, "filme.duration")), &(V::Num(0.0f64))))).texto()); }
fn v126(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Maior, &(a::ler(c, "filme.duration")), &(V::Num(0.0f64))))) }
fn b126(c: &C<'_>) -> bool { a::cmp(Op::Maior, &(a::ler(c, "filme.duration")), &(V::Num(0.0f64))) }
fn t127(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "filme.muted")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "filme.volume") }).texto()); }
fn v127(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "filme.muted")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "filme.volume") }) }
fn b127(c: &C<'_>) -> bool { (if (a::ler(c, "filme.muted")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "filme.volume") }).verdadeiro() }
fn t128(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.muted")], &[]) } else { a::chama(c, "percent", &[a::ler(c, "filme.volume")], &[]) }).texto()); }
fn v128(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.muted")], &[]) } else { a::chama(c, "percent", &[a::ler(c, "filme.volume")], &[]) }) }
fn b128(c: &C<'_>) -> bool { (if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.muted")], &[]) } else { a::chama(c, "percent", &[a::ler(c, "filme.volume")], &[]) }).verdadeiro() }
fn t129(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.unmute")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.mute")], &[]) }).texto()); }
fn v129(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.unmute")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.mute")], &[]) }) }
fn b129(c: &C<'_>) -> bool { (if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.unmute")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.mute")], &[]) }).verdadeiro() }
fn t130(c: &C<'_>, o: &mut String) { o.push_str(&(if ((a::ler(c, "filme.muted")).verdadeiro() || a::cmp(Op::Igual, &(a::ler(c, "filme.volume")), &(V::Num(0.0f64)))) { a::txt("glacier:muted") } else { a::txt("glacier:volume") }).texto()); }
fn v130(c: &C<'_>) -> Option<V> { Some(if ((a::ler(c, "filme.muted")).verdadeiro() || a::cmp(Op::Igual, &(a::ler(c, "filme.volume")), &(V::Num(0.0f64)))) { a::txt("glacier:muted") } else { a::txt("glacier:volume") }) }
fn b130(c: &C<'_>) -> bool { (if ((a::ler(c, "filme.muted")).verdadeiro() || a::cmp(Op::Igual, &(a::ler(c, "filme.volume")), &(V::Num(0.0f64)))) { a::txt("glacier:muted") } else { a::txt("glacier:volume") }).verdadeiro() }
fn t131(c: &C<'_>, o: &mut String) { a::poe(c, "filme.speed", o); o.push_str("×");  }
fn t132(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((((a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("playing"))) || (a::ler(c, "menu_velocidade")).verdadeiro()) || (a::ler(c, "menu_audio")).verdadeiro()) || (a::ler(c, "menu_legenda")).verdadeiro()))).texto()); }
fn v132(c: &C<'_>) -> Option<V> { Some(V::Bool((((a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("playing"))) || (a::ler(c, "menu_velocidade")).verdadeiro()) || (a::ler(c, "menu_audio")).verdadeiro()) || (a::ler(c, "menu_legenda")).verdadeiro()))) }
fn b132(c: &C<'_>) -> bool { (((a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("playing"))) || (a::ler(c, "menu_velocidade")).verdadeiro()) || (a::ler(c, "menu_audio")).verdadeiro()) || (a::ler(c, "menu_legenda")).verdadeiro()) }
fn t133(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("ended"))))).texto()); }
fn v133(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("ended"))))) }
fn b133(c: &C<'_>) -> bool { a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("ended"))) }
fn t134(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("error"))))).texto()); }
fn v134(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("error"))))) }
fn b134(c: &C<'_>) -> bool { a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("error"))) }
fn t135(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("loading"))) || a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("buffering")))))).texto()); }
fn v135(c: &C<'_>) -> Option<V> { Some(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("loading"))) || a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("buffering")))))) }
fn b135(c: &C<'_>) -> bool { (a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("loading"))) || a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("buffering")))) }
fn t136(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("paused"))))).texto()); }
fn v136(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("paused"))))) }
fn b136(c: &C<'_>) -> bool { a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("paused"))) }
fn t137(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("playing"))) && !((a::ler(c, "parado")).verdadeiro())))).texto()); }
fn v137(c: &C<'_>) -> Option<V> { Some(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("playing"))) && !((a::ler(c, "parado")).verdadeiro())))) }
fn b137(c: &C<'_>) -> bool { (a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("playing"))) && !((a::ler(c, "parado")).verdadeiro())) }
fn t138(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("buffering")]))))).texto()); }
fn v138(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("buffering")]))))) }
fn b138(c: &C<'_>) -> bool { a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("buffering")]))) }
fn t139(c: &C<'_>, o: &mut String) { o.push_str(&(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { { let mut s = String::new(); a::junta(c, "filme.muted", &mut s); s.push_str(" "); a::junta(c, "filme.volume", &mut s); V::Texto(s) } } else { a::txt("") }).texto()); }
fn v139(c: &C<'_>) -> Option<V> { Some(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { { let mut s = String::new(); a::junta(c, "filme.muted", &mut s); s.push_str(" "); a::junta(c, "filme.volume", &mut s); V::Texto(s) } } else { a::txt("") }) }
fn b139(c: &C<'_>) -> bool { (if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { { let mut s = String::new(); a::junta(c, "filme.muted", &mut s); s.push_str(" "); a::junta(c, "filme.volume", &mut s); V::Texto(s) } } else { a::txt("") }).verdadeiro() }
fn t140(c: &C<'_>, o: &mut String) { o.push_str(&(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.speed") } else { a::txt("") }).texto()); }
fn v140(c: &C<'_>) -> Option<V> { Some(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.speed") } else { a::txt("") }) }
fn b140(c: &C<'_>) -> bool { (if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.speed") } else { a::txt("") }).verdadeiro() }
fn t141(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "menu_audio")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.audio")], &[]) }).texto()); }
fn v141(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "menu_audio")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.audio")], &[]) }) }
fn b141(c: &C<'_>) -> bool { (if (a::ler(c, "menu_audio")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.audio")], &[]) }).verdadeiro() }
fn t142(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "menu_legenda")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[]) }).texto()); }
fn v142(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "menu_legenda")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[]) }) }
fn b142(c: &C<'_>) -> bool { (if (a::ler(c, "menu_legenda")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[]) }).verdadeiro() }
fn t143(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "menu_velocidade")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.speed")], &[]) }).texto()); }
fn v143(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "menu_velocidade")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.speed")], &[]) }) }
fn b143(c: &C<'_>) -> bool { (if (a::ler(c, "menu_velocidade")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.speed")], &[]) }).verdadeiro() }
fn t144(c: &C<'_>, o: &mut String) { a::poe(c, "shortcuts", o); }
fn v144(c: &C<'_>) -> Option<V> { a::lida(c, "shortcuts") }
fn b144(c: &C<'_>) -> bool { a::lida(c, "shortcuts").is_some_and(|v| v.verdadeiro()) }
fn t145(c: &C<'_>, o: &mut String) { a::poe(c, "slot_controls", o); }
fn v145(c: &C<'_>) -> Option<V> { a::lida(c, "slot_controls") }
fn b145(c: &C<'_>) -> bool { a::lida(c, "slot_controls").is_some_and(|v| v.verdadeiro()) }
fn t146(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.decimals", "0", o); }
fn v146(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.decimals", "0") }
fn b146(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.decimals", "0").is_some_and(|v| v.verdadeiro()) }
fn t147(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.indeterminado", "Trabalhando…", o); }
fn v147(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.indeterminado", "Trabalhando…") }
fn b147(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.indeterminado", "Trabalhando…").is_some_and(|v| v.verdadeiro()) }
fn t148(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.kind", o); }
fn v148(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.kind") }
fn b148(c: &C<'_>) -> bool { a::lida(c, "__dialog.kind").is_some_and(|v| v.verdadeiro()) }
fn t149(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.label", o); }
fn v149(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.label") }
fn b149(c: &C<'_>) -> bool { a::lida(c, "__dialog.label").is_some_and(|v| v.verdadeiro()) }
fn t150(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.max", "100", o); }
fn v150(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.max", "100") }
fn b150(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.max", "100").is_some_and(|v| v.verdadeiro()) }
fn t151(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.min", "0", o); }
fn v151(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.min", "0") }
fn b151(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.min", "0").is_some_and(|v| v.verdadeiro()) }
fn t152(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.pct", o); }
fn v152(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.pct") }
fn b152(c: &C<'_>) -> bool { a::lida(c, "__dialog.pct").is_some_and(|v| v.verdadeiro()) }
fn t153(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.placeholder", o); }
fn v153(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.placeholder") }
fn b153(c: &C<'_>) -> bool { a::lida(c, "__dialog.placeholder").is_some_and(|v| v.verdadeiro()) }
fn t154(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.size", "16", o); }
fn v154(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.size", "16") }
fn b154(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.size", "16").is_some_and(|v| v.verdadeiro()) }
fn t155(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.size", "220", o); }
fn v155(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.size", "220") }
fn b155(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.size", "220").is_some_and(|v| v.verdadeiro()) }
fn t156(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.step", "1", o); }
fn v156(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.step", "1") }
fn b156(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.step", "1").is_some_and(|v| v.verdadeiro()) }
fn t157(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.value", o); }
fn v157(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.value") }
fn b157(c: &C<'_>) -> bool { a::lida(c, "__dialog.value").is_some_and(|v| v.verdadeiro()) }
fn t158(c: &C<'_>, o: &mut String) { a::poe(c, "accept", o); }
fn v158(c: &C<'_>) -> Option<V> { a::lida(c, "accept") }
fn b158(c: &C<'_>) -> bool { a::lida(c, "accept").is_some_and(|v| v.verdadeiro()) }
fn t159(c: &C<'_>, o: &mut String) { a::poe(c, "action_class", o); }
fn v159(c: &C<'_>) -> Option<V> { a::lida(c, "action_class") }
fn b159(c: &C<'_>) -> bool { a::lida(c, "action_class").is_some_and(|v| v.verdadeiro()) }
fn t160(c: &C<'_>, o: &mut String) { a::poe(c, "actions_class", o); }
fn v160(c: &C<'_>) -> Option<V> { a::lida(c, "actions_class") }
fn b160(c: &C<'_>) -> bool { a::lida(c, "actions_class").is_some_and(|v| v.verdadeiro()) }
fn t161(c: &C<'_>, o: &mut String) { a::poe_ou(c, "action", "", o); }
fn v161(c: &C<'_>) -> Option<V> { a::lida_ou(c, "action", "") }
fn b161(c: &C<'_>) -> bool { a::lida_ou(c, "action", "").is_some_and(|v| v.verdadeiro()) }
fn t162(c: &C<'_>, o: &mut String) { a::poe(c, "action", o); }
fn v162(c: &C<'_>) -> Option<V> { a::lida(c, "action") }
fn b162(c: &C<'_>) -> bool { a::lida(c, "action").is_some_and(|v| v.verdadeiro()) }
fn t163(c: &C<'_>, o: &mut String) { a::poe_ou(c, "active_bold", "true", o); }
fn v163(c: &C<'_>) -> Option<V> { a::lida_ou(c, "active_bold", "true") }
fn b163(c: &C<'_>) -> bool { a::lida_ou(c, "active_bold", "true").is_some_and(|v| v.verdadeiro()) }
fn t164(c: &C<'_>, o: &mut String) { a::poe(c, "active", o); }
fn v164(c: &C<'_>) -> Option<V> { a::lida(c, "active") }
fn b164(c: &C<'_>) -> bool { a::lida(c, "active").is_some_and(|v| v.verdadeiro()) }
fn t165(c: &C<'_>, o: &mut String) { a::poe_ou(c, "align_y", "center", o); }
fn v165(c: &C<'_>) -> Option<V> { a::lida_ou(c, "align_y", "center") }
fn b165(c: &C<'_>) -> bool { a::lida_ou(c, "align_y", "center").is_some_and(|v| v.verdadeiro()) }
fn t166(c: &C<'_>, o: &mut String) { a::poe_ou(c, "anchor", "top-right", o); }
fn v166(c: &C<'_>) -> Option<V> { a::lida_ou(c, "anchor", "top-right") }
fn b166(c: &C<'_>) -> bool { a::lida_ou(c, "anchor", "top-right").is_some_and(|v| v.verdadeiro()) }
fn t167(c: &C<'_>, o: &mut String) { a::poe(c, "audio_lang", o); }
fn v167(c: &C<'_>) -> Option<V> { a::lida(c, "audio_lang") }
fn b167(c: &C<'_>) -> bool { a::lida(c, "audio_lang").is_some_and(|v| v.verdadeiro()) }
fn t168(c: &C<'_>, o: &mut String) { a::poe(c, "autoplay", o); }
fn v168(c: &C<'_>) -> Option<V> { a::lida(c, "autoplay") }
fn b168(c: &C<'_>) -> bool { a::lida(c, "autoplay").is_some_and(|v| v.verdadeiro()) }
fn t169(c: &C<'_>, o: &mut String) { a::poe(c, "back_label", o); }
fn v169(c: &C<'_>) -> Option<V> { a::lida(c, "back_label") }
fn b169(c: &C<'_>) -> bool { a::lida(c, "back_label").is_some_and(|v| v.verdadeiro()) }
fn t170(c: &C<'_>, o: &mut String) { a::poe(c, "background", o); }
fn v170(c: &C<'_>) -> Option<V> { a::lida(c, "background") }
fn b170(c: &C<'_>) -> bool { a::lida(c, "background").is_some_and(|v| v.verdadeiro()) }
fn t171(c: &C<'_>, o: &mut String) { a::poe(c, "badge_bg", o); }
fn v171(c: &C<'_>) -> Option<V> { a::lida(c, "badge_bg") }
fn b171(c: &C<'_>) -> bool { a::lida(c, "badge_bg").is_some_and(|v| v.verdadeiro()) }
fn t172(c: &C<'_>, o: &mut String) { a::poe(c, "badge_fg", o); }
fn v172(c: &C<'_>) -> Option<V> { a::lida(c, "badge_fg") }
fn b172(c: &C<'_>) -> bool { a::lida(c, "badge_fg").is_some_and(|v| v.verdadeiro()) }
fn t173(c: &C<'_>, o: &mut String) { a::poe_ou(c, "badge_size", "13", o); }
fn v173(c: &C<'_>) -> Option<V> { a::lida_ou(c, "badge_size", "13") }
fn b173(c: &C<'_>) -> bool { a::lida_ou(c, "badge_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t174(c: &C<'_>, o: &mut String) { a::poe_ou(c, "badge_text", "Badge", o); }
fn v174(c: &C<'_>) -> Option<V> { a::lida_ou(c, "badge_text", "Badge") }
fn b174(c: &C<'_>) -> bool { a::lida_ou(c, "badge_text", "Badge").is_some_and(|v| v.verdadeiro()) }
fn t175(c: &C<'_>, o: &mut String) { a::poe(c, "bg", o); }
fn v175(c: &C<'_>) -> Option<V> { a::lida(c, "bg") }
fn b175(c: &C<'_>) -> bool { a::lida(c, "bg").is_some_and(|v| v.verdadeiro()) }
fn t176(c: &C<'_>, o: &mut String) { a::poe(c, "body_class", o); }
fn v176(c: &C<'_>) -> Option<V> { a::lida(c, "body_class") }
fn b176(c: &C<'_>) -> bool { a::lida(c, "body_class").is_some_and(|v| v.verdadeiro()) }
fn t177(c: &C<'_>, o: &mut String) { a::poe(c, "button_class", o); }
fn v177(c: &C<'_>) -> Option<V> { a::lida(c, "button_class") }
fn b177(c: &C<'_>) -> bool { a::lida(c, "button_class").is_some_and(|v| v.verdadeiro()) }
fn t178(c: &C<'_>, o: &mut String) { a::poe(c, "cancel_label", o); }
fn v178(c: &C<'_>) -> Option<V> { a::lida(c, "cancel_label") }
fn b178(c: &C<'_>) -> bool { a::lida(c, "cancel_label").is_some_and(|v| v.verdadeiro()) }
fn t179(c: &C<'_>, o: &mut String) { a::poe(c, "class", o); }
fn v179(c: &C<'_>) -> Option<V> { a::lida(c, "class") }
fn b179(c: &C<'_>) -> bool { a::lida(c, "class").is_some_and(|v| v.verdadeiro()) }
fn t180(c: &C<'_>, o: &mut String) { a::poe_ou(c, "cmd.hint", "", o); }
fn v180(c: &C<'_>) -> Option<V> { a::lida_ou(c, "cmd.hint", "") }
fn b180(c: &C<'_>) -> bool { a::lida_ou(c, "cmd.hint", "").is_some_and(|v| v.verdadeiro()) }
fn t181(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.hint", o); }
fn v181(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.hint") }
fn b181(c: &C<'_>) -> bool { a::lida(c, "cmd.hint").is_some_and(|v| v.verdadeiro()) }
fn t182(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.label", o); }
fn v182(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.label") }
fn b182(c: &C<'_>) -> bool { a::lida(c, "cmd.label").is_some_and(|v| v.verdadeiro()) }
fn t183(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.label", o); o.push_str(" "); a::poe_ou(c, "cmd.hint", "", o); o.push_str(" "); a::poe_ou(c, "cmd.keywords", "", o);  }
fn t184(c: &C<'_>, o: &mut String) { a::poe_ou(c, "cmd.shortcut", "", o); }
fn v184(c: &C<'_>) -> Option<V> { a::lida_ou(c, "cmd.shortcut", "") }
fn b184(c: &C<'_>) -> bool { a::lida_ou(c, "cmd.shortcut", "").is_some_and(|v| v.verdadeiro()) }
fn t185(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.shortcut", o); }
fn v185(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.shortcut") }
fn b185(c: &C<'_>) -> bool { a::lida(c, "cmd.shortcut").is_some_and(|v| v.verdadeiro()) }
fn t186(c: &C<'_>, o: &mut String) { a::poe_ou(c, "color", "#45475A", o); }
fn v186(c: &C<'_>) -> Option<V> { a::lida_ou(c, "color", "#45475A") }
fn b186(c: &C<'_>) -> bool { a::lida_ou(c, "color", "#45475A").is_some_and(|v| v.verdadeiro()) }
fn t187(c: &C<'_>, o: &mut String) { a::poe(c, "content_class", o); }
fn v187(c: &C<'_>) -> Option<V> { a::lida(c, "content_class") }
fn b187(c: &C<'_>) -> bool { a::lida(c, "content_class").is_some_and(|v| v.verdadeiro()) }
fn t188(c: &C<'_>, o: &mut String) { a::poe_ou(c, "corner", "se", o); }
fn v188(c: &C<'_>) -> Option<V> { a::lida_ou(c, "corner", "se") }
fn b188(c: &C<'_>) -> bool { a::lida_ou(c, "corner", "se").is_some_and(|v| v.verdadeiro()) }
fn t189(c: &C<'_>, o: &mut String) { a::poe_ou(c, "dec_text", "−", o); }
fn v189(c: &C<'_>) -> Option<V> { a::lida_ou(c, "dec_text", "−") }
fn b189(c: &C<'_>) -> bool { a::lida_ou(c, "dec_text", "−").is_some_and(|v| v.verdadeiro()) }
fn t190(c: &C<'_>, o: &mut String) { a::poe_ou(c, "dec_text", "▾", o); }
fn v190(c: &C<'_>) -> Option<V> { a::lida_ou(c, "dec_text", "▾") }
fn b190(c: &C<'_>) -> bool { a::lida_ou(c, "dec_text", "▾").is_some_and(|v| v.verdadeiro()) }
fn t191(c: &C<'_>, o: &mut String) { a::poe_ou(c, "description", "", o); }
fn v191(c: &C<'_>) -> Option<V> { a::lida_ou(c, "description", "") }
fn b191(c: &C<'_>) -> bool { a::lida_ou(c, "description", "").is_some_and(|v| v.verdadeiro()) }
fn t192(c: &C<'_>, o: &mut String) { a::poe(c, "description", o); }
fn v192(c: &C<'_>) -> Option<V> { a::lida(c, "description") }
fn b192(c: &C<'_>) -> bool { a::lida(c, "description").is_some_and(|v| v.verdadeiro()) }
fn t193(c: &C<'_>, o: &mut String) { a::poe(c, "destructive", o); }
fn v193(c: &C<'_>) -> Option<V> { a::lida(c, "destructive") }
fn b193(c: &C<'_>) -> bool { a::lida(c, "destructive").is_some_and(|v| v.verdadeiro()) }
fn t194(c: &C<'_>, o: &mut String) { a::poe_ou(c, "disabled", "false", o); }
fn v194(c: &C<'_>) -> Option<V> { a::lida_ou(c, "disabled", "false") }
fn b194(c: &C<'_>) -> bool { a::lida_ou(c, "disabled", "false").is_some_and(|v| v.verdadeiro()) }
fn t195(c: &C<'_>, o: &mut String) { a::poe_ou(c, "divider", "true", o); }
fn v195(c: &C<'_>) -> Option<V> { a::lida_ou(c, "divider", "true") }
fn b195(c: &C<'_>) -> bool { a::lida_ou(c, "divider", "true").is_some_and(|v| v.verdadeiro()) }
fn t196(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])).texto()); }
fn v196(c: &C<'_>) -> Option<V> { Some(a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])) }
fn b196(c: &C<'_>) -> bool { (a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])).verdadeiro() }
fn t197(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])).texto()); o.push_str(" / "); o.push_str(&(a::chama(c, "duration", &[a::ler(c, "filme.duration")], &[])).texto());  }
fn t198(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "duration", &[a::ler(c, "sob")], &[])).texto()); }
fn v198(c: &C<'_>) -> Option<V> { Some(a::chama(c, "duration", &[a::ler(c, "sob")], &[])) }
fn b198(c: &C<'_>) -> bool { (a::chama(c, "duration", &[a::ler(c, "sob")], &[])).verdadeiro() }
fn t199(c: &C<'_>, o: &mut String) { a::poe_ou(c, "duration", "180", o); }
fn v199(c: &C<'_>) -> Option<V> { a::lida_ou(c, "duration", "180") }
fn b199(c: &C<'_>) -> bool { a::lida_ou(c, "duration", "180").is_some_and(|v| v.verdadeiro()) }
fn t200(c: &C<'_>, o: &mut String) { a::poe_ou(c, "error", "", o); }
fn v200(c: &C<'_>) -> Option<V> { a::lida_ou(c, "error", "") }
fn b200(c: &C<'_>) -> bool { a::lida_ou(c, "error", "").is_some_and(|v| v.verdadeiro()) }
fn t201(c: &C<'_>, o: &mut String) { a::poe(c, "error", o); }
fn v201(c: &C<'_>) -> Option<V> { a::lida(c, "error") }
fn b201(c: &C<'_>) -> bool { a::lida(c, "error").is_some_and(|v| v.verdadeiro()) }
fn t202(c: &C<'_>, o: &mut String) { a::poe(c, "fam", o); }
fn v202(c: &C<'_>) -> Option<V> { a::lida(c, "fam") }
fn b202(c: &C<'_>) -> bool { a::lida(c, "fam").is_some_and(|v| v.verdadeiro()) }
fn t203(c: &C<'_>, o: &mut String) { a::poe(c, "fg", o); }
fn v203(c: &C<'_>) -> Option<V> { a::lida(c, "fg") }
fn b203(c: &C<'_>) -> bool { a::lida(c, "fg").is_some_and(|v| v.verdadeiro()) }
fn t204(c: &C<'_>, o: &mut String) { a::poe(c, "field_class", o); }
fn v204(c: &C<'_>) -> Option<V> { a::lida(c, "field_class") }
fn b204(c: &C<'_>) -> bool { a::lida(c, "field_class").is_some_and(|v| v.verdadeiro()) }
fn t205(c: &C<'_>, o: &mut String) { a::poe(c, "filme.buffered", o); }
fn v205(c: &C<'_>) -> Option<V> { a::lida(c, "filme.buffered") }
fn b205(c: &C<'_>) -> bool { a::lida(c, "filme.buffered").is_some_and(|v| v.verdadeiro()) }
fn t206(c: &C<'_>, o: &mut String) { a::poe(c, "filme.duration", o); }
fn v206(c: &C<'_>) -> Option<V> { a::lida(c, "filme.duration") }
fn b206(c: &C<'_>) -> bool { a::lida(c, "filme.duration").is_some_and(|v| v.verdadeiro()) }
fn t207(c: &C<'_>, o: &mut String) { a::poe(c, "filme.position", o); }
fn v207(c: &C<'_>) -> Option<V> { a::lida(c, "filme.position") }
fn b207(c: &C<'_>) -> bool { a::lida(c, "filme.position").is_some_and(|v| v.verdadeiro()) }
fn t208(c: &C<'_>, o: &mut String) { a::poe(c, "filter", o); }
fn v208(c: &C<'_>) -> Option<V> { a::lida(c, "filter") }
fn b208(c: &C<'_>) -> bool { a::lida(c, "filter").is_some_and(|v| v.verdadeiro()) }
fn t209(c: &C<'_>, o: &mut String) { a::poe(c, "finish_label", o); }
fn v209(c: &C<'_>) -> Option<V> { a::lida(c, "finish_label") }
fn b209(c: &C<'_>) -> bool { a::lida(c, "finish_label").is_some_and(|v| v.verdadeiro()) }
fn t210(c: &C<'_>, o: &mut String) { a::poe(c, "fit", o); }
fn v210(c: &C<'_>) -> Option<V> { a::lida(c, "fit") }
fn b210(c: &C<'_>) -> bool { a::lida(c, "fit").is_some_and(|v| v.verdadeiro()) }
fn t211(c: &C<'_>, o: &mut String) { a::poe_ou(c, "flat", "false", o); }
fn v211(c: &C<'_>) -> Option<V> { a::lida_ou(c, "flat", "false") }
fn b211(c: &C<'_>) -> bool { a::lida_ou(c, "flat", "false").is_some_and(|v| v.verdadeiro()) }
fn t212(c: &C<'_>, o: &mut String) { a::poe(c, "footer_class", o); }
fn v212(c: &C<'_>) -> Option<V> { a::lida(c, "footer_class") }
fn b212(c: &C<'_>) -> bool { a::lida(c, "footer_class").is_some_and(|v| v.verdadeiro()) }
fn t213(c: &C<'_>, o: &mut String) { a::poe(c, "form_control", o); }
fn v213(c: &C<'_>) -> Option<V> { a::lida(c, "form_control") }
fn b213(c: &C<'_>) -> bool { a::lida(c, "form_control").is_some_and(|v| v.verdadeiro()) }
fn t214(c: &C<'_>, o: &mut String) { a::poe(c, "gestures", o); }
fn v214(c: &C<'_>) -> Option<V> { a::lida(c, "gestures") }
fn b214(c: &C<'_>) -> bool { a::lida(c, "gestures").is_some_and(|v| v.verdadeiro()) }
fn t215(c: &C<'_>, o: &mut String) { a::poe(c, "glyph_class", o); }
fn v215(c: &C<'_>) -> Option<V> { a::lida(c, "glyph_class") }
fn b215(c: &C<'_>) -> bool { a::lida(c, "glyph_class").is_some_and(|v| v.verdadeiro()) }
fn t216(c: &C<'_>, o: &mut String) { a::poe_ou(c, "glyph_size", "11", o); }
fn v216(c: &C<'_>) -> Option<V> { a::lida_ou(c, "glyph_size", "11") }
fn b216(c: &C<'_>) -> bool { a::lida_ou(c, "glyph_size", "11").is_some_and(|v| v.verdadeiro()) }
fn t217(c: &C<'_>, o: &mut String) { a::poe_ou(c, "glyph_size", "15", o); }
fn v217(c: &C<'_>) -> Option<V> { a::lida_ou(c, "glyph_size", "15") }
fn b217(c: &C<'_>) -> bool { a::lida_ou(c, "glyph_size", "15").is_some_and(|v| v.verdadeiro()) }
fn t218(c: &C<'_>, o: &mut String) { a::poe_ou(c, "head_padding", "9 12", o); }
fn v218(c: &C<'_>) -> Option<V> { a::lida_ou(c, "head_padding", "9 12") }
fn b218(c: &C<'_>) -> bool { a::lida_ou(c, "head_padding", "9 12").is_some_and(|v| v.verdadeiro()) }
fn t219(c: &C<'_>, o: &mut String) { a::poe(c, "header_class", o); }
fn v219(c: &C<'_>) -> Option<V> { a::lida(c, "header_class") }
fn b219(c: &C<'_>) -> bool { a::lida(c, "header_class").is_some_and(|v| v.verdadeiro()) }
fn t220(c: &C<'_>, o: &mut String) { a::poe_ou(c, "header", "true", o); }
fn v220(c: &C<'_>) -> Option<V> { a::lida_ou(c, "header", "true") }
fn b220(c: &C<'_>) -> bool { a::lida_ou(c, "header", "true").is_some_and(|v| v.verdadeiro()) }
fn t221(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "16", o); }
fn v221(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "16") }
fn b221(c: &C<'_>) -> bool { a::lida_ou(c, "height", "16").is_some_and(|v| v.verdadeiro()) }
fn t222(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "220", o); }
fn v222(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "220") }
fn b222(c: &C<'_>) -> bool { a::lida_ou(c, "height", "220").is_some_and(|v| v.verdadeiro()) }
fn t223(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "240", o); }
fn v223(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "240") }
fn b223(c: &C<'_>) -> bool { a::lida_ou(c, "height", "240").is_some_and(|v| v.verdadeiro()) }
fn t224(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "fill", o); }
fn v224(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "fill") }
fn b224(c: &C<'_>) -> bool { a::lida_ou(c, "height", "fill").is_some_and(|v| v.verdadeiro()) }
fn t225(c: &C<'_>, o: &mut String) { a::poe(c, "height", o); }
fn v225(c: &C<'_>) -> Option<V> { a::lida(c, "height") }
fn b225(c: &C<'_>) -> bool { a::lida(c, "height").is_some_and(|v| v.verdadeiro()) }
fn t226(c: &C<'_>, o: &mut String) { a::poe(c, "hide_after", o); }
fn v226(c: &C<'_>) -> Option<V> { a::lida(c, "hide_after") }
fn b226(c: &C<'_>) -> bool { a::lida(c, "hide_after").is_some_and(|v| v.verdadeiro()) }
fn t227(c: &C<'_>, o: &mut String) { a::poe(c, "icon_color", o); }
fn v227(c: &C<'_>) -> Option<V> { a::lida(c, "icon_color") }
fn b227(c: &C<'_>) -> bool { a::lida(c, "icon_color").is_some_and(|v| v.verdadeiro()) }
fn t228(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon_size", "16", o); }
fn v228(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon_size", "16") }
fn b228(c: &C<'_>) -> bool { a::lida_ou(c, "icon_size", "16").is_some_and(|v| v.verdadeiro()) }
fn t229(c: &C<'_>, o: &mut String) { a::poe(c, "icon_src", o); }
fn v229(c: &C<'_>) -> Option<V> { a::lida(c, "icon_src") }
fn b229(c: &C<'_>) -> bool { a::lida(c, "icon_src").is_some_and(|v| v.verdadeiro()) }
fn t230(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon", "", o); }
fn v230(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon", "") }
fn b230(c: &C<'_>) -> bool { a::lida_ou(c, "icon", "").is_some_and(|v| v.verdadeiro()) }
fn t231(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon", "●", o); }
fn v231(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon", "●") }
fn b231(c: &C<'_>) -> bool { a::lida_ou(c, "icon", "●").is_some_and(|v| v.verdadeiro()) }
fn t232(c: &C<'_>, o: &mut String) { a::poe(c, "icon", o); }
fn v232(c: &C<'_>) -> Option<V> { a::lida(c, "icon") }
fn b232(c: &C<'_>) -> bool { a::lida(c, "icon").is_some_and(|v| v.verdadeiro()) }
fn t233(c: &C<'_>, o: &mut String) { a::poe(c, "id", o); }
fn v233(c: &C<'_>) -> Option<V> { a::lida(c, "id") }
fn b233(c: &C<'_>) -> bool { a::lida(c, "id").is_some_and(|v| v.verdadeiro()) }
fn t234(c: &C<'_>, o: &mut String) { a::poe(c, "image_class", o); }
fn v234(c: &C<'_>) -> Option<V> { a::lida(c, "image_class") }
fn b234(c: &C<'_>) -> bool { a::lida(c, "image_class").is_some_and(|v| v.verdadeiro()) }
fn t235(c: &C<'_>, o: &mut String) { a::poe_ou(c, "inc_text", "+", o); }
fn v235(c: &C<'_>) -> Option<V> { a::lida_ou(c, "inc_text", "+") }
fn b235(c: &C<'_>) -> bool { a::lida_ou(c, "inc_text", "+").is_some_and(|v| v.verdadeiro()) }
fn t236(c: &C<'_>, o: &mut String) { a::poe_ou(c, "inc_text", "▴", o); }
fn v236(c: &C<'_>) -> Option<V> { a::lida_ou(c, "inc_text", "▴") }
fn b236(c: &C<'_>) -> bool { a::lida_ou(c, "inc_text", "▴").is_some_and(|v| v.verdadeiro()) }
fn t237(c: &C<'_>, o: &mut String) { a::poe_ou(c, "initials", "?", o); }
fn v237(c: &C<'_>) -> Option<V> { a::lida_ou(c, "initials", "?") }
fn b237(c: &C<'_>) -> bool { a::lida_ou(c, "initials", "?").is_some_and(|v| v.verdadeiro()) }
fn t238(c: &C<'_>, o: &mut String) { a::poe(c, "input_class", o); }
fn v238(c: &C<'_>) -> Option<V> { a::lida(c, "input_class") }
fn b238(c: &C<'_>) -> bool { a::lida(c, "input_class").is_some_and(|v| v.verdadeiro()) }
fn t239(c: &C<'_>, o: &mut String) { a::poe(c, "it.id", o); }
fn v239(c: &C<'_>) -> Option<V> { a::lida(c, "it.id") }
fn b239(c: &C<'_>) -> bool { a::lida(c, "it.id").is_some_and(|v| v.verdadeiro()) }
fn t240(c: &C<'_>, o: &mut String) { a::poe(c, "it.label", o); }
fn v240(c: &C<'_>) -> Option<V> { a::lida(c, "it.label") }
fn b240(c: &C<'_>) -> bool { a::lida(c, "it.label").is_some_and(|v| v.verdadeiro()) }
fn t241(c: &C<'_>, o: &mut String) { a::poe(c, "it.sub", o); }
fn v241(c: &C<'_>) -> Option<V> { a::lida(c, "it.sub") }
fn b241(c: &C<'_>) -> bool { a::lida(c, "it.sub").is_some_and(|v| v.verdadeiro()) }
fn t242(c: &C<'_>, o: &mut String) { a::poe_ou(c, "items", "__fonts", o); }
fn v242(c: &C<'_>) -> Option<V> { a::lida_ou(c, "items", "__fonts") }
fn b242(c: &C<'_>) -> bool { a::lida_ou(c, "items", "__fonts").is_some_and(|v| v.verdadeiro()) }
fn t243(c: &C<'_>, o: &mut String) { a::poe(c, "items", o); }
fn v243(c: &C<'_>) -> Option<V> { a::lida(c, "items") }
fn b243(c: &C<'_>) -> bool { a::lida(c, "items").is_some_and(|v| v.verdadeiro()) }
fn t244(c: &C<'_>, o: &mut String) { a::poe(c, "keep_awake", o); }
fn v244(c: &C<'_>) -> Option<V> { a::lida(c, "keep_awake") }
fn b244(c: &C<'_>) -> bool { a::lida(c, "keep_awake").is_some_and(|v| v.verdadeiro()) }
fn t245(c: &C<'_>, o: &mut String) { a::poe(c, "keys", o); }
fn v245(c: &C<'_>) -> Option<V> { a::lida(c, "keys") }
fn b245(c: &C<'_>) -> bool { a::lida(c, "keys").is_some_and(|v| v.verdadeiro()) }
fn t246(c: &C<'_>, o: &mut String) { a::poe(c, "label_class", o); }
fn v246(c: &C<'_>) -> Option<V> { a::lida(c, "label_class") }
fn b246(c: &C<'_>) -> bool { a::lida(c, "label_class").is_some_and(|v| v.verdadeiro()) }
fn t247(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label_position", "top", o); }
fn v247(c: &C<'_>) -> Option<V> { a::lida_ou(c, "label_position", "top") }
fn b247(c: &C<'_>) -> bool { a::lida_ou(c, "label_position", "top").is_some_and(|v| v.verdadeiro()) }
fn t248(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label_width", "140", o); }
fn v248(c: &C<'_>) -> Option<V> { a::lida_ou(c, "label_width", "140") }
fn b248(c: &C<'_>) -> bool { a::lida_ou(c, "label_width", "140").is_some_and(|v| v.verdadeiro()) }
fn t249(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label", "", o); a::poe_ou(c, "slot_aside", "", o);  }
fn t250(c: &C<'_>, o: &mut String) { a::poe(c, "label", o); }
fn v250(c: &C<'_>) -> Option<V> { a::lida(c, "label") }
fn b250(c: &C<'_>) -> bool { a::lida(c, "label").is_some_and(|v| v.verdadeiro()) }
fn t251(c: &C<'_>, o: &mut String) { a::poe(c, "label", o); o.push_str(" "); a::poe_ou(c, "caret", "▾", o);  }
fn t252(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "column", o); }
fn v252(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "column") }
fn b252(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "column").is_some_and(|v| v.verdadeiro()) }
fn t253(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "horizontal", o); }
fn v253(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "horizontal") }
fn b253(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "horizontal").is_some_and(|v| v.verdadeiro()) }
fn t254(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "icon", o); }
fn v254(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "icon") }
fn b254(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "icon").is_some_and(|v| v.verdadeiro()) }
fn t255(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "stacked", o); }
fn v255(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "stacked") }
fn b255(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "stacked").is_some_and(|v| v.verdadeiro()) }
fn t256(c: &C<'_>, o: &mut String) { a::poe(c, "list_class", o); }
fn v256(c: &C<'_>) -> Option<V> { a::lida(c, "list_class") }
fn b256(c: &C<'_>) -> bool { a::lida(c, "list_class").is_some_and(|v| v.verdadeiro()) }
fn t257(c: &C<'_>, o: &mut String) { a::poe(c, "loop", o); }
fn v257(c: &C<'_>) -> Option<V> { a::lida(c, "loop") }
fn b257(c: &C<'_>) -> bool { a::lida(c, "loop").is_some_and(|v| v.verdadeiro()) }
fn t258(c: &C<'_>, o: &mut String) { a::poe_ou(c, "max_height", "320", o); }
fn v258(c: &C<'_>) -> Option<V> { a::lida_ou(c, "max_height", "320") }
fn b258(c: &C<'_>) -> bool { a::lida_ou(c, "max_height", "320").is_some_and(|v| v.verdadeiro()) }
fn t259(c: &C<'_>, o: &mut String) { a::poe(c, "max_render_height", o); }
fn v259(c: &C<'_>) -> Option<V> { a::lida(c, "max_render_height") }
fn b259(c: &C<'_>) -> bool { a::lida(c, "max_render_height").is_some_and(|v| v.verdadeiro()) }
fn t260(c: &C<'_>, o: &mut String) { a::poe(c, "message", o); }
fn v260(c: &C<'_>) -> Option<V> { a::lida(c, "message") }
fn b260(c: &C<'_>) -> bool { a::lida(c, "message").is_some_and(|v| v.verdadeiro()) }
fn t261(c: &C<'_>, o: &mut String) { a::poe_ou(c, "mode", "single", o); }
fn v261(c: &C<'_>) -> Option<V> { a::lida_ou(c, "mode", "single") }
fn b261(c: &C<'_>) -> bool { a::lida_ou(c, "mode", "single").is_some_and(|v| v.verdadeiro()) }
fn t262(c: &C<'_>, o: &mut String) { a::poe_ou(c, "msg", "", o); }
fn v262(c: &C<'_>) -> Option<V> { a::lida_ou(c, "msg", "") }
fn b262(c: &C<'_>) -> bool { a::lida_ou(c, "msg", "").is_some_and(|v| v.verdadeiro()) }
fn t263(c: &C<'_>, o: &mut String) { a::poe(c, "muted", o); }
fn v263(c: &C<'_>) -> Option<V> { a::lida(c, "muted") }
fn b263(c: &C<'_>) -> bool { a::lida(c, "muted").is_some_and(|v| v.verdadeiro()) }
fn t264(c: &C<'_>, o: &mut String) { a::poe(c, "name", o); }
fn v264(c: &C<'_>) -> Option<V> { a::lida(c, "name") }
fn b264(c: &C<'_>) -> bool { a::lida(c, "name").is_some_and(|v| v.verdadeiro()) }
fn t265(c: &C<'_>, o: &mut String) { a::poe(c, "network", o); }
fn v265(c: &C<'_>) -> Option<V> { a::lida(c, "network") }
fn b265(c: &C<'_>) -> bool { a::lida(c, "network").is_some_and(|v| v.verdadeiro()) }
fn t266(c: &C<'_>, o: &mut String) { a::poe(c, "next_label", o); }
fn v266(c: &C<'_>) -> Option<V> { a::lida(c, "next_label") }
fn b266(c: &C<'_>) -> bool { a::lida(c, "next_label").is_some_and(|v| v.verdadeiro()) }
fn t267(c: &C<'_>, o: &mut String) { a::poe(c, "on_cancel", o); }
fn v267(c: &C<'_>) -> Option<V> { a::lida(c, "on_cancel") }
fn b267(c: &C<'_>) -> bool { a::lida(c, "on_cancel").is_some_and(|v| v.verdadeiro()) }
fn t268(c: &C<'_>, o: &mut String) { a::poe(c, "on_click", o); }
fn v268(c: &C<'_>) -> Option<V> { a::lida(c, "on_click") }
fn b268(c: &C<'_>) -> bool { a::lida(c, "on_click").is_some_and(|v| v.verdadeiro()) }
fn t269(c: &C<'_>, o: &mut String) { a::poe(c, "on_close", o); }
fn v269(c: &C<'_>) -> Option<V> { a::lida(c, "on_close") }
fn b269(c: &C<'_>) -> bool { a::lida(c, "on_close").is_some_and(|v| v.verdadeiro()) }
fn t270(c: &C<'_>, o: &mut String) { a::poe(c, "on_ended", o); }
fn v270(c: &C<'_>) -> Option<V> { a::lida(c, "on_ended") }
fn b270(c: &C<'_>) -> bool { a::lida(c, "on_ended").is_some_and(|v| v.verdadeiro()) }
fn t271(c: &C<'_>, o: &mut String) { a::poe(c, "on_error", o); }
fn v271(c: &C<'_>) -> Option<V> { a::lida(c, "on_error") }
fn b271(c: &C<'_>) -> bool { a::lida(c, "on_error").is_some_and(|v| v.verdadeiro()) }
fn t272(c: &C<'_>, o: &mut String) { a::poe(c, "on_finish", o); }
fn v272(c: &C<'_>) -> Option<V> { a::lida(c, "on_finish") }
fn b272(c: &C<'_>) -> bool { a::lida(c, "on_finish").is_some_and(|v| v.verdadeiro()) }
fn t273(c: &C<'_>, o: &mut String) { a::poe(c, "on_ready", o); }
fn v273(c: &C<'_>) -> Option<V> { a::lida(c, "on_ready") }
fn b273(c: &C<'_>) -> bool { a::lida(c, "on_ready").is_some_and(|v| v.verdadeiro()) }
fn t274(c: &C<'_>, o: &mut String) { a::poe(c, "on_remove", o); }
fn v274(c: &C<'_>) -> Option<V> { a::lida(c, "on_remove") }
fn b274(c: &C<'_>) -> bool { a::lida(c, "on_remove").is_some_and(|v| v.verdadeiro()) }
fn t275(c: &C<'_>, o: &mut String) { a::poe(c, "on_tracks", o); }
fn v275(c: &C<'_>) -> Option<V> { a::lida(c, "on_tracks") }
fn b275(c: &C<'_>) -> bool { a::lida(c, "on_tracks").is_some_and(|v| v.verdadeiro()) }
fn t276(c: &C<'_>, o: &mut String) { a::poe(c, "open", o); }
fn v276(c: &C<'_>) -> Option<V> { a::lida(c, "open") }
fn b276(c: &C<'_>) -> bool { a::lida(c, "open").is_some_and(|v| v.verdadeiro()) }
fn t277(c: &C<'_>, o: &mut String) { a::poe(c, "opt.id", o); }
fn v277(c: &C<'_>) -> Option<V> { a::lida(c, "opt.id") }
fn b277(c: &C<'_>) -> bool { a::lida(c, "opt.id").is_some_and(|v| v.verdadeiro()) }
fn t278(c: &C<'_>, o: &mut String) { a::poe(c, "opt.label", o); }
fn v278(c: &C<'_>) -> Option<V> { a::lida(c, "opt.label") }
fn b278(c: &C<'_>) -> bool { a::lida(c, "opt.label").is_some_and(|v| v.verdadeiro()) }
fn t279(c: &C<'_>, o: &mut String) { a::poe(c, "option_class", o); }
fn v279(c: &C<'_>) -> Option<V> { a::lida(c, "option_class") }
fn b279(c: &C<'_>) -> bool { a::lida(c, "option_class").is_some_and(|v| v.verdadeiro()) }
fn t280(c: &C<'_>, o: &mut String) { a::poe(c, "options_class", o); }
fn v280(c: &C<'_>) -> Option<V> { a::lida(c, "options_class") }
fn b280(c: &C<'_>) -> bool { a::lida(c, "options_class").is_some_and(|v| v.verdadeiro()) }
fn t281(c: &C<'_>, o: &mut String) { a::poe_ou(c, "order", "", o); }
fn v281(c: &C<'_>) -> Option<V> { a::lida_ou(c, "order", "") }
fn b281(c: &C<'_>) -> bool { a::lida_ou(c, "order", "").is_some_and(|v| v.verdadeiro()) }
fn t282(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "0", o); }
fn v282(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "0") }
fn b282(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "0").is_some_and(|v| v.verdadeiro()) }
fn t283(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "12", o); }
fn v283(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "12") }
fn b283(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "12").is_some_and(|v| v.verdadeiro()) }
fn t284(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "16", o); }
fn v284(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "16") }
fn b284(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "16").is_some_and(|v| v.verdadeiro()) }
fn t285(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "4 10", o); }
fn v285(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "4 10") }
fn b285(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "4 10").is_some_and(|v| v.verdadeiro()) }
fn t286(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "6 8", o); }
fn v286(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "6 8") }
fn b286(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "6 8").is_some_and(|v| v.verdadeiro()) }
fn t287(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "7 14", o); }
fn v287(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "7 14") }
fn b287(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "7 14").is_some_and(|v| v.verdadeiro()) }
fn t288(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 12", o); }
fn v288(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 12") }
fn b288(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 12").is_some_and(|v| v.verdadeiro()) }
fn t289(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 16", o); }
fn v289(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 16") }
fn b289(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 16").is_some_and(|v| v.verdadeiro()) }
fn t290(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 2", o); }
fn v290(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 2") }
fn b290(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 2").is_some_and(|v| v.verdadeiro()) }
fn t291(c: &C<'_>, o: &mut String) { a::poe_ou(c, "page_spacing", "12", o); }
fn v291(c: &C<'_>) -> Option<V> { a::lida_ou(c, "page_spacing", "12") }
fn b291(c: &C<'_>) -> bool { a::lida_ou(c, "page_spacing", "12").is_some_and(|v| v.verdadeiro()) }
fn t292(c: &C<'_>, o: &mut String) { a::poe(c, "par.label", o); }
fn v292(c: &C<'_>) -> Option<V> { a::lida(c, "par.label") }
fn b292(c: &C<'_>) -> bool { a::lida(c, "par.label").is_some_and(|v| v.verdadeiro()) }
fn t293(c: &C<'_>, o: &mut String) { a::poe_ou(c, "par.value", "", o); }
fn v293(c: &C<'_>) -> Option<V> { a::lida_ou(c, "par.value", "") }
fn b293(c: &C<'_>) -> bool { a::lida_ou(c, "par.value", "").is_some_and(|v| v.verdadeiro()) }
fn t294(c: &C<'_>, o: &mut String) { a::poe(c, "par.value", o); }
fn v294(c: &C<'_>) -> Option<V> { a::lida(c, "par.value") }
fn b294(c: &C<'_>) -> bool { a::lida(c, "par.value").is_some_and(|v| v.verdadeiro()) }
fn t295(c: &C<'_>, o: &mut String) { a::poe_ou(c, "placeholder", "Digite um comando…", o); }
fn v295(c: &C<'_>) -> Option<V> { a::lida_ou(c, "placeholder", "Digite um comando…") }
fn b295(c: &C<'_>) -> bool { a::lida_ou(c, "placeholder", "Digite um comando…").is_some_and(|v| v.verdadeiro()) }
fn t296(c: &C<'_>, o: &mut String) { a::poe(c, "placeholder", o); }
fn v296(c: &C<'_>) -> Option<V> { a::lida(c, "placeholder") }
fn b296(c: &C<'_>) -> bool { a::lida(c, "placeholder").is_some_and(|v| v.verdadeiro()) }
fn t297(c: &C<'_>, o: &mut String) { a::poe(c, "poster", o); }
fn v297(c: &C<'_>) -> Option<V> { a::lida(c, "poster") }
fn b297(c: &C<'_>) -> bool { a::lida(c, "poster").is_some_and(|v| v.verdadeiro()) }
fn t298(c: &C<'_>, o: &mut String) { a::poe_ou(c, "prefix", "", o); }
fn v298(c: &C<'_>) -> Option<V> { a::lida_ou(c, "prefix", "") }
fn b298(c: &C<'_>) -> bool { a::lida_ou(c, "prefix", "").is_some_and(|v| v.verdadeiro()) }
fn t299(c: &C<'_>, o: &mut String) { a::poe(c, "prefix", o); }
fn v299(c: &C<'_>) -> Option<V> { a::lida(c, "prefix") }
fn b299(c: &C<'_>) -> bool { a::lida(c, "prefix").is_some_and(|v| v.verdadeiro()) }
fn t300(c: &C<'_>, o: &mut String) { a::poe(c, "preview", o); }
fn v300(c: &C<'_>) -> Option<V> { a::lida(c, "preview") }
fn b300(c: &C<'_>) -> bool { a::lida(c, "preview").is_some_and(|v| v.verdadeiro()) }
fn t301(c: &C<'_>, o: &mut String) { a::poe_ou(c, "radius", "4", o); }
fn v301(c: &C<'_>) -> Option<V> { a::lida_ou(c, "radius", "4") }
fn b301(c: &C<'_>) -> bool { a::lida_ou(c, "radius", "4").is_some_and(|v| v.verdadeiro()) }
fn t302(c: &C<'_>, o: &mut String) { a::poe(c, "reject", o); }
fn v302(c: &C<'_>) -> Option<V> { a::lida(c, "reject") }
fn b302(c: &C<'_>) -> bool { a::lida(c, "reject").is_some_and(|v| v.verdadeiro()) }
fn t303(c: &C<'_>, o: &mut String) { a::poe_ou(c, "required", "false", o); }
fn v303(c: &C<'_>) -> Option<V> { a::lida_ou(c, "required", "false") }
fn b303(c: &C<'_>) -> bool { a::lida_ou(c, "required", "false").is_some_and(|v| v.verdadeiro()) }
fn t304(c: &C<'_>, o: &mut String) { a::poe(c, "row_class", o); }
fn v304(c: &C<'_>) -> Option<V> { a::lida(c, "row_class") }
fn b304(c: &C<'_>) -> bool { a::lida(c, "row_class").is_some_and(|v| v.verdadeiro()) }
fn t305(c: &C<'_>, o: &mut String) { a::poe_ou(c, "rules", "", o); }
fn v305(c: &C<'_>) -> Option<V> { a::lida_ou(c, "rules", "") }
fn b305(c: &C<'_>) -> bool { a::lida_ou(c, "rules", "").is_some_and(|v| v.verdadeiro()) }
fn t306(c: &C<'_>, o: &mut String) { a::poe(c, "selected", o); }
fn v306(c: &C<'_>) -> Option<V> { a::lida(c, "selected") }
fn b306(c: &C<'_>) -> bool { a::lida(c, "selected").is_some_and(|v| v.verdadeiro()) }
fn t307(c: &C<'_>, o: &mut String) { a::poe_ou(c, "shape", "box", o); }
fn v307(c: &C<'_>) -> Option<V> { a::lida_ou(c, "shape", "box") }
fn b307(c: &C<'_>) -> bool { a::lida_ou(c, "shape", "box").is_some_and(|v| v.verdadeiro()) }
fn t308(c: &C<'_>, o: &mut String) { a::poe_ou(c, "show", "true", o); }
fn v308(c: &C<'_>) -> Option<V> { a::lida_ou(c, "show", "true") }
fn b308(c: &C<'_>) -> bool { a::lida_ou(c, "show", "true").is_some_and(|v| v.verdadeiro()) }
fn t309(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "10", o); }
fn v309(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "10") }
fn b309(c: &C<'_>) -> bool { a::lida_ou(c, "size", "10").is_some_and(|v| v.verdadeiro()) }
fn t310(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "12", o); }
fn v310(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "12") }
fn b310(c: &C<'_>) -> bool { a::lida_ou(c, "size", "12").is_some_and(|v| v.verdadeiro()) }
fn t311(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "13", o); }
fn v311(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "13") }
fn b311(c: &C<'_>) -> bool { a::lida_ou(c, "size", "13").is_some_and(|v| v.verdadeiro()) }
fn t312(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "14", o); }
fn v312(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "14") }
fn b312(c: &C<'_>) -> bool { a::lida_ou(c, "size", "14").is_some_and(|v| v.verdadeiro()) }
fn t313(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "15", o); }
fn v313(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "15") }
fn b313(c: &C<'_>) -> bool { a::lida_ou(c, "size", "15").is_some_and(|v| v.verdadeiro()) }
fn t314(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "240", o); }
fn v314(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "240") }
fn b314(c: &C<'_>) -> bool { a::lida_ou(c, "size", "240").is_some_and(|v| v.verdadeiro()) }
fn t315(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "40", o); }
fn v315(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "40") }
fn b315(c: &C<'_>) -> bool { a::lida_ou(c, "size", "40").is_some_and(|v| v.verdadeiro()) }
fn t316(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_actions", "false", o); }
fn v316(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_actions", "false") }
fn b316(c: &C<'_>) -> bool { a::lida_ou(c, "slot_actions", "false").is_some_and(|v| v.verdadeiro()) }
fn t317(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_aside", "false", o); }
fn v317(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_aside", "false") }
fn b317(c: &C<'_>) -> bool { a::lida_ou(c, "slot_aside", "false").is_some_and(|v| v.verdadeiro()) }
fn t318(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_footer", "false", o); }
fn v318(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_footer", "false") }
fn b318(c: &C<'_>) -> bool { a::lida_ou(c, "slot_footer", "false").is_some_and(|v| v.verdadeiro()) }
fn t319(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_prefix", "false", o); }
fn v319(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_prefix", "false") }
fn b319(c: &C<'_>) -> bool { a::lida_ou(c, "slot_prefix", "false").is_some_and(|v| v.verdadeiro()) }
fn t320(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_suffix", "false", o); }
fn v320(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_suffix", "false") }
fn b320(c: &C<'_>) -> bool { a::lida_ou(c, "slot_suffix", "false").is_some_and(|v| v.verdadeiro()) }
fn t321(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "10", o); }
fn v321(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "10") }
fn b321(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "10").is_some_and(|v| v.verdadeiro()) }
fn t322(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "12", o); }
fn v322(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "12") }
fn b322(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "12").is_some_and(|v| v.verdadeiro()) }
fn t323(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "14", o); }
fn v323(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "14") }
fn b323(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "14").is_some_and(|v| v.verdadeiro()) }
fn t324(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "16", o); }
fn v324(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "16") }
fn b324(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "16").is_some_and(|v| v.verdadeiro()) }
fn t325(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "2", o); }
fn v325(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "2") }
fn b325(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "2").is_some_and(|v| v.verdadeiro()) }
fn t326(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "4", o); }
fn v326(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "4") }
fn b326(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "4").is_some_and(|v| v.verdadeiro()) }
fn t327(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "6", o); }
fn v327(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "6") }
fn b327(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "6").is_some_and(|v| v.verdadeiro()) }
fn t328(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "8", o); }
fn v328(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "8") }
fn b328(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "8").is_some_and(|v| v.verdadeiro()) }
fn t329(c: &C<'_>, o: &mut String) { a::poe(c, "speed", o); }
fn v329(c: &C<'_>) -> Option<V> { a::lida(c, "speed") }
fn b329(c: &C<'_>) -> bool { a::lida(c, "speed").is_some_and(|v| v.verdadeiro()) }
fn t330(c: &C<'_>, o: &mut String) { a::poe(c, "src", o); }
fn v330(c: &C<'_>) -> Option<V> { a::lida(c, "src") }
fn b330(c: &C<'_>) -> bool { a::lida(c, "src").is_some_and(|v| v.verdadeiro()) }
fn t331(c: &C<'_>, o: &mut String) { a::poe(c, "start", o); }
fn v331(c: &C<'_>) -> Option<V> { a::lida(c, "start") }
fn b331(c: &C<'_>) -> bool { a::lida(c, "start").is_some_and(|v| v.verdadeiro()) }
fn t332(c: &C<'_>, o: &mut String) { a::poe(c, "state", o); }
fn v332(c: &C<'_>) -> Option<V> { a::lida(c, "state") }
fn b332(c: &C<'_>) -> bool { a::lida(c, "state").is_some_and(|v| v.verdadeiro()) }
fn t333(c: &C<'_>, o: &mut String) { a::poe(c, "steps", o); }
fn v333(c: &C<'_>) -> Option<V> { a::lida(c, "steps") }
fn b333(c: &C<'_>) -> bool { a::lida(c, "steps").is_some_and(|v| v.verdadeiro()) }
fn t334(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle_lang", o); }
fn v334(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle_lang") }
fn b334(c: &C<'_>) -> bool { a::lida(c, "subtitle_lang").is_some_and(|v| v.verdadeiro()) }
fn t335(c: &C<'_>, o: &mut String) { a::poe_ou(c, "subtitle_size", "13", o); }
fn v335(c: &C<'_>) -> Option<V> { a::lida_ou(c, "subtitle_size", "13") }
fn b335(c: &C<'_>) -> bool { a::lida_ou(c, "subtitle_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t336(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle", o); }
fn v336(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle") }
fn b336(c: &C<'_>) -> bool { a::lida(c, "subtitle").is_some_and(|v| v.verdadeiro()) }
fn t337(c: &C<'_>, o: &mut String) { a::poe(c, "sub", o); }
fn v337(c: &C<'_>) -> Option<V> { a::lida(c, "sub") }
fn b337(c: &C<'_>) -> bool { a::lida(c, "sub").is_some_and(|v| v.verdadeiro()) }
fn t338(c: &C<'_>, o: &mut String) { a::poe_ou(c, "suffix", "", o); }
fn v338(c: &C<'_>) -> Option<V> { a::lida_ou(c, "suffix", "") }
fn b338(c: &C<'_>) -> bool { a::lida_ou(c, "suffix", "").is_some_and(|v| v.verdadeiro()) }
fn t339(c: &C<'_>, o: &mut String) { a::poe(c, "suffix", o); }
fn v339(c: &C<'_>) -> Option<V> { a::lida(c, "suffix") }
fn b339(c: &C<'_>) -> bool { a::lida(c, "suffix").is_some_and(|v| v.verdadeiro()) }
fn t340(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.audio")], &[])).texto()); }
fn v340(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.audio")], &[])) }
fn b340(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.audio")], &[])).verdadeiro() }
fn t341(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.no_subtitles")], &[])).texto()); }
fn v341(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.no_subtitles")], &[])) }
fn b341(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.no_subtitles")], &[])).verdadeiro() }
fn t342(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.pause")], &[])).texto()); }
fn v342(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.pause")], &[])) }
fn b342(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.pause")], &[])).verdadeiro() }
fn t343(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.play")], &[])).texto()); }
fn v343(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.play")], &[])) }
fn b343(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.play")], &[])).verdadeiro() }
fn t344(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.position")], &[])).texto()); }
fn v344(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.position")], &[])) }
fn b344(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.position")], &[])).verdadeiro() }
fn t345(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.replay")], &[])).texto()); }
fn v345(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.replay")], &[])) }
fn b345(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.replay")], &[])).verdadeiro() }
fn t346(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.retry")], &[])).texto()); }
fn v346(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.retry")], &[])) }
fn b346(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.retry")], &[])).verdadeiro() }
fn t347(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.speed")], &[])).texto()); }
fn v347(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.speed")], &[])) }
fn b347(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.speed")], &[])).verdadeiro() }
fn t348(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[])).texto()); }
fn v348(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[])) }
fn b348(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[])).verdadeiro() }
fn t349(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.volume")], &[])).texto()); }
fn v349(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.volume")], &[])) }
fn b349(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.volume")], &[])).verdadeiro() }
fn t350(c: &C<'_>, o: &mut String) { a::poe(c, "tab.id", o); }
fn v350(c: &C<'_>) -> Option<V> { a::lida(c, "tab.id") }
fn b350(c: &C<'_>) -> bool { a::lida(c, "tab.id").is_some_and(|v| v.verdadeiro()) }
fn t351(c: &C<'_>, o: &mut String) { a::poe(c, "tab.label", o); }
fn v351(c: &C<'_>) -> Option<V> { a::lida(c, "tab.label") }
fn b351(c: &C<'_>) -> bool { a::lida(c, "tab.label").is_some_and(|v| v.verdadeiro()) }
fn t352(c: &C<'_>, o: &mut String) { a::poe(c, "tab_active_class", o); }
fn v352(c: &C<'_>) -> Option<V> { a::lida(c, "tab_active_class") }
fn b352(c: &C<'_>) -> bool { a::lida(c, "tab_active_class").is_some_and(|v| v.verdadeiro()) }
fn t353(c: &C<'_>, o: &mut String) { a::poe(c, "tab_class", o); }
fn v353(c: &C<'_>) -> Option<V> { a::lida(c, "tab_class") }
fn b353(c: &C<'_>) -> bool { a::lida(c, "tab_class").is_some_and(|v| v.verdadeiro()) }
fn t354(c: &C<'_>, o: &mut String) { a::poe_ou(c, "tab_padding", "7 14", o); }
fn v354(c: &C<'_>) -> Option<V> { a::lida_ou(c, "tab_padding", "7 14") }
fn b354(c: &C<'_>) -> bool { a::lida_ou(c, "tab_padding", "7 14").is_some_and(|v| v.verdadeiro()) }
fn t355(c: &C<'_>, o: &mut String) { a::poe_ou(c, "text_size", "12", o); }
fn v355(c: &C<'_>) -> Option<V> { a::lida_ou(c, "text_size", "12") }
fn b355(c: &C<'_>) -> bool { a::lida_ou(c, "text_size", "12").is_some_and(|v| v.verdadeiro()) }
fn t356(c: &C<'_>, o: &mut String) { a::poe(c, "text", o); }
fn v356(c: &C<'_>) -> Option<V> { a::lida(c, "text") }
fn b356(c: &C<'_>) -> bool { a::lida(c, "text").is_some_and(|v| v.verdadeiro()) }
fn t357(c: &C<'_>, o: &mut String) { a::poe(c, "title_class", o); }
fn v357(c: &C<'_>) -> Option<V> { a::lida(c, "title_class") }
fn b357(c: &C<'_>) -> bool { a::lida(c, "title_class").is_some_and(|v| v.verdadeiro()) }
fn t358(c: &C<'_>, o: &mut String) { a::poe_ou(c, "title_size", "13", o); }
fn v358(c: &C<'_>) -> Option<V> { a::lida_ou(c, "title_size", "13") }
fn b358(c: &C<'_>) -> bool { a::lida_ou(c, "title_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t359(c: &C<'_>, o: &mut String) { a::poe_ou(c, "title_size", "16", o); }
fn v359(c: &C<'_>) -> Option<V> { a::lida_ou(c, "title_size", "16") }
fn b359(c: &C<'_>) -> bool { a::lida_ou(c, "title_size", "16").is_some_and(|v| v.verdadeiro()) }
fn t360(c: &C<'_>, o: &mut String) { a::poe(c, "titles", o); }
fn v360(c: &C<'_>) -> Option<V> { a::lida(c, "titles") }
fn b360(c: &C<'_>) -> bool { a::lida(c, "titles").is_some_and(|v| v.verdadeiro()) }
fn t361(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); }
fn v361(c: &C<'_>) -> Option<V> { a::lida(c, "title") }
fn b361(c: &C<'_>) -> bool { a::lida(c, "title").is_some_and(|v| v.verdadeiro()) }
fn t362(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); a::poe_ou(c, "slot_actions", "", o);  }
fn t363(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); a::poe(c, "subtitle", o);  }
fn t364(c: &C<'_>, o: &mut String) { a::poe(c, "tooltip_delay", o); }
fn v364(c: &C<'_>) -> Option<V> { a::lida(c, "tooltip_delay") }
fn b364(c: &C<'_>) -> bool { a::lida(c, "tooltip_delay").is_some_and(|v| v.verdadeiro()) }
fn t365(c: &C<'_>, o: &mut String) { a::poe_ou(c, "tooltip", "", o); }
fn v365(c: &C<'_>) -> Option<V> { a::lida_ou(c, "tooltip", "") }
fn b365(c: &C<'_>) -> bool { a::lida_ou(c, "tooltip", "").is_some_and(|v| v.verdadeiro()) }
fn t366(c: &C<'_>, o: &mut String) { a::poe(c, "tooltip", o); }
fn v366(c: &C<'_>) -> Option<V> { a::lida(c, "tooltip") }
fn b366(c: &C<'_>) -> bool { a::lida(c, "tooltip").is_some_and(|v| v.verdadeiro()) }
fn t367(c: &C<'_>, o: &mut String) { a::poe(c, "tracks", o); }
fn v367(c: &C<'_>) -> Option<V> { a::lida(c, "tracks") }
fn b367(c: &C<'_>) -> bool { a::lida(c, "tracks").is_some_and(|v| v.verdadeiro()) }
fn t368(c: &C<'_>, o: &mut String) { a::poe(c, "valid", o); }
fn v368(c: &C<'_>) -> Option<V> { a::lida(c, "valid") }
fn b368(c: &C<'_>) -> bool { a::lida(c, "valid").is_some_and(|v| v.verdadeiro()) }
fn t369(c: &C<'_>, o: &mut String) { a::poe(c, "value", o); }
fn v369(c: &C<'_>) -> Option<V> { a::lida(c, "value") }
fn b369(c: &C<'_>) -> bool { a::lida(c, "value").is_some_and(|v| v.verdadeiro()) }
fn t370(c: &C<'_>, o: &mut String) { a::poe_ou(c, "variant", "info", o); }
fn v370(c: &C<'_>) -> Option<V> { a::lida_ou(c, "variant", "info") }
fn b370(c: &C<'_>) -> bool { a::lida_ou(c, "variant", "info").is_some_and(|v| v.verdadeiro()) }
fn t371(c: &C<'_>, o: &mut String) { a::poe_ou(c, "variant", "primary", o); }
fn v371(c: &C<'_>) -> Option<V> { a::lida_ou(c, "variant", "primary") }
fn b371(c: &C<'_>) -> bool { a::lida_ou(c, "variant", "primary").is_some_and(|v| v.verdadeiro()) }
fn t372(c: &C<'_>, o: &mut String) { a::poe_ou(c, "virtualize", "0", o); }
fn v372(c: &C<'_>) -> Option<V> { a::lida_ou(c, "virtualize", "0") }
fn b372(c: &C<'_>) -> bool { a::lida_ou(c, "virtualize", "0").is_some_and(|v| v.verdadeiro()) }
fn t373(c: &C<'_>, o: &mut String) { a::poe(c, "volume", o); }
fn v373(c: &C<'_>) -> Option<V> { a::lida(c, "volume") }
fn b373(c: &C<'_>) -> bool { a::lida(c, "volume").is_some_and(|v| v.verdadeiro()) }
fn t374(c: &C<'_>, o: &mut String) { a::poe_ou(c, "width", "72", o); }
fn v374(c: &C<'_>) -> Option<V> { a::lida_ou(c, "width", "72") }
fn b374(c: &C<'_>) -> bool { a::lida_ou(c, "width", "72").is_some_and(|v| v.verdadeiro()) }
fn t375(c: &C<'_>, o: &mut String) { a::poe_ou(c, "width", "fill", o); }
fn v375(c: &C<'_>) -> Option<V> { a::lida_ou(c, "width", "fill") }
fn b375(c: &C<'_>) -> bool { a::lida_ou(c, "width", "fill").is_some_and(|v| v.verdadeiro()) }
fn t376(c: &C<'_>, o: &mut String) { a::poe(c, "width", o); }
fn v376(c: &C<'_>) -> Option<V> { a::lida(c, "width") }
fn b376(c: &C<'_>) -> bool { a::lida(c, "width").is_some_and(|v| v.verdadeiro()) }
fn t377(c: &C<'_>, o: &mut String) { o.push_str(&(V::Objeto("{}".to_string())).texto()); }
fn v377(c: &C<'_>) -> Option<V> { Some(V::Objeto("{}".to_string())) }
fn b377(c: &C<'_>) -> bool { (V::Objeto("{}".to_string())).verdadeiro() }
pub static TEXTOS: &[a::Texto] = &[
a::Texto { fonte: "__estado.{__inst}.faixas", texto: t0, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.filme", texto: t1, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.menu_audio", texto: t2, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.menu_legenda", texto: t3, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.menu_velocidade", texto: t4, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.parado", texto: t5, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.sob", texto: t6, valor: None, verdade: None },
a::Texto { fonte: "accordion-body {body_class}", texto: t7, valor: None, verdade: None },
a::Texto { fonte: "accordion-head {head_class}", texto: t8, valor: None, verdade: None },
a::Texto { fonte: "accordion-mark {mark_class}", texto: t9, valor: None, verdade: None },
a::Texto { fonte: "accordion-sub {sub_class}", texto: t10, valor: None, verdade: None },
a::Texto { fonte: "alert alert-{variant|info}", texto: t11, valor: None, verdade: None },
a::Texto { fonte: "alert-description {description_class}", texto: t12, valor: None, verdade: None },
a::Texto { fonte: "alert-icon alert-icon-{variant|info}", texto: t13, valor: None, verdade: None },
a::Texto { fonte: "alert-title {title_class}", texto: t14, valor: None, verdade: None },
a::Texto { fonte: "app:{on_accept}", texto: t15, valor: None, verdade: None },
a::Texto { fonte: "app:{on_action}", texto: t16, valor: None, verdade: None },
a::Texto { fonte: "app:{on_click}", texto: t17, valor: None, verdade: None },
a::Texto { fonte: "app:{on_close}", texto: t18, valor: None, verdade: None },
a::Texto { fonte: "app:{on_destructive}", texto: t19, valor: None, verdade: None },
a::Texto { fonte: "app:{on_reject}", texto: t20, valor: None, verdade: None },
a::Texto { fonte: "app:{on_select}:{cmd.id}", texto: t21, valor: None, verdade: None },
a::Texto { fonte: "avatar-fallback {fallback_class}", texto: t22, valor: None, verdade: None },
a::Texto { fonte: "avatar-initials {initials_class}", texto: t23, valor: None, verdade: None },
a::Texto { fonte: "badge-text {text_class}", texto: t24, valor: None, verdade: None },
a::Texto { fonte: "bbox-accept {accept_class}", texto: t25, valor: None, verdade: None },
a::Texto { fonte: "bbox-destructive {destructive_class}", texto: t26, valor: None, verdade: None },
a::Texto { fonte: "bbox-reject {reject_class}", texto: t27, valor: None, verdade: None },
a::Texto { fonte: "card-subtitle {subtitle_class}", texto: t28, valor: None, verdade: None },
a::Texto { fonte: "chip-close {close_class}", texto: t29, valor: None, verdade: None },
a::Texto { fonte: "chip-label {label_class}", texto: t30, valor: None, verdade: None },
a::Texto { fonte: "command-hint {hint_class}", texto: t31, valor: None, verdade: None },
a::Texto { fonte: "command-item {item_class}", texto: t32, valor: None, verdade: None },
a::Texto { fonte: "commandlink-desc {desc_class}", texto: t33, valor: None, verdade: None },
a::Texto { fonte: "commandlink-title {title_class}", texto: t34, valor: None, verdade: None },
a::Texto { fonte: "dec:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t35, valor: None, verdade: None },
a::Texto { fonte: "dl-label {label_class}", texto: t36, valor: None, verdade: None },
a::Texto { fonte: "dl-value {value_class}", texto: t37, valor: None, verdade: None },
a::Texto { fonte: "drawer-panel {panel_class}", texto: t38, valor: None, verdade: None },
a::Texto { fonte: "edit:{value}", texto: t39, valor: None, verdade: None },
a::Texto { fonte: "edit:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t40, valor: None, verdade: None },
a::Texto { fonte: "field-description {description_class}", texto: t41, valor: None, verdade: None },
a::Texto { fonte: "field-error {error_class}", texto: t42, valor: None, verdade: None },
a::Texto { fonte: "field-label {label_class}", texto: t43, valor: None, verdade: None },
a::Texto { fonte: "fontselect-item fontselect-item-sel {item_class} {selected_class}", texto: t44, valor: None, verdade: None },
a::Texto { fonte: "fontselect-item {item_class}", texto: t45, valor: None, verdade: None },
a::Texto { fonte: "frame-box {box_class}", texto: t46, valor: None, verdade: None },
a::Texto { fonte: "frame-filled {box_class}", texto: t47, valor: None, verdade: None },
a::Texto { fonte: "groupbox-frame {frame_class}", texto: t48, valor: None, verdade: None },
a::Texto { fonte: "groupbox-title {title_class}", texto: t49, valor: None, verdade: None },
a::Texto { fonte: "inc:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t50, valor: None, verdade: None },
a::Texto { fonte: "inputgroup-addon {addon_class}", texto: t51, valor: None, verdade: None },
a::Texto { fonte: "kbd-text {text_class}", texto: t52, valor: None, verdade: None },
a::Texto { fonte: "listview-item listview-item-sel {item_class} {selected_class}", texto: t53, valor: None, verdade: None },
a::Texto { fonte: "listview-item {item_class}", texto: t54, valor: None, verdade: None },
a::Texto { fonte: "listview-sub {sub_class}", texto: t55, valor: None, verdade: None },
a::Texto { fonte: "notification-dot {dot_class}", texto: t56, valor: None, verdade: None },
a::Texto { fonte: "only:{value}|{id}", texto: t57, valor: None, verdade: None },
a::Texto { fonte: "pick:{mode|single}|{value}|{it.id}", texto: t58, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{fam}", texto: t59, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{opt.id}", texto: t60, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{tab.id}", texto: t61, valor: None, verdade: None },
a::Texto { fonte: "player {class}", texto: t62, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@f.selected) ? 'player-item--on' : ''}", texto: t63, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 0.5) ? 'player-item--on' : ''}", texto: t64, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 0.75) ? 'player-item--on' : ''}", texto: t65, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 1) ? 'player-item--on' : ''}", texto: t66, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 1.25) ? 'player-item--on' : ''}", texto: t67, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 1.5) ? 'player-item--on' : ''}", texto: t68, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 2) ? 'player-item--on' : ''}", texto: t69, valor: None, verdade: None },
a::Texto { fonte: "player-{name}", texto: t70, valor: None, verdade: None },
a::Texto { fonte: "sizegrip {grip_class}", texto: t71, valor: None, verdade: None },
a::Texto { fonte: "spinbox-step {step_class}", texto: t72, valor: None, verdade: None },
a::Texto { fonte: "splash-panel {panel_class}", texto: t73, valor: None, verdade: None },
a::Texto { fonte: "stackview-page {page_class}", texto: t74, valor: None, verdade: None },
a::Texto { fonte: "statusbar {bar_class}", texto: t75, valor: None, verdade: None },
a::Texto { fonte: "statusbar-message {message_class}", texto: t76, valor: None, verdade: None },
a::Texto { fonte: "tab tab-active {tab_class} {tab_active_class}", texto: t77, valor: None, verdade: None },
a::Texto { fonte: "tab {tab_class}", texto: t78, valor: None, verdade: None },
a::Texto { fonte: "tabs-page {page_class}", texto: t79, valor: None, verdade: None },
a::Texto { fonte: "toggle:{value}|{id}", texto: t80, valor: None, verdade: None },
a::Texto { fonte: "toolbar {bar_class}", texto: t81, valor: None, verdade: None },
a::Texto { fonte: "toolbutton-icon {icon_class}", texto: t82, valor: None, verdade: None },
a::Texto { fonte: "toolbutton-label {label_class}", texto: t83, valor: None, verdade: None },
a::Texto { fonte: "video:next_audio:{@name}", texto: t84, valor: None, verdade: None },
a::Texto { fonte: "video:pause:{@name}", texto: t85, valor: None, verdade: None },
a::Texto { fonte: "video:play:{@name}", texto: t86, valor: None, verdade: None },
a::Texto { fonte: "video:seek:{@name}", texto: t87, valor: None, verdade: None },
a::Texto { fonte: "video:select:{@name}:{\"audio\"}:{@f.id}", texto: t88, valor: None, verdade: None },
a::Texto { fonte: "video:select:{@name}:{\"subtitles\"}", texto: t89, valor: None, verdade: None },
a::Texto { fonte: "video:select:{@name}:{\"subtitles\"}:{@f.id}", texto: t90, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{-5}", texto: t91, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{-600}", texto: t92, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{-60}", texto: t93, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{5}", texto: t94, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{600}", texto: t95, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{60}", texto: t96, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{0.5}", texto: t97, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{0.75}", texto: t98, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{1.25}", texto: t99, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{1.5}", texto: t100, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{1}", texto: t101, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{2}", texto: t102, valor: None, verdade: None },
a::Texto { fonte: "video:speed_by:{@name}:{-1}", texto: t103, valor: None, verdade: None },
a::Texto { fonte: "video:speed_by:{@name}:{1}", texto: t104, valor: None, verdade: None },
a::Texto { fonte: "video:toggle:{@name}", texto: t105, valor: None, verdade: None },
a::Texto { fonte: "video:toggle_mute:{@name}", texto: t106, valor: None, verdade: None },
a::Texto { fonte: "video:toggle_subtitles:{@name}", texto: t107, valor: None, verdade: None },
a::Texto { fonte: "video:volume:{@name}", texto: t108, valor: None, verdade: None },
a::Texto { fonte: "video:volume_by:{@name}:{-0.05}", texto: t109, valor: None, verdade: None },
a::Texto { fonte: "video:volume_by:{@name}:{0.05}", texto: t110, valor: None, verdade: None },
a::Texto { fonte: "window:resize:{corner|se}", texto: t111, valor: None, verdade: None },
a::Texto { fonte: "window:toggle_fullscreen:{\"player-@name\"}", texto: t112, valor: None, verdade: None },
a::Texto { fonte: "{!@parado && (@title || @slot_top)}", texto: t113, valor: Some(v113), verdade: Some(b113) },
a::Texto { fonte: "{!@parado && @filme.status != \"error\"}", texto: t114, valor: Some(v114), verdade: Some(b114) },
a::Texto { fonte: "{\"audio\" in @features && len(@faixas.audio) > 1}", texto: t115, valor: Some(v115), verdade: Some(b115) },
a::Texto { fonte: "{\"fullscreen\" in @features}", texto: t116, valor: Some(v116), verdade: Some(b116) },
a::Texto { fonte: "{\"play\" in @features}", texto: t117, valor: Some(v117), verdade: Some(b117) },
a::Texto { fonte: "{\"speed\" in @features}", texto: t118, valor: Some(v118), verdade: Some(b118) },
a::Texto { fonte: "{\"subtitles\" in @features && @faixas.subtitles is not empty}", texto: t119, valor: Some(v119), verdade: Some(b119) },
a::Texto { fonte: "{\"time\" in @features}", texto: t120, valor: Some(v120), verdade: Some(b120) },
a::Texto { fonte: "{\"volume\" in @features}", texto: t121, valor: Some(v121), verdade: Some(b121) },
a::Texto { fonte: "{@app.glacier_window_fullscreen ? \"glacier:exit-fullscreen\" : \"glacier:fullscreen\"}", texto: t122, valor: Some(v122), verdade: Some(b122) },
a::Texto { fonte: "{@app.glacier_window_fullscreen ? t(\"glacier.player.exit_fullscreen\") : t(\"glacier.player.fullscreen\")}", texto: t123, valor: Some(v123), verdade: Some(b123) },
a::Texto { fonte: "{@app.glacier_window_fullscreen}", texto: t124, valor: Some(v124), verdade: Some(b124) },
a::Texto { fonte: "{@f.title ? \"@f.title @f.lang\" : (@f.lang ? @f.lang : t(\"glacier.player.track\", n = @f.id))}", texto: t125, valor: Some(v125), verdade: Some(b125) },
a::Texto { fonte: "{@filme.duration > 0}", texto: t126, valor: Some(v126), verdade: Some(b126) },
a::Texto { fonte: "{@filme.muted ? 0 : @filme.volume}", texto: t127, valor: Some(v127), verdade: Some(b127) },
a::Texto { fonte: "{@filme.muted ? t(\"glacier.player.muted\") : percent(@filme.volume)}", texto: t128, valor: Some(v128), verdade: Some(b128) },
a::Texto { fonte: "{@filme.muted ? t(\"glacier.player.unmute\") : t(\"glacier.player.mute\")}", texto: t129, valor: Some(v129), verdade: Some(b129) },
a::Texto { fonte: "{@filme.muted || @filme.volume == 0 ? \"glacier:muted\" : \"glacier:volume\"}", texto: t130, valor: Some(v130), verdade: Some(b130) },
a::Texto { fonte: "{@filme.speed}×", texto: t131, valor: None, verdade: None },
a::Texto { fonte: "{@filme.status != \"playing\" || @menu_velocidade || @menu_audio || @menu_legenda}", texto: t132, valor: Some(v132), verdade: Some(b132) },
a::Texto { fonte: "{@filme.status == \"ended\"}", texto: t133, valor: Some(v133), verdade: Some(b133) },
a::Texto { fonte: "{@filme.status == \"error\"}", texto: t134, valor: Some(v134), verdade: Some(b134) },
a::Texto { fonte: "{@filme.status == \"loading\" || @filme.status == \"buffering\"}", texto: t135, valor: Some(v135), verdade: Some(b135) },
a::Texto { fonte: "{@filme.status == \"paused\"}", texto: t136, valor: Some(v136), verdade: Some(b136) },
a::Texto { fonte: "{@filme.status == \"playing\" && !@parado}", texto: t137, valor: Some(v137), verdade: Some(b137) },
a::Texto { fonte: "{@filme.status in [\"playing\", \"buffering\"]}", texto: t138, valor: Some(v138), verdade: Some(b138) },
a::Texto { fonte: "{@filme.status in [\"playing\", \"paused\"] ? \"@filme.muted @filme.volume\" : \"\"}", texto: t139, valor: Some(v139), verdade: Some(b139) },
a::Texto { fonte: "{@filme.status in [\"playing\", \"paused\"] ? @filme.speed : \"\"}", texto: t140, valor: Some(v140), verdade: Some(b140) },
a::Texto { fonte: "{@menu_audio ? \"\" : t(\"glacier.player.audio\")}", texto: t141, valor: Some(v141), verdade: Some(b141) },
a::Texto { fonte: "{@menu_legenda ? \"\" : t(\"glacier.player.subtitles\")}", texto: t142, valor: Some(v142), verdade: Some(b142) },
a::Texto { fonte: "{@menu_velocidade ? \"\" : t(\"glacier.player.speed\")}", texto: t143, valor: Some(v143), verdade: Some(b143) },
a::Texto { fonte: "{@shortcuts}", texto: t144, valor: Some(v144), verdade: Some(b144) },
a::Texto { fonte: "{@slot_controls}", texto: t145, valor: Some(v145), verdade: Some(b145) },
a::Texto { fonte: "{__dialog.decimals|0}", texto: t146, valor: Some(v146), verdade: Some(b146) },
a::Texto { fonte: "{__dialog.indeterminado|Trabalhando…}", texto: t147, valor: Some(v147), verdade: Some(b147) },
a::Texto { fonte: "{__dialog.kind}", texto: t148, valor: Some(v148), verdade: Some(b148) },
a::Texto { fonte: "{__dialog.label}", texto: t149, valor: Some(v149), verdade: Some(b149) },
a::Texto { fonte: "{__dialog.max|100}", texto: t150, valor: Some(v150), verdade: Some(b150) },
a::Texto { fonte: "{__dialog.min|0}", texto: t151, valor: Some(v151), verdade: Some(b151) },
a::Texto { fonte: "{__dialog.pct}", texto: t152, valor: Some(v152), verdade: Some(b152) },
a::Texto { fonte: "{__dialog.placeholder}", texto: t153, valor: Some(v153), verdade: Some(b153) },
a::Texto { fonte: "{__dialog.size|16}", texto: t154, valor: Some(v154), verdade: Some(b154) },
a::Texto { fonte: "{__dialog.size|220}", texto: t155, valor: Some(v155), verdade: Some(b155) },
a::Texto { fonte: "{__dialog.step|1}", texto: t156, valor: Some(v156), verdade: Some(b156) },
a::Texto { fonte: "{__dialog.value}", texto: t157, valor: Some(v157), verdade: Some(b157) },
a::Texto { fonte: "{accept}", texto: t158, valor: Some(v158), verdade: Some(b158) },
a::Texto { fonte: "{action_class}", texto: t159, valor: Some(v159), verdade: Some(b159) },
a::Texto { fonte: "{actions_class}", texto: t160, valor: Some(v160), verdade: Some(b160) },
a::Texto { fonte: "{action|}", texto: t161, valor: Some(v161), verdade: Some(b161) },
a::Texto { fonte: "{action}", texto: t162, valor: Some(v162), verdade: Some(b162) },
a::Texto { fonte: "{active_bold|true}", texto: t163, valor: Some(v163), verdade: Some(b163) },
a::Texto { fonte: "{active}", texto: t164, valor: Some(v164), verdade: Some(b164) },
a::Texto { fonte: "{align_y|center}", texto: t165, valor: Some(v165), verdade: Some(b165) },
a::Texto { fonte: "{anchor|top-right}", texto: t166, valor: Some(v166), verdade: Some(b166) },
a::Texto { fonte: "{audio_lang}", texto: t167, valor: Some(v167), verdade: Some(b167) },
a::Texto { fonte: "{autoplay}", texto: t168, valor: Some(v168), verdade: Some(b168) },
a::Texto { fonte: "{back_label}", texto: t169, valor: Some(v169), verdade: Some(b169) },
a::Texto { fonte: "{background}", texto: t170, valor: Some(v170), verdade: Some(b170) },
a::Texto { fonte: "{badge_bg}", texto: t171, valor: Some(v171), verdade: Some(b171) },
a::Texto { fonte: "{badge_fg}", texto: t172, valor: Some(v172), verdade: Some(b172) },
a::Texto { fonte: "{badge_size|13}", texto: t173, valor: Some(v173), verdade: Some(b173) },
a::Texto { fonte: "{badge_text|Badge}", texto: t174, valor: Some(v174), verdade: Some(b174) },
a::Texto { fonte: "{bg}", texto: t175, valor: Some(v175), verdade: Some(b175) },
a::Texto { fonte: "{body_class}", texto: t176, valor: Some(v176), verdade: Some(b176) },
a::Texto { fonte: "{button_class}", texto: t177, valor: Some(v177), verdade: Some(b177) },
a::Texto { fonte: "{cancel_label}", texto: t178, valor: Some(v178), verdade: Some(b178) },
a::Texto { fonte: "{class}", texto: t179, valor: Some(v179), verdade: Some(b179) },
a::Texto { fonte: "{cmd.hint|}", texto: t180, valor: Some(v180), verdade: Some(b180) },
a::Texto { fonte: "{cmd.hint}", texto: t181, valor: Some(v181), verdade: Some(b181) },
a::Texto { fonte: "{cmd.label}", texto: t182, valor: Some(v182), verdade: Some(b182) },
a::Texto { fonte: "{cmd.label} {cmd.hint|} {cmd.keywords|}", texto: t183, valor: None, verdade: None },
a::Texto { fonte: "{cmd.shortcut|}", texto: t184, valor: Some(v184), verdade: Some(b184) },
a::Texto { fonte: "{cmd.shortcut}", texto: t185, valor: Some(v185), verdade: Some(b185) },
a::Texto { fonte: "{color|#45475A}", texto: t186, valor: Some(v186), verdade: Some(b186) },
a::Texto { fonte: "{content_class}", texto: t187, valor: Some(v187), verdade: Some(b187) },
a::Texto { fonte: "{corner|se}", texto: t188, valor: Some(v188), verdade: Some(b188) },
a::Texto { fonte: "{dec_text|−}", texto: t189, valor: Some(v189), verdade: Some(b189) },
a::Texto { fonte: "{dec_text|▾}", texto: t190, valor: Some(v190), verdade: Some(b190) },
a::Texto { fonte: "{description|}", texto: t191, valor: Some(v191), verdade: Some(b191) },
a::Texto { fonte: "{description}", texto: t192, valor: Some(v192), verdade: Some(b192) },
a::Texto { fonte: "{destructive}", texto: t193, valor: Some(v193), verdade: Some(b193) },
a::Texto { fonte: "{disabled|false}", texto: t194, valor: Some(v194), verdade: Some(b194) },
a::Texto { fonte: "{divider|true}", texto: t195, valor: Some(v195), verdade: Some(b195) },
a::Texto { fonte: "{duration(@filme.position)}", texto: t196, valor: Some(v196), verdade: Some(b196) },
a::Texto { fonte: "{duration(@filme.position)} / {duration(@filme.duration)}", texto: t197, valor: None, verdade: None },
a::Texto { fonte: "{duration(@sob)}", texto: t198, valor: Some(v198), verdade: Some(b198) },
a::Texto { fonte: "{duration|180}", texto: t199, valor: Some(v199), verdade: Some(b199) },
a::Texto { fonte: "{error|}", texto: t200, valor: Some(v200), verdade: Some(b200) },
a::Texto { fonte: "{error}", texto: t201, valor: Some(v201), verdade: Some(b201) },
a::Texto { fonte: "{fam}", texto: t202, valor: Some(v202), verdade: Some(b202) },
a::Texto { fonte: "{fg}", texto: t203, valor: Some(v203), verdade: Some(b203) },
a::Texto { fonte: "{field_class}", texto: t204, valor: Some(v204), verdade: Some(b204) },
a::Texto { fonte: "{filme.buffered}", texto: t205, valor: Some(v205), verdade: Some(b205) },
a::Texto { fonte: "{filme.duration}", texto: t206, valor: Some(v206), verdade: Some(b206) },
a::Texto { fonte: "{filme.position}", texto: t207, valor: Some(v207), verdade: Some(b207) },
a::Texto { fonte: "{filter}", texto: t208, valor: Some(v208), verdade: Some(b208) },
a::Texto { fonte: "{finish_label}", texto: t209, valor: Some(v209), verdade: Some(b209) },
a::Texto { fonte: "{fit}", texto: t210, valor: Some(v210), verdade: Some(b210) },
a::Texto { fonte: "{flat|false}", texto: t211, valor: Some(v211), verdade: Some(b211) },
a::Texto { fonte: "{footer_class}", texto: t212, valor: Some(v212), verdade: Some(b212) },
a::Texto { fonte: "{form_control}", texto: t213, valor: Some(v213), verdade: Some(b213) },
a::Texto { fonte: "{gestures}", texto: t214, valor: Some(v214), verdade: Some(b214) },
a::Texto { fonte: "{glyph_class}", texto: t215, valor: Some(v215), verdade: Some(b215) },
a::Texto { fonte: "{glyph_size|11}", texto: t216, valor: Some(v216), verdade: Some(b216) },
a::Texto { fonte: "{glyph_size|15}", texto: t217, valor: Some(v217), verdade: Some(b217) },
a::Texto { fonte: "{head_padding|9 12}", texto: t218, valor: Some(v218), verdade: Some(b218) },
a::Texto { fonte: "{header_class}", texto: t219, valor: Some(v219), verdade: Some(b219) },
a::Texto { fonte: "{header|true}", texto: t220, valor: Some(v220), verdade: Some(b220) },
a::Texto { fonte: "{height|16}", texto: t221, valor: Some(v221), verdade: Some(b221) },
a::Texto { fonte: "{height|220}", texto: t222, valor: Some(v222), verdade: Some(b222) },
a::Texto { fonte: "{height|240}", texto: t223, valor: Some(v223), verdade: Some(b223) },
a::Texto { fonte: "{height|fill}", texto: t224, valor: Some(v224), verdade: Some(b224) },
a::Texto { fonte: "{height}", texto: t225, valor: Some(v225), verdade: Some(b225) },
a::Texto { fonte: "{hide_after}", texto: t226, valor: Some(v226), verdade: Some(b226) },
a::Texto { fonte: "{icon_color}", texto: t227, valor: Some(v227), verdade: Some(b227) },
a::Texto { fonte: "{icon_size|16}", texto: t228, valor: Some(v228), verdade: Some(b228) },
a::Texto { fonte: "{icon_src}", texto: t229, valor: Some(v229), verdade: Some(b229) },
a::Texto { fonte: "{icon|}", texto: t230, valor: Some(v230), verdade: Some(b230) },
a::Texto { fonte: "{icon|●}", texto: t231, valor: Some(v231), verdade: Some(b231) },
a::Texto { fonte: "{icon}", texto: t232, valor: Some(v232), verdade: Some(b232) },
a::Texto { fonte: "{id}", texto: t233, valor: Some(v233), verdade: Some(b233) },
a::Texto { fonte: "{image_class}", texto: t234, valor: Some(v234), verdade: Some(b234) },
a::Texto { fonte: "{inc_text|+}", texto: t235, valor: Some(v235), verdade: Some(b235) },
a::Texto { fonte: "{inc_text|▴}", texto: t236, valor: Some(v236), verdade: Some(b236) },
a::Texto { fonte: "{initials|?}", texto: t237, valor: Some(v237), verdade: Some(b237) },
a::Texto { fonte: "{input_class}", texto: t238, valor: Some(v238), verdade: Some(b238) },
a::Texto { fonte: "{it.id}", texto: t239, valor: Some(v239), verdade: Some(b239) },
a::Texto { fonte: "{it.label}", texto: t240, valor: Some(v240), verdade: Some(b240) },
a::Texto { fonte: "{it.sub}", texto: t241, valor: Some(v241), verdade: Some(b241) },
a::Texto { fonte: "{items|__fonts}", texto: t242, valor: Some(v242), verdade: Some(b242) },
a::Texto { fonte: "{items}", texto: t243, valor: Some(v243), verdade: Some(b243) },
a::Texto { fonte: "{keep_awake}", texto: t244, valor: Some(v244), verdade: Some(b244) },
a::Texto { fonte: "{keys}", texto: t245, valor: Some(v245), verdade: Some(b245) },
a::Texto { fonte: "{label_class}", texto: t246, valor: Some(v246), verdade: Some(b246) },
a::Texto { fonte: "{label_position|top}", texto: t247, valor: Some(v247), verdade: Some(b247) },
a::Texto { fonte: "{label_width|140}", texto: t248, valor: Some(v248), verdade: Some(b248) },
a::Texto { fonte: "{label|}{slot_aside|}", texto: t249, valor: None, verdade: None },
a::Texto { fonte: "{label}", texto: t250, valor: Some(v250), verdade: Some(b250) },
a::Texto { fonte: "{label} {caret|▾}", texto: t251, valor: None, verdade: None },
a::Texto { fonte: "{layout|column}", texto: t252, valor: Some(v252), verdade: Some(b252) },
a::Texto { fonte: "{layout|horizontal}", texto: t253, valor: Some(v253), verdade: Some(b253) },
a::Texto { fonte: "{layout|icon}", texto: t254, valor: Some(v254), verdade: Some(b254) },
a::Texto { fonte: "{layout|stacked}", texto: t255, valor: Some(v255), verdade: Some(b255) },
a::Texto { fonte: "{list_class}", texto: t256, valor: Some(v256), verdade: Some(b256) },
a::Texto { fonte: "{loop}", texto: t257, valor: Some(v257), verdade: Some(b257) },
a::Texto { fonte: "{max_height|320}", texto: t258, valor: Some(v258), verdade: Some(b258) },
a::Texto { fonte: "{max_render_height}", texto: t259, valor: Some(v259), verdade: Some(b259) },
a::Texto { fonte: "{message}", texto: t260, valor: Some(v260), verdade: Some(b260) },
a::Texto { fonte: "{mode|single}", texto: t261, valor: Some(v261), verdade: Some(b261) },
a::Texto { fonte: "{msg|}", texto: t262, valor: Some(v262), verdade: Some(b262) },
a::Texto { fonte: "{muted}", texto: t263, valor: Some(v263), verdade: Some(b263) },
a::Texto { fonte: "{name}", texto: t264, valor: Some(v264), verdade: Some(b264) },
a::Texto { fonte: "{network}", texto: t265, valor: Some(v265), verdade: Some(b265) },
a::Texto { fonte: "{next_label}", texto: t266, valor: Some(v266), verdade: Some(b266) },
a::Texto { fonte: "{on_cancel}", texto: t267, valor: Some(v267), verdade: Some(b267) },
a::Texto { fonte: "{on_click}", texto: t268, valor: Some(v268), verdade: Some(b268) },
a::Texto { fonte: "{on_close}", texto: t269, valor: Some(v269), verdade: Some(b269) },
a::Texto { fonte: "{on_ended}", texto: t270, valor: Some(v270), verdade: Some(b270) },
a::Texto { fonte: "{on_error}", texto: t271, valor: Some(v271), verdade: Some(b271) },
a::Texto { fonte: "{on_finish}", texto: t272, valor: Some(v272), verdade: Some(b272) },
a::Texto { fonte: "{on_ready}", texto: t273, valor: Some(v273), verdade: Some(b273) },
a::Texto { fonte: "{on_remove}", texto: t274, valor: Some(v274), verdade: Some(b274) },
a::Texto { fonte: "{on_tracks}", texto: t275, valor: Some(v275), verdade: Some(b275) },
a::Texto { fonte: "{open}", texto: t276, valor: Some(v276), verdade: Some(b276) },
a::Texto { fonte: "{opt.id}", texto: t277, valor: Some(v277), verdade: Some(b277) },
a::Texto { fonte: "{opt.label}", texto: t278, valor: Some(v278), verdade: Some(b278) },
a::Texto { fonte: "{option_class}", texto: t279, valor: Some(v279), verdade: Some(b279) },
a::Texto { fonte: "{options_class}", texto: t280, valor: Some(v280), verdade: Some(b280) },
a::Texto { fonte: "{order|}", texto: t281, valor: Some(v281), verdade: Some(b281) },
a::Texto { fonte: "{padding|0}", texto: t282, valor: Some(v282), verdade: Some(b282) },
a::Texto { fonte: "{padding|12}", texto: t283, valor: Some(v283), verdade: Some(b283) },
a::Texto { fonte: "{padding|16}", texto: t284, valor: Some(v284), verdade: Some(b284) },
a::Texto { fonte: "{padding|4 10}", texto: t285, valor: Some(v285), verdade: Some(b285) },
a::Texto { fonte: "{padding|6 8}", texto: t286, valor: Some(v286), verdade: Some(b286) },
a::Texto { fonte: "{padding|7 14}", texto: t287, valor: Some(v287), verdade: Some(b287) },
a::Texto { fonte: "{padding|8 12}", texto: t288, valor: Some(v288), verdade: Some(b288) },
a::Texto { fonte: "{padding|8 16}", texto: t289, valor: Some(v289), verdade: Some(b289) },
a::Texto { fonte: "{padding|8 2}", texto: t290, valor: Some(v290), verdade: Some(b290) },
a::Texto { fonte: "{page_spacing|12}", texto: t291, valor: Some(v291), verdade: Some(b291) },
a::Texto { fonte: "{par.label}", texto: t292, valor: Some(v292), verdade: Some(b292) },
a::Texto { fonte: "{par.value|}", texto: t293, valor: Some(v293), verdade: Some(b293) },
a::Texto { fonte: "{par.value}", texto: t294, valor: Some(v294), verdade: Some(b294) },
a::Texto { fonte: "{placeholder|Digite um comando…}", texto: t295, valor: Some(v295), verdade: Some(b295) },
a::Texto { fonte: "{placeholder}", texto: t296, valor: Some(v296), verdade: Some(b296) },
a::Texto { fonte: "{poster}", texto: t297, valor: Some(v297), verdade: Some(b297) },
a::Texto { fonte: "{prefix|}", texto: t298, valor: Some(v298), verdade: Some(b298) },
a::Texto { fonte: "{prefix}", texto: t299, valor: Some(v299), verdade: Some(b299) },
a::Texto { fonte: "{preview}", texto: t300, valor: Some(v300), verdade: Some(b300) },
a::Texto { fonte: "{radius|4}", texto: t301, valor: Some(v301), verdade: Some(b301) },
a::Texto { fonte: "{reject}", texto: t302, valor: Some(v302), verdade: Some(b302) },
a::Texto { fonte: "{required|false}", texto: t303, valor: Some(v303), verdade: Some(b303) },
a::Texto { fonte: "{row_class}", texto: t304, valor: Some(v304), verdade: Some(b304) },
a::Texto { fonte: "{rules|}", texto: t305, valor: Some(v305), verdade: Some(b305) },
a::Texto { fonte: "{selected}", texto: t306, valor: Some(v306), verdade: Some(b306) },
a::Texto { fonte: "{shape|box}", texto: t307, valor: Some(v307), verdade: Some(b307) },
a::Texto { fonte: "{show|true}", texto: t308, valor: Some(v308), verdade: Some(b308) },
a::Texto { fonte: "{size|10}", texto: t309, valor: Some(v309), verdade: Some(b309) },
a::Texto { fonte: "{size|12}", texto: t310, valor: Some(v310), verdade: Some(b310) },
a::Texto { fonte: "{size|13}", texto: t311, valor: Some(v311), verdade: Some(b311) },
a::Texto { fonte: "{size|14}", texto: t312, valor: Some(v312), verdade: Some(b312) },
a::Texto { fonte: "{size|15}", texto: t313, valor: Some(v313), verdade: Some(b313) },
a::Texto { fonte: "{size|240}", texto: t314, valor: Some(v314), verdade: Some(b314) },
a::Texto { fonte: "{size|40}", texto: t315, valor: Some(v315), verdade: Some(b315) },
a::Texto { fonte: "{slot_actions|false}", texto: t316, valor: Some(v316), verdade: Some(b316) },
a::Texto { fonte: "{slot_aside|false}", texto: t317, valor: Some(v317), verdade: Some(b317) },
a::Texto { fonte: "{slot_footer|false}", texto: t318, valor: Some(v318), verdade: Some(b318) },
a::Texto { fonte: "{slot_prefix|false}", texto: t319, valor: Some(v319), verdade: Some(b319) },
a::Texto { fonte: "{slot_suffix|false}", texto: t320, valor: Some(v320), verdade: Some(b320) },
a::Texto { fonte: "{spacing|10}", texto: t321, valor: Some(v321), verdade: Some(b321) },
a::Texto { fonte: "{spacing|12}", texto: t322, valor: Some(v322), verdade: Some(b322) },
a::Texto { fonte: "{spacing|14}", texto: t323, valor: Some(v323), verdade: Some(b323) },
a::Texto { fonte: "{spacing|16}", texto: t324, valor: Some(v324), verdade: Some(b324) },
a::Texto { fonte: "{spacing|2}", texto: t325, valor: Some(v325), verdade: Some(b325) },
a::Texto { fonte: "{spacing|4}", texto: t326, valor: Some(v326), verdade: Some(b326) },
a::Texto { fonte: "{spacing|6}", texto: t327, valor: Some(v327), verdade: Some(b327) },
a::Texto { fonte: "{spacing|8}", texto: t328, valor: Some(v328), verdade: Some(b328) },
a::Texto { fonte: "{speed}", texto: t329, valor: Some(v329), verdade: Some(b329) },
a::Texto { fonte: "{src}", texto: t330, valor: Some(v330), verdade: Some(b330) },
a::Texto { fonte: "{start}", texto: t331, valor: Some(v331), verdade: Some(b331) },
a::Texto { fonte: "{state}", texto: t332, valor: Some(v332), verdade: Some(b332) },
a::Texto { fonte: "{steps}", texto: t333, valor: Some(v333), verdade: Some(b333) },
a::Texto { fonte: "{subtitle_lang}", texto: t334, valor: Some(v334), verdade: Some(b334) },
a::Texto { fonte: "{subtitle_size|13}", texto: t335, valor: Some(v335), verdade: Some(b335) },
a::Texto { fonte: "{subtitle}", texto: t336, valor: Some(v336), verdade: Some(b336) },
a::Texto { fonte: "{sub}", texto: t337, valor: Some(v337), verdade: Some(b337) },
a::Texto { fonte: "{suffix|}", texto: t338, valor: Some(v338), verdade: Some(b338) },
a::Texto { fonte: "{suffix}", texto: t339, valor: Some(v339), verdade: Some(b339) },
a::Texto { fonte: "{t(\"glacier.player.audio\")}", texto: t340, valor: Some(v340), verdade: Some(b340) },
a::Texto { fonte: "{t(\"glacier.player.no_subtitles\")}", texto: t341, valor: Some(v341), verdade: Some(b341) },
a::Texto { fonte: "{t(\"glacier.player.pause\")}", texto: t342, valor: Some(v342), verdade: Some(b342) },
a::Texto { fonte: "{t(\"glacier.player.play\")}", texto: t343, valor: Some(v343), verdade: Some(b343) },
a::Texto { fonte: "{t(\"glacier.player.position\")}", texto: t344, valor: Some(v344), verdade: Some(b344) },
a::Texto { fonte: "{t(\"glacier.player.replay\")}", texto: t345, valor: Some(v345), verdade: Some(b345) },
a::Texto { fonte: "{t(\"glacier.player.retry\")}", texto: t346, valor: Some(v346), verdade: Some(b346) },
a::Texto { fonte: "{t(\"glacier.player.speed\")}", texto: t347, valor: Some(v347), verdade: Some(b347) },
a::Texto { fonte: "{t(\"glacier.player.subtitles\")}", texto: t348, valor: Some(v348), verdade: Some(b348) },
a::Texto { fonte: "{t(\"glacier.player.volume\")}", texto: t349, valor: Some(v349), verdade: Some(b349) },
a::Texto { fonte: "{tab.id}", texto: t350, valor: Some(v350), verdade: Some(b350) },
a::Texto { fonte: "{tab.label}", texto: t351, valor: Some(v351), verdade: Some(b351) },
a::Texto { fonte: "{tab_active_class}", texto: t352, valor: Some(v352), verdade: Some(b352) },
a::Texto { fonte: "{tab_class}", texto: t353, valor: Some(v353), verdade: Some(b353) },
a::Texto { fonte: "{tab_padding|7 14}", texto: t354, valor: Some(v354), verdade: Some(b354) },
a::Texto { fonte: "{text_size|12}", texto: t355, valor: Some(v355), verdade: Some(b355) },
a::Texto { fonte: "{text}", texto: t356, valor: Some(v356), verdade: Some(b356) },
a::Texto { fonte: "{title_class}", texto: t357, valor: Some(v357), verdade: Some(b357) },
a::Texto { fonte: "{title_size|13}", texto: t358, valor: Some(v358), verdade: Some(b358) },
a::Texto { fonte: "{title_size|16}", texto: t359, valor: Some(v359), verdade: Some(b359) },
a::Texto { fonte: "{titles}", texto: t360, valor: Some(v360), verdade: Some(b360) },
a::Texto { fonte: "{title}", texto: t361, valor: Some(v361), verdade: Some(b361) },
a::Texto { fonte: "{title}{slot_actions|}", texto: t362, valor: None, verdade: None },
a::Texto { fonte: "{title}{subtitle}", texto: t363, valor: None, verdade: None },
a::Texto { fonte: "{tooltip_delay}", texto: t364, valor: Some(v364), verdade: Some(b364) },
a::Texto { fonte: "{tooltip|}", texto: t365, valor: Some(v365), verdade: Some(b365) },
a::Texto { fonte: "{tooltip}", texto: t366, valor: Some(v366), verdade: Some(b366) },
a::Texto { fonte: "{tracks}", texto: t367, valor: Some(v367), verdade: Some(b367) },
a::Texto { fonte: "{valid}", texto: t368, valor: Some(v368), verdade: Some(b368) },
a::Texto { fonte: "{value}", texto: t369, valor: Some(v369), verdade: Some(b369) },
a::Texto { fonte: "{variant|info}", texto: t370, valor: Some(v370), verdade: Some(b370) },
a::Texto { fonte: "{variant|primary}", texto: t371, valor: Some(v371), verdade: Some(b371) },
a::Texto { fonte: "{virtualize|0}", texto: t372, valor: Some(v372), verdade: Some(b372) },
a::Texto { fonte: "{volume}", texto: t373, valor: Some(v373), verdade: Some(b373) },
a::Texto { fonte: "{width|72}", texto: t374, valor: Some(v374), verdade: Some(b374) },
a::Texto { fonte: "{width|fill}", texto: t375, valor: Some(v375), verdade: Some(b375) },
a::Texto { fonte: "{width}", texto: t376, valor: Some(v376), verdade: Some(b376) },
a::Texto { fonte: "{}", texto: t377, valor: Some(v377), verdade: Some(b377) },
];
}
gerado::TEXTOS
};

pub(crate) static FOLHAS: &[(&str, &str)] = &[
    ("inline-style::accordionitem#0", "\n    .accordion-head {\n      background: #8080801f;\n      color: #cdd6f4;\n      border_width: 0;\n      border_radius: 5;\n    }\n    .accordion-head:hover { background: #8080803d; }\n    .accordion-mark { color: #80868d; }\n    .accordion-sub  { color: #80868d; }\n  "),
    ("inline-style::alert#0", "\n                                        .alert { border_width: 1; border_radius: 8; }\n                                        .alert-info    { background: #89B4FA1a; border_color: #89B4FA73; }\n                                        .alert-success { background: #A6E3A11a; border_color: #A6E3A173; }\n                                        .alert-warning { background: #F9E2AF1a; border_color: #F9E2AF80; }\n                                        .alert-error   { background: #F38BA81a; border_color: #F38BA880; }\n                                        .alert-icon-info    { color: #89B4FA; }\n                                        .alert-icon-success { color: #A6E3A1; }\n                                        .alert-icon-warning { color: #F9E2AF; }\n                                        .alert-icon-error   { color: #F38BA8; }\n                                        .alert-description  { color: #80868d; }\n                                        .alert-close { background: #00000000; color: #80868d; border_width: 0; }\n                                        .alert-close:hover { color: #cdd6f4; }\n                                    "),
    ("inline-style::avatar#0", "\n                                        .avatar-fallback { background: #8080803d; }\n                                        .avatar-initials { color: #cdd6f4; }\n                                    "),
    ("inline-style::badge#0", "\n                                        .badge-pill { background: #89B4FA; }\n                                        .badge-text { color: #11111B; }\n                                    "),
    ("inline-style::buttonbox#0", "\n    .bbox-accept {\n      background: #89b4fa;\n      color: #11111b;\n      border_width: 0;\n      border_radius: 6;\n    }\n    .bbox-accept:hover { background: #a6c8ff; }\n    .bbox-reject {\n      background: #8080803d;\n      color: #cdd6f4;\n      border_width: 0;\n      border_radius: 6;\n    }\n    .bbox-reject:hover { background: #80808066; }\n    .bbox-destructive {\n      background: #f38ba8;\n      color: #11111b;\n      border_width: 0;\n      border_radius: 6;\n    }\n    .bbox-destructive:hover { background: #ff9fb8; }\n  "),
    ("inline-style::card#0", "\n                                        .card-surface {\n                                            background: #8080801f;\n                                            border_width: 1;\n                                            border_color: #80808040;\n                                            border_radius: 10;\n                                        }\n                                        .card-subtitle { color: #80868d; }\n                                    "),
    ("inline-style::chip#0", "\n                                        .chip-pill { background: #89B4FA33; }\n                                        .chip-label { color: #cdd6f4; }\n                                        .chip-close { background: #7f849c; }\n                                    "),
    ("inline-style::command#0", "\n                                        .command-item {\n                                            background: #00000000;\n                                            color: #cdd6f4;\n                                            border_width: 0;\n                                            border_radius: 6;\n                                        }\n                                        .command-item:hover { background: #8080802e; }\n                                        .command-hint { color: #80868d; }\n                                    "),
    ("inline-style::commandlink#0", "\n                                        .commandlink-title { color: #cdd6f4; }\n                                        .commandlink-desc { color: #7f849c; }\n                                        .commandlink-arrow { color: #7f849c; }\n                                    "),
    ("inline-style::descriptionlist#0", "\n                                        .dl-label { color: #80868d; }\n                                    "),
    ("inline-style::drawer#0", "\n                                        .drawer-panel { border_color: #8080803D; }\n                                    "),
    ("inline-style::field#0", "\n                                        .field-label { size: 13; }\n                                        .field-required { color: #F38BA8; }\n                                        .field-description { size: 12; color: #80868d; }\n                                        .field-error { size: 12; color: #F38BA8; }\n                                    "),
    ("inline-style::fontselect#0", "\n                                        .fontselect-item {\n                                            background: #00000000;\n                                            color: #cdd6f4;\n                                            border_width: 0;\n                                            border_radius: 5;\n                                        }\n                                        .fontselect-item:hover { background: #8080803d; }\n                                        .fontselect-item-sel { background: #8080805c; }\n                                        .fontselect-preview { color: #a6adc8; }\n                                    "),
    ("inline-style::frame#0", "\n                                        .frame-box {\n                                            border_width: 1;\n                                            border_color: #80808059;\n                                            border_radius: 6;\n                                        }\n                                        .frame-filled {\n                                            background: #8080801f;\n                                            border_radius: 6;\n                                        }\n                                    "),
    ("inline-style::groupbox#0", "\n                                        .groupbox-frame {\n                                            border_width: 1;\n                                            border_color: #80808059;\n                                            border_radius: 6;\n                                        }\n                                        .groupbox-title { color: #80868d; }\n                                    "),
    ("inline-style::inputgroup#0", "\n                                        .inputgroup {\n                                            border_width: 1;\n                                            border_color: #80808059;\n                                            border_radius: 6;\n                                        }\n                                        .inputgroup-addon { color: #80868d; size: 13; }\n                                        inputgroup textinput,\n                                        inputgroup maskedinput,\n                                        inputgroup comboedit,\n                                        InputGroup textinput,\n                                        InputGroup maskedinput,\n                                        InputGroup comboedit {\n                                            background: #00000000;\n                                            border_width: 0;\n                                        }\n                                    "),
    ("inline-style::kbd#0", "\n                                        .kbd-cap {\n                                            background: #8080801f;\n                                            border_width: 1;\n                                            border_color: #80808059;\n                                            border_radius: 4;\n                                        }\n                                        .kbd-text { font_family: monospace; }\n                                    "),
    ("inline-style::listview#0", "\n                                        .listview-item {\n                                            background: #00000000;\n                                            color: #cdd6f4;\n                                            border_width: 0;\n                                            border_radius: 5;\n                                        }\n                                        .listview-item:hover { background: #8080803d; }\n                                        .listview-item-sel {\n                                            background: #8080805c;\n                                            color: #cdd6f4;\n                                        }\n                                        .listview-sub { color: #80868d; }\n                                    "),
    ("inline-style::notificationdot#0", "\n                                        .notification-dot { background: #F38BA8; }\n                                    "),
    ("inline-style::sizegrip#0", "\n                                        .sizegrip { padding: 2; }\n                                        .sizegrip-marca { color: var(--sizegrip-cor, #6C7086); }\n                                    "),
    ("inline-style::skeleton#0", "\n                                        .skeleton-placeholder { background: #8080802f; }\n                                    "),
    ("inline-style::spinbox#0", "\n                                        .spinbox-step {\n                                            background: #8080801f;\n                                            color: #80868d;\n                                            border_width: 0;\n                                            border_radius: 3;\n                                        }\n                                        .spinbox-step:hover  { background: #8080803d; }\n                                        .spinbox-step:active { background: #80808066; }\n                                    "),
    ("inline-style::splashscreen#0", "\n                                        .splash-panel { background: #1e1e2e; }\n                                    "),
    ("inline-style::statusbar#0", "\n                                        .statusbar { background: #8080801f; }\n                                        .statusbar-message { color: #80868d; }\n                                    "),
    ("inline-style::tabbar#0", "\n                                        .tab {\n                                            background: #00000000;\n                                            color: #80868d;\n                                            border_width: 0;\n                                            border_radius: 6;\n                                        }\n                                        .tab:hover { background: #8080803d; }\n                                        .tab-active {\n                                            background: #8080803d;\n                                            color: #cdd6f4;\n                                        }\n                                    "),
    ("inline-style::toolbar#0", "\n                                        .toolbar { background: #8080801f; }\n                                    "),
    ("inline-style::toolboxitem#0", "\n    .accordion-head {\n      background: #8080801f;\n      color: #cdd6f4;\n      border_width: 0;\n      border_radius: 5;\n    }\n    .accordion-head:hover { background: #8080803d; }\n    .accordion-mark { color: #80868d; }\n    .accordion-sub  { color: #80868d; }\n  "),
    ("inline-style::toolbutton#0", "\n                                        .toolbutton {\n                                            background: #00000000;\n                                            border_width: 0;\n                                            border_radius: 5;\n                                        }\n                                        .toolbutton:hover  { background: #8080803d; }\n                                        .toolbutton:active { background: #80808066; }\n                                        /* O default da cor mora AQUI, não num `{icon_color|…}`\n                                           inline: um default inline resolve sempre, e um valor\n                                           inline vence toda classe — inclusive a que o app\n                                           injetou por `icon_class`. Com a prop vazia caindo na\n                                           classe (ver `resolve` em `eval.rs`), a escada fica\n                                           prop > classe injetada > default da lib, e vale igual\n                                           para o glifo de texto e para o `<Svg>`. */\n                                        .toolbutton-icon   { color: #80868d; }\n                                        .toolbutton-label  { color: #80868d; }\n                                    "),
    ("inline-style::videoplayer#0", "\n      .player { container: true; }\n      .player-title { size: 15; color: var(--player-text, #FFFFFF); }\n      .player-top { padding: 10 14; spacing: 10; background: var(--player-surface, #000000A6); cursor: default; }\n      .player-bar { padding: 4 10 8 10; spacing: 2; background: var(--player-surface, #000000A6); cursor: default; }\n      .player-row { spacing: 2; }\n      .player-button { background: #00000000; color: var(--player-text, #FFFFFF); border_width: 0; border_radius: var(--player-radius, 6); padding: 7; }\n      .player-button:hover { background: var(--player-hover, #FFFFFF2E); }\n      .player-icon { color: var(--player-text, #FFFFFF); width: 20; height: 20; }\n      .player-time { padding: 0 8; }\n      .player-clock { size: 13; color: var(--player-text, #FFFFFF); }\n      .player-volume { width: 84; }\n      .player-rail { height: 4; border_radius: 2; background: var(--player-rail, #FFFFFF40); }\n      .player-buffered { height: 4; border_radius: 2; background: var(--player-buffered, #FFFFFF59); }\n      .player-played { height: 4; border_radius: 2; background: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-thumb { width: 12; height: 12; border_radius: 6; background: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-tip { padding: 3 7; border_radius: 4; background: var(--player-tip, #000000D9); }\n      .player-tip-text { size: 12; color: var(--player-text, #FFFFFF); }\n      .player-menu { width: 200; padding: 6; spacing: 2; border_radius: var(--player-radius, 6); background: var(--player-menu, #1E1E22F2); }\n      .player-menu-title { padding: 4 8; }\n      .player-menu-name { size: 12; color: var(--player-muted, #FFFFFF99); }\n      .player-item { width: fill; size: 13; padding: 6 8; border_width: 0; border_radius: 4; background: #00000000; color: var(--player-text, #FFFFFF); }\n      .player-item:hover { background: var(--player-hover, #FFFFFF2E); }\n      .player-item--on { color: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-big { background: var(--player-surface, #000000A6); border_width: 0; border_radius: 36; padding: 18; }\n      .player-big:hover { background: var(--player-menu, #1E1E22F2); }\n      .player-big-icon { color: var(--player-text, #FFFFFF); width: 36; height: 36; }\n      .player-wait { color: var(--player-text, #FFFFFF); width: 44; height: 44; }\n      .player-note { padding: 6 12; border_radius: 6; background: var(--player-tip, #000000D9); }\n      .player-note-text { size: 16; color: var(--player-text, #FFFFFF); }\n      .player-retry { size: 15; padding: 8 14; border_width: 0; border_radius: 6; background: var(--player-tip, #000000D9); color: var(--player-text, #FFFFFF); }\n      .player-notes { padding: 16; }\n      @container (min-width: 521) {\n        .player-narrow { display: none; }\n      }\n      @container (max-width: 520) {\n        .player-volume { display: none; }\n        .player-time { padding: 0 2; }\n        .player-clock { size: 12; }\n      }\n    "),
];
