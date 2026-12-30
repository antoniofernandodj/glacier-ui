//! Gerado de `src/builtins`; não edite. Ver `mod.rs`.

pub(crate) static TEXTOS: &[crate::aot::Texto] = {
#[allow(warnings, clippy::all)]
mod gerado {
use crate::aot::{self as a, C, Op, V};
fn t0(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".faixas");  }
fn t1(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".filme");  }
fn t2(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".menu_ajustes");  }
fn t3(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".menu_audio");  }
fn t4(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".menu_legenda");  }
fn t5(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".menu_velocidade");  }
fn t6(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".parado");  }
fn t7(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".sob");  }
fn t8(c: &C<'_>, o: &mut String) { o.push_str("__estado."); a::poe(c, "__inst", o); o.push_str(".soltando");  }
fn t9(c: &C<'_>, o: &mut String) { o.push_str("accordion-body "); a::poe(c, "body_class", o);  }
fn t10(c: &C<'_>, o: &mut String) { o.push_str("accordion-head "); a::poe(c, "head_class", o);  }
fn t11(c: &C<'_>, o: &mut String) { o.push_str("accordion-mark "); a::poe(c, "mark_class", o);  }
fn t12(c: &C<'_>, o: &mut String) { o.push_str("accordion-sub "); a::poe(c, "sub_class", o);  }
fn t13(c: &C<'_>, o: &mut String) { o.push_str("alert alert-"); a::poe_ou(c, "variant", "info", o);  }
fn t14(c: &C<'_>, o: &mut String) { o.push_str("alert-description "); a::poe(c, "description_class", o);  }
fn t15(c: &C<'_>, o: &mut String) { o.push_str("alert-icon alert-icon-"); a::poe_ou(c, "variant", "info", o);  }
fn t16(c: &C<'_>, o: &mut String) { o.push_str("alert-title "); a::poe(c, "title_class", o);  }
fn t17(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_accept", o);  }
fn t18(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_action", o);  }
fn t19(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_click", o);  }
fn t20(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_close", o);  }
fn t21(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_destructive", o);  }
fn t22(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_reject", o);  }
fn t23(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_select", o); o.push_str(":"); a::poe(c, "cmd.id", o);  }
fn t24(c: &C<'_>, o: &mut String) { o.push_str("avatar-fallback "); a::poe(c, "fallback_class", o);  }
fn t25(c: &C<'_>, o: &mut String) { o.push_str("avatar-initials "); a::poe(c, "initials_class", o);  }
fn t26(c: &C<'_>, o: &mut String) { o.push_str("badge-text "); a::poe(c, "text_class", o);  }
fn t27(c: &C<'_>, o: &mut String) { o.push_str("bbox-accept "); a::poe(c, "accept_class", o);  }
fn t28(c: &C<'_>, o: &mut String) { o.push_str("bbox-destructive "); a::poe(c, "destructive_class", o);  }
fn t29(c: &C<'_>, o: &mut String) { o.push_str("bbox-reject "); a::poe(c, "reject_class", o);  }
fn t30(c: &C<'_>, o: &mut String) { o.push_str("card-subtitle "); a::poe(c, "subtitle_class", o);  }
fn t31(c: &C<'_>, o: &mut String) { o.push_str("chip-close "); a::poe(c, "close_class", o);  }
fn t32(c: &C<'_>, o: &mut String) { o.push_str("chip-label "); a::poe(c, "label_class", o);  }
fn t33(c: &C<'_>, o: &mut String) { o.push_str("command-hint "); a::poe(c, "hint_class", o);  }
fn t34(c: &C<'_>, o: &mut String) { o.push_str("command-item "); a::poe(c, "item_class", o);  }
fn t35(c: &C<'_>, o: &mut String) { o.push_str("commandlink-desc "); a::poe(c, "desc_class", o);  }
fn t36(c: &C<'_>, o: &mut String) { o.push_str("commandlink-title "); a::poe(c, "title_class", o);  }
fn t37(c: &C<'_>, o: &mut String) { o.push_str("dec:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t38(c: &C<'_>, o: &mut String) { o.push_str("dl-label "); a::poe(c, "label_class", o);  }
fn t39(c: &C<'_>, o: &mut String) { o.push_str("dl-value "); a::poe(c, "value_class", o);  }
fn t40(c: &C<'_>, o: &mut String) { o.push_str("drawer-panel "); a::poe(c, "panel_class", o);  }
fn t41(c: &C<'_>, o: &mut String) { o.push_str("edit:"); a::poe(c, "value", o);  }
fn t42(c: &C<'_>, o: &mut String) { o.push_str("edit:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t43(c: &C<'_>, o: &mut String) { o.push_str("field-description "); a::poe(c, "description_class", o);  }
fn t44(c: &C<'_>, o: &mut String) { o.push_str("field-error "); a::poe(c, "error_class", o);  }
fn t45(c: &C<'_>, o: &mut String) { o.push_str("field-label "); a::poe(c, "label_class", o);  }
fn t46(c: &C<'_>, o: &mut String) { o.push_str("fontselect-item fontselect-item-sel "); a::poe(c, "item_class", o); o.push_str(" "); a::poe(c, "selected_class", o);  }
fn t47(c: &C<'_>, o: &mut String) { o.push_str("fontselect-item "); a::poe(c, "item_class", o);  }
fn t48(c: &C<'_>, o: &mut String) { o.push_str("frame-box "); a::poe(c, "box_class", o);  }
fn t49(c: &C<'_>, o: &mut String) { o.push_str("frame-filled "); a::poe(c, "box_class", o);  }
fn t50(c: &C<'_>, o: &mut String) { o.push_str("groupbox-frame "); a::poe(c, "frame_class", o);  }
fn t51(c: &C<'_>, o: &mut String) { o.push_str("groupbox-title "); a::poe(c, "title_class", o);  }
fn t52(c: &C<'_>, o: &mut String) { o.push_str("inc:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t53(c: &C<'_>, o: &mut String) { o.push_str("inputgroup-addon "); a::poe(c, "addon_class", o);  }
fn t54(c: &C<'_>, o: &mut String) { o.push_str("kbd-text "); a::poe(c, "text_class", o);  }
fn t55(c: &C<'_>, o: &mut String) { o.push_str("liga:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|bold");  }
fn t56(c: &C<'_>, o: &mut String) { o.push_str("liga:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|override");  }
fn t57(c: &C<'_>, o: &mut String) { o.push_str("listview-item listview-item-sel "); a::poe(c, "item_class", o); o.push_str(" "); a::poe(c, "selected_class", o);  }
fn t58(c: &C<'_>, o: &mut String) { o.push_str("listview-item "); a::poe(c, "item_class", o);  }
fn t59(c: &C<'_>, o: &mut String) { o.push_str("listview-sub "); a::poe(c, "sub_class", o);  }
fn t60(c: &C<'_>, o: &mut String) { o.push_str("notification-dot "); a::poe(c, "dot_class", o);  }
fn t61(c: &C<'_>, o: &mut String) { o.push_str("only:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "id", o);  }
fn t62(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe_ou(c, "mode", "single", o); o.push_str("|"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "it.id", o);  }
fn t63(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "fam", o);  }
fn t64(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "opt.id", o);  }
fn t65(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "tab.id", o);  }
fn t66(c: &C<'_>, o: &mut String) { o.push_str("player "); a::poe(c, "class", o);  }
fn t67(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("EUC-KR"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t68(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("Shift_JIS"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t69(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("auto"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t70(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("gb18030"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t71(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("windows-1250"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t72(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("windows-1251"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t73(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("windows-1252"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t74(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("windows-1253"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t75(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("windows-1254"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t76(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("windows-1255"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t77(c: &C<'_>, o: &mut String) { o.push_str("player-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "f.encoding")), &(a::txt("windows-1256"))) { a::txt("player-choice--on") } else { a::txt("") }).texto());  }
fn t78(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if (a::ler(c, "f.selected")).verdadeiro() { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t79(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(0.5f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t80(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(0.75f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t81(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(1.0f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t82(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(1.25f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t83(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(1.5f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t84(c: &C<'_>, o: &mut String) { o.push_str("player-item "); o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "filme.speed")), &(V::Num(2.0f64))) { a::txt("player-item--on") } else { a::txt("") }).texto());  }
fn t85(c: &C<'_>, o: &mut String) { o.push_str("player-item-text "); o.push_str(&(if (a::ler(c, "f.selected")).verdadeiro() { a::txt("player-item-text--on") } else { a::txt("") }).texto());  }
fn t86(c: &C<'_>, o: &mut String) { o.push_str("player-"); a::poe(c, "name", o);  }
fn t87(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|background|#000000");  }
fn t88(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|background|#00000000");  }
fn t89(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|background|#00000080");  }
fn t90(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|color|#7FD8FF");  }
fn t91(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|color|#8FE388");  }
fn t92(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|color|#BFBFBF");  }
fn t93(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|color|#FFB08A");  }
fn t94(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|color|#FFE55C");  }
fn t95(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|color|#FFFFFF");  }
fn t96(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|font|");  }
fn t97(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|font|mono");  }
fn t98(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|font|serif");  }
fn t99(c: &C<'_>, o: &mut String) { o.push_str("poe:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|font|"); a::poe(c, "nome", o);  }
fn t100(c: &C<'_>, o: &mut String) { o.push_str("sizegrip "); a::poe(c, "grip_class", o);  }
fn t101(c: &C<'_>, o: &mut String) { o.push_str("soma:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|outline|-0.5");  }
fn t102(c: &C<'_>, o: &mut String) { o.push_str("soma:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|outline|0.5");  }
fn t103(c: &C<'_>, o: &mut String) { o.push_str("soma:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|position|-5");  }
fn t104(c: &C<'_>, o: &mut String) { o.push_str("soma:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|position|5");  }
fn t105(c: &C<'_>, o: &mut String) { o.push_str("soma:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|size|-0.1");  }
fn t106(c: &C<'_>, o: &mut String) { o.push_str("soma:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o); o.push_str("|size|0.1");  }
fn t107(c: &C<'_>, o: &mut String) { o.push_str("spinbox-step "); a::poe(c, "step_class", o);  }
fn t108(c: &C<'_>, o: &mut String) { o.push_str("splash-panel "); a::poe(c, "panel_class", o);  }
fn t109(c: &C<'_>, o: &mut String) { o.push_str("stackview-page "); a::poe(c, "page_class", o);  }
fn t110(c: &C<'_>, o: &mut String) { o.push_str("statusbar "); a::poe(c, "bar_class", o);  }
fn t111(c: &C<'_>, o: &mut String) { o.push_str("statusbar-message "); a::poe(c, "message_class", o);  }
fn t112(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-choice "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("background")], &[])) { V::Nulo => a::txt("#00000000"), v => v }), &(a::txt("#000000"))) { a::txt("subtitlestyle-choice--on") } else { a::txt("") }).texto());  }
fn t113(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-choice "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("background")], &[])) { V::Nulo => a::txt("#00000000"), v => v }), &(a::txt("#00000000"))) { a::txt("subtitlestyle-choice--on") } else { a::txt("") }).texto());  }
fn t114(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-choice "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("background")], &[])) { V::Nulo => a::txt("#00000000"), v => v }), &(a::txt("#00000080"))) { a::txt("subtitlestyle-choice--on") } else { a::txt("") }).texto());  }
fn t115(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-choice "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("font")], &[])) { V::Nulo => a::txt(""), v => v }), &(a::txt(""))) { a::txt("subtitlestyle-choice--on") } else { a::txt("") }).texto());  }
fn t116(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-choice "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("font")], &[])) { V::Nulo => a::txt(""), v => v }), &(a::txt("mono"))) { a::txt("subtitlestyle-choice--on") } else { a::txt("") }).texto());  }
fn t117(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-choice "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("font")], &[])) { V::Nulo => a::txt(""), v => v }), &(a::txt("serif"))) { a::txt("subtitlestyle-choice--on") } else { a::txt("") }).texto());  }
fn t118(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-choice "); o.push_str(&(if a::cmp(Op::Igual, &(a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("font")], &[])), &(a::ler(c, "nome"))) { a::txt("subtitlestyle-choice--on") } else { a::txt("") }).texto());  }
fn t119(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-color "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("color")], &[])) { V::Nulo => a::txt("#FFFFFF"), v => v }), &(a::txt("#7FD8FF"))) { a::txt("subtitlestyle-color--on") } else { a::txt("") }).texto());  }
fn t120(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-color "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("color")], &[])) { V::Nulo => a::txt("#FFFFFF"), v => v }), &(a::txt("#8FE388"))) { a::txt("subtitlestyle-color--on") } else { a::txt("") }).texto());  }
fn t121(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-color "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("color")], &[])) { V::Nulo => a::txt("#FFFFFF"), v => v }), &(a::txt("#BFBFBF"))) { a::txt("subtitlestyle-color--on") } else { a::txt("") }).texto());  }
fn t122(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-color "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("color")], &[])) { V::Nulo => a::txt("#FFFFFF"), v => v }), &(a::txt("#FFB08A"))) { a::txt("subtitlestyle-color--on") } else { a::txt("") }).texto());  }
fn t123(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-color "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("color")], &[])) { V::Nulo => a::txt("#FFFFFF"), v => v }), &(a::txt("#FFE55C"))) { a::txt("subtitlestyle-color--on") } else { a::txt("") }).texto());  }
fn t124(c: &C<'_>, o: &mut String) { o.push_str("subtitlestyle-color "); o.push_str(&(if a::cmp(Op::Igual, &(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("color")], &[])) { V::Nulo => a::txt("#FFFFFF"), v => v }), &(a::txt("#FFFFFF"))) { a::txt("subtitlestyle-color--on") } else { a::txt("") }).texto());  }
fn t125(c: &C<'_>, o: &mut String) { o.push_str("tab tab-active "); a::poe(c, "tab_class", o); o.push_str(" "); a::poe(c, "tab_active_class", o);  }
fn t126(c: &C<'_>, o: &mut String) { o.push_str("tab "); a::poe(c, "tab_class", o);  }
fn t127(c: &C<'_>, o: &mut String) { o.push_str("tabs-page "); a::poe(c, "page_class", o);  }
fn t128(c: &C<'_>, o: &mut String) { o.push_str("toggle:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "id", o);  }
fn t129(c: &C<'_>, o: &mut String) { o.push_str("toolbar "); a::poe(c, "bar_class", o);  }
fn t130(c: &C<'_>, o: &mut String) { o.push_str("toolbutton-icon "); a::poe(c, "icon_class", o);  }
fn t131(c: &C<'_>, o: &mut String) { o.push_str("toolbutton-label "); a::poe(c, "label_class", o);  }
fn t132(c: &C<'_>, o: &mut String) { o.push_str("video:add_subtitle:"); a::poe(c, "name", o);  }
fn t133(c: &C<'_>, o: &mut String) { o.push_str("video:next_audio:"); a::poe(c, "name", o);  }
fn t134(c: &C<'_>, o: &mut String) { o.push_str("video:open_subtitle:"); a::poe(c, "name", o);  }
fn t135(c: &C<'_>, o: &mut String) { o.push_str("video:pause:"); a::poe(c, "name", o);  }
fn t136(c: &C<'_>, o: &mut String) { o.push_str("video:play:"); a::poe(c, "name", o);  }
fn t137(c: &C<'_>, o: &mut String) { o.push_str("video:seek:"); a::poe(c, "name", o);  }
fn t138(c: &C<'_>, o: &mut String) { o.push_str("video:select:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("audio")).texto()); o.push_str(":"); a::poe(c, "f.id", o);  }
fn t139(c: &C<'_>, o: &mut String) { o.push_str("video:select:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("subtitles")).texto());  }
fn t140(c: &C<'_>, o: &mut String) { o.push_str("video:select:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("subtitles")).texto()); o.push_str(":"); a::poe(c, "f.id", o);  }
fn t141(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-5.0f64)).texto());  }
fn t142(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-600.0f64)).texto());  }
fn t143(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-60.0f64)).texto());  }
fn t144(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(5.0f64)).texto());  }
fn t145(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(600.0f64)).texto());  }
fn t146(c: &C<'_>, o: &mut String) { o.push_str("video:skip:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(60.0f64)).texto());  }
fn t147(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(0.5f64)).texto());  }
fn t148(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(0.75f64)).texto());  }
fn t149(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.25f64)).texto());  }
fn t150(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.5f64)).texto());  }
fn t151(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.0f64)).texto());  }
fn t152(c: &C<'_>, o: &mut String) { o.push_str("video:speed:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(2.0f64)).texto());  }
fn t153(c: &C<'_>, o: &mut String) { o.push_str("video:speed_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-1.0f64)).texto());  }
fn t154(c: &C<'_>, o: &mut String) { o.push_str("video:speed_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.0f64)).texto());  }
fn t155(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_delay_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-0.1f64)).texto());  }
fn t156(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_delay_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-1.0f64)).texto());  }
fn t157(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_delay_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-5.0f64)).texto());  }
fn t158(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_delay_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(0.1f64)).texto());  }
fn t159(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_delay_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(1.0f64)).texto());  }
fn t160(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_delay_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(5.0f64)).texto());  }
fn t161(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("EUC-KR")).texto());  }
fn t162(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("Shift_JIS")).texto());  }
fn t163(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("auto")).texto());  }
fn t164(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("gb18030")).texto());  }
fn t165(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("windows-1250")).texto());  }
fn t166(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("windows-1251")).texto());  }
fn t167(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("windows-1252")).texto());  }
fn t168(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("windows-1253")).texto());  }
fn t169(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("windows-1254")).texto());  }
fn t170(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("windows-1255")).texto());  }
fn t171(c: &C<'_>, o: &mut String) { o.push_str("video:subtitle_encoding:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(a::txt("windows-1256")).texto());  }
fn t172(c: &C<'_>, o: &mut String) { o.push_str("video:toggle:"); a::poe(c, "name", o);  }
fn t173(c: &C<'_>, o: &mut String) { o.push_str("video:toggle_mute:"); a::poe(c, "name", o);  }
fn t174(c: &C<'_>, o: &mut String) { o.push_str("video:toggle_subtitles:"); a::poe(c, "name", o);  }
fn t175(c: &C<'_>, o: &mut String) { o.push_str("video:volume:"); a::poe(c, "name", o);  }
fn t176(c: &C<'_>, o: &mut String) { o.push_str("video:volume_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(-0.05f64)).texto());  }
fn t177(c: &C<'_>, o: &mut String) { o.push_str("video:volume_by:"); a::poe(c, "name", o); o.push_str(":"); o.push_str(&(V::Num(0.05f64)).texto());  }
fn t178(c: &C<'_>, o: &mut String) { o.push_str("window:resize:"); a::poe_ou(c, "corner", "se", o);  }
fn t179(c: &C<'_>, o: &mut String) { o.push_str("window:toggle_fullscreen:"); o.push_str(&({ let mut s = String::new(); s.push_str("player-"); a::junta(c, "name", &mut s); V::Texto(s) }).texto());  }
fn t180(c: &C<'_>, o: &mut String) { o.push_str("zera:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "on_change", o);  }
fn t181(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && ((a::ler(c, "title")).verdadeiro() || (a::ler(c, "slot_top")).verdadeiro())))).texto()); }
fn v181(c: &C<'_>) -> Option<V> { Some(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && ((a::ler(c, "title")).verdadeiro() || (a::ler(c, "slot_top")).verdadeiro())))) }
fn b181(c: &C<'_>) -> bool { (!((a::ler(c, "parado")).verdadeiro()) && ((a::ler(c, "title")).verdadeiro() || (a::ler(c, "slot_top")).verdadeiro())) }
fn t182(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("error")))))).texto()); }
fn v182(c: &C<'_>) -> Option<V> { Some(V::Bool((!((a::ler(c, "parado")).verdadeiro()) && a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("error")))))) }
fn b182(c: &C<'_>) -> bool { (!((a::ler(c, "parado")).verdadeiro()) && a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("error")))) }
fn t183(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::contido(&(a::txt("audio")), &(a::ler(c, "features"))) && a::cmp(Op::Maior, &(a::chama(c, "len", &[a::ler(c, "faixas.audio")], &[])), &(V::Num(1.0f64)))))).texto()); }
fn v183(c: &C<'_>) -> Option<V> { Some(V::Bool((a::contido(&(a::txt("audio")), &(a::ler(c, "features"))) && a::cmp(Op::Maior, &(a::chama(c, "len", &[a::ler(c, "faixas.audio")], &[])), &(V::Num(1.0f64)))))) }
fn b183(c: &C<'_>) -> bool { (a::contido(&(a::txt("audio")), &(a::ler(c, "features"))) && a::cmp(Op::Maior, &(a::chama(c, "len", &[a::ler(c, "faixas.audio")], &[])), &(V::Num(1.0f64)))) }
fn t184(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("fullscreen")), &(a::ler(c, "features"))))).texto()); }
fn v184(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("fullscreen")), &(a::ler(c, "features"))))) }
fn b184(c: &C<'_>) -> bool { a::contido(&(a::txt("fullscreen")), &(a::ler(c, "features"))) }
fn t185(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("play")), &(a::ler(c, "features"))))).texto()); }
fn v185(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("play")), &(a::ler(c, "features"))))) }
fn b185(c: &C<'_>) -> bool { a::contido(&(a::txt("play")), &(a::ler(c, "features"))) }
fn t186(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("settings")), &(a::ler(c, "features"))))).texto()); }
fn v186(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("settings")), &(a::ler(c, "features"))))) }
fn b186(c: &C<'_>) -> bool { a::contido(&(a::txt("settings")), &(a::ler(c, "features"))) }
fn t187(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("speed")), &(a::ler(c, "features"))))).texto()); }
fn v187(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("speed")), &(a::ler(c, "features"))))) }
fn b187(c: &C<'_>) -> bool { a::contido(&(a::txt("speed")), &(a::ler(c, "features"))) }
fn t188(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("subtitles")), &(a::ler(c, "features"))))).texto()); }
fn v188(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("subtitles")), &(a::ler(c, "features"))))) }
fn b188(c: &C<'_>) -> bool { a::contido(&(a::txt("subtitles")), &(a::ler(c, "features"))) }
fn t189(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("time")), &(a::ler(c, "features"))))).texto()); }
fn v189(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("time")), &(a::ler(c, "features"))))) }
fn b189(c: &C<'_>) -> bool { a::contido(&(a::txt("time")), &(a::ler(c, "features"))) }
fn t190(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::txt("volume")), &(a::ler(c, "features"))))).texto()); }
fn v190(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::txt("volume")), &(a::ler(c, "features"))))) }
fn b190(c: &C<'_>) -> bool { a::contido(&(a::txt("volume")), &(a::ler(c, "features"))) }
fn t191(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::txt("glacier:exit-fullscreen") } else { a::txt("glacier:fullscreen") }).texto()); }
fn v191(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::txt("glacier:exit-fullscreen") } else { a::txt("glacier:fullscreen") }) }
fn b191(c: &C<'_>) -> bool { (if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::txt("glacier:exit-fullscreen") } else { a::txt("glacier:fullscreen") }).verdadeiro() }
fn t192(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.exit_fullscreen")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.fullscreen")], &[]) }).texto()); }
fn v192(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.exit_fullscreen")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.fullscreen")], &[]) }) }
fn b192(c: &C<'_>) -> bool { (if (a::ler(c, "app.glacier_window_fullscreen")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.exit_fullscreen")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.fullscreen")], &[]) }).verdadeiro() }
fn t193(c: &C<'_>, o: &mut String) { a::poe(c, "app.glacier_window_fullscreen", o); }
fn v193(c: &C<'_>) -> Option<V> { a::lida(c, "app.glacier_window_fullscreen") }
fn b193(c: &C<'_>) -> bool { a::lida(c, "app.glacier_window_fullscreen").is_some_and(|v| v.verdadeiro()) }
fn t194(c: &C<'_>, o: &mut String) { o.push_str(&(if !(a::ler(c, "buffered")).vazio() { a::ler(c, "buffered") } else { a::ler(c, "filme.buffered") }).texto()); }
fn v194(c: &C<'_>) -> Option<V> { Some(if !(a::ler(c, "buffered")).vazio() { a::ler(c, "buffered") } else { a::ler(c, "filme.buffered") }) }
fn b194(c: &C<'_>) -> bool { (if !(a::ler(c, "buffered")).vazio() { a::ler(c, "buffered") } else { a::ler(c, "filme.buffered") }).verdadeiro() }
fn t195(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(((a::ler(c, "f.selected")).verdadeiro() && (a::ler(c, "f.encoding")).verdadeiro()))).texto()); }
fn v195(c: &C<'_>) -> Option<V> { Some(V::Bool(((a::ler(c, "f.selected")).verdadeiro() && (a::ler(c, "f.encoding")).verdadeiro()))) }
fn b195(c: &C<'_>) -> bool { ((a::ler(c, "f.selected")).verdadeiro() && (a::ler(c, "f.encoding")).verdadeiro()) }
fn t196(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "f.title")).verdadeiro() { { let mut s = String::new(); a::junta(c, "f.title", &mut s); s.push_str(" "); a::junta(c, "f.lang", &mut s); V::Texto(s) } } else { if (a::ler(c, "f.lang")).verdadeiro() { a::ler(c, "f.lang") } else { a::chama(c, "t", &[a::txt("glacier.player.track")], &[("n", a::ler(c, "f.id"))]) } }).texto()); }
fn v196(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "f.title")).verdadeiro() { { let mut s = String::new(); a::junta(c, "f.title", &mut s); s.push_str(" "); a::junta(c, "f.lang", &mut s); V::Texto(s) } } else { if (a::ler(c, "f.lang")).verdadeiro() { a::ler(c, "f.lang") } else { a::chama(c, "t", &[a::txt("glacier.player.track")], &[("n", a::ler(c, "f.id"))]) } }) }
fn b196(c: &C<'_>) -> bool { (if (a::ler(c, "f.title")).verdadeiro() { { let mut s = String::new(); a::junta(c, "f.title", &mut s); s.push_str(" "); a::junta(c, "f.lang", &mut s); V::Texto(s) } } else { if (a::ler(c, "f.lang")).verdadeiro() { a::ler(c, "f.lang") } else { a::chama(c, "t", &[a::txt("glacier.player.track")], &[("n", a::ler(c, "f.id"))]) } }).verdadeiro() }
fn t197(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Maior, &(a::ler(c, "filme.duration")), &(V::Num(0.0f64))))).texto()); }
fn v197(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Maior, &(a::ler(c, "filme.duration")), &(V::Num(0.0f64))))) }
fn b197(c: &C<'_>) -> bool { a::cmp(Op::Maior, &(a::ler(c, "filme.duration")), &(V::Num(0.0f64))) }
fn t198(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "filme.muted")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "filme.volume") }).texto()); }
fn v198(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "filme.muted")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "filme.volume") }) }
fn b198(c: &C<'_>) -> bool { (if (a::ler(c, "filme.muted")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "filme.volume") }).verdadeiro() }
fn t199(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.muted")], &[]) } else { a::chama(c, "percent", &[a::ler(c, "filme.volume")], &[]) }).texto()); }
fn v199(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.muted")], &[]) } else { a::chama(c, "percent", &[a::ler(c, "filme.volume")], &[]) }) }
fn b199(c: &C<'_>) -> bool { (if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.muted")], &[]) } else { a::chama(c, "percent", &[a::ler(c, "filme.volume")], &[]) }).verdadeiro() }
fn t200(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.unmute")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.mute")], &[]) }).texto()); }
fn v200(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.unmute")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.mute")], &[]) }) }
fn b200(c: &C<'_>) -> bool { (if (a::ler(c, "filme.muted")).verdadeiro() { a::chama(c, "t", &[a::txt("glacier.player.unmute")], &[]) } else { a::chama(c, "t", &[a::txt("glacier.player.mute")], &[]) }).verdadeiro() }
fn t201(c: &C<'_>, o: &mut String) { o.push_str(&(if ((a::ler(c, "filme.muted")).verdadeiro() || a::cmp(Op::Igual, &(a::ler(c, "filme.volume")), &(V::Num(0.0f64)))) { a::txt("glacier:muted") } else { a::txt("glacier:volume") }).texto()); }
fn v201(c: &C<'_>) -> Option<V> { Some(if ((a::ler(c, "filme.muted")).verdadeiro() || a::cmp(Op::Igual, &(a::ler(c, "filme.volume")), &(V::Num(0.0f64)))) { a::txt("glacier:muted") } else { a::txt("glacier:volume") }) }
fn b201(c: &C<'_>) -> bool { (if ((a::ler(c, "filme.muted")).verdadeiro() || a::cmp(Op::Igual, &(a::ler(c, "filme.volume")), &(V::Num(0.0f64)))) { a::txt("glacier:muted") } else { a::txt("glacier:volume") }).verdadeiro() }
fn t202(c: &C<'_>, o: &mut String) { a::poe(c, "filme.notice", o); }
fn v202(c: &C<'_>) -> Option<V> { a::lida(c, "filme.notice") }
fn b202(c: &C<'_>) -> bool { a::lida(c, "filme.notice").is_some_and(|v| v.verdadeiro()) }
fn t203(c: &C<'_>, o: &mut String) { a::poe(c, "filme.notice", o); o.push_str(" ");  }
fn t204(c: &C<'_>, o: &mut String) { a::poe(c, "filme.speed", o); o.push_str("×");  }
fn t205(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("ended"))))).texto()); }
fn v205(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("ended"))))) }
fn b205(c: &C<'_>) -> bool { a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("ended"))) }
fn t206(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("error"))))).texto()); }
fn v206(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("error"))))) }
fn b206(c: &C<'_>) -> bool { a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("error"))) }
fn t207(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("loading"))) || a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("buffering")))))).texto()); }
fn v207(c: &C<'_>) -> Option<V> { Some(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("loading"))) || a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("buffering")))))) }
fn b207(c: &C<'_>) -> bool { (a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("loading"))) || a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("buffering")))) }
fn t208(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("paused"))))).texto()); }
fn v208(c: &C<'_>) -> Option<V> { Some(V::Bool(a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("paused"))))) }
fn b208(c: &C<'_>) -> bool { a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("paused"))) }
fn t209(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("playing"))) && !((a::ler(c, "parado")).verdadeiro())))).texto()); }
fn v209(c: &C<'_>) -> Option<V> { Some(V::Bool((a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("playing"))) && !((a::ler(c, "parado")).verdadeiro())))) }
fn b209(c: &C<'_>) -> bool { (a::cmp(Op::Igual, &(a::ler(c, "filme.status")), &(a::txt("playing"))) && !((a::ler(c, "parado")).verdadeiro())) }
fn t210(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("buffering")]))))).texto()); }
fn v210(c: &C<'_>) -> Option<V> { Some(V::Bool(a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("buffering")]))))) }
fn b210(c: &C<'_>) -> bool { a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("buffering")]))) }
fn t211(c: &C<'_>, o: &mut String) { o.push_str(&(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { { let mut s = String::new(); a::junta(c, "filme.muted", &mut s); s.push_str(" "); a::junta(c, "filme.volume", &mut s); V::Texto(s) } } else { a::txt("") }).texto()); }
fn v211(c: &C<'_>) -> Option<V> { Some(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { { let mut s = String::new(); a::junta(c, "filme.muted", &mut s); s.push_str(" "); a::junta(c, "filme.volume", &mut s); V::Texto(s) } } else { a::txt("") }) }
fn b211(c: &C<'_>) -> bool { (if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { { let mut s = String::new(); a::junta(c, "filme.muted", &mut s); s.push_str(" "); a::junta(c, "filme.volume", &mut s); V::Texto(s) } } else { a::txt("") }).verdadeiro() }
fn t212(c: &C<'_>, o: &mut String) { o.push_str(&(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.speed") } else { a::txt("") }).texto()); }
fn v212(c: &C<'_>) -> Option<V> { Some(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.speed") } else { a::txt("") }) }
fn b212(c: &C<'_>) -> bool { (if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.speed") } else { a::txt("") }).verdadeiro() }
fn t213(c: &C<'_>, o: &mut String) { o.push_str(&(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.subtitle_delay") } else { a::txt("") }).texto()); }
fn v213(c: &C<'_>) -> Option<V> { Some(if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.subtitle_delay") } else { a::txt("") }) }
fn b213(c: &C<'_>) -> bool { (if a::contido(&(a::ler(c, "filme.status")), &(V::Lista(vec![a::txt("playing"), a::txt("paused")]))) { a::ler(c, "filme.subtitle_delay") } else { a::txt("") }).verdadeiro() }
fn t214(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool((a::cmp(Op::Diferente, &(a::ler(c, "filme.subtitle_delay")), &(V::Num(0.0f64))) || !(a::ler(c, "faixas.subtitles")).vazio()))).texto()); }
fn v214(c: &C<'_>) -> Option<V> { Some(V::Bool((a::cmp(Op::Diferente, &(a::ler(c, "filme.subtitle_delay")), &(V::Num(0.0f64))) || !(a::ler(c, "faixas.subtitles")).vazio()))) }
fn b214(c: &C<'_>) -> bool { (a::cmp(Op::Diferente, &(a::ler(c, "filme.subtitle_delay")), &(V::Num(0.0f64))) || !(a::ler(c, "faixas.subtitles")).vazio()) }
fn t215(c: &C<'_>, o: &mut String) { a::poe(c, "filme.subtitle_delay", o); o.push_str(" s");  }
fn t216(c: &C<'_>, o: &mut String) { a::poe(c, "fonts", o); }
fn v216(c: &C<'_>) -> Option<V> { a::lida(c, "fonts") }
fn b216(c: &C<'_>) -> bool { a::lida(c, "fonts").is_some_and(|v| v.verdadeiro()) }
fn t217(c: &C<'_>, o: &mut String) { o.push_str(&(V::Bool(((((((a::ler(c, "hold")).verdadeiro() || a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("playing")))) || (a::ler(c, "menu_velocidade")).verdadeiro()) || (a::ler(c, "menu_audio")).verdadeiro()) || (a::ler(c, "menu_legenda")).verdadeiro()) || (a::ler(c, "menu_ajustes")).verdadeiro()))).texto()); }
fn v217(c: &C<'_>) -> Option<V> { Some(V::Bool(((((((a::ler(c, "hold")).verdadeiro() || a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("playing")))) || (a::ler(c, "menu_velocidade")).verdadeiro()) || (a::ler(c, "menu_audio")).verdadeiro()) || (a::ler(c, "menu_legenda")).verdadeiro()) || (a::ler(c, "menu_ajustes")).verdadeiro()))) }
fn b217(c: &C<'_>) -> bool { ((((((a::ler(c, "hold")).verdadeiro() || a::cmp(Op::Diferente, &(a::ler(c, "filme.status")), &(a::txt("playing")))) || (a::ler(c, "menu_velocidade")).verdadeiro()) || (a::ler(c, "menu_audio")).verdadeiro()) || (a::ler(c, "menu_legenda")).verdadeiro()) || (a::ler(c, "menu_ajustes")).verdadeiro()) }
fn t218(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "menu_ajustes")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.settings")], &[]) }).texto()); }
fn v218(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "menu_ajustes")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.settings")], &[]) }) }
fn b218(c: &C<'_>) -> bool { (if (a::ler(c, "menu_ajustes")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.settings")], &[]) }).verdadeiro() }
fn t219(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "menu_audio")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.audio")], &[]) }).texto()); }
fn v219(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "menu_audio")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.audio")], &[]) }) }
fn b219(c: &C<'_>) -> bool { (if (a::ler(c, "menu_audio")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.audio")], &[]) }).verdadeiro() }
fn t220(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "menu_legenda")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[]) }).texto()); }
fn v220(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "menu_legenda")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[]) }) }
fn b220(c: &C<'_>) -> bool { (if (a::ler(c, "menu_legenda")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[]) }).verdadeiro() }
fn t221(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "menu_velocidade")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.speed")], &[]) }).texto()); }
fn v221(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "menu_velocidade")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.speed")], &[]) }) }
fn b221(c: &C<'_>) -> bool { (if (a::ler(c, "menu_velocidade")).verdadeiro() { a::txt("") } else { a::chama(c, "t", &[a::txt("glacier.player.speed")], &[]) }).verdadeiro() }
fn t222(c: &C<'_>, o: &mut String) { o.push_str(&(if (a::ler(c, "parado")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "subtitle_inset") }).texto()); }
fn v222(c: &C<'_>) -> Option<V> { Some(if (a::ler(c, "parado")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "subtitle_inset") }) }
fn b222(c: &C<'_>) -> bool { (if (a::ler(c, "parado")).verdadeiro() { V::Num(0.0f64) } else { a::ler(c, "subtitle_inset") }).verdadeiro() }
fn t223(c: &C<'_>, o: &mut String) { o.push_str(&(if a::cmp(Op::Igual, &(a::ler(c, "sample")), &(V::Bool(true))) { a::chama(c, "t", &[a::txt("glacier.player.style.sample")], &[]) } else { a::ler(c, "sample") }).texto()); }
fn v223(c: &C<'_>) -> Option<V> { Some(if a::cmp(Op::Igual, &(a::ler(c, "sample")), &(V::Bool(true))) { a::chama(c, "t", &[a::txt("glacier.player.style.sample")], &[]) } else { a::ler(c, "sample") }) }
fn b223(c: &C<'_>) -> bool { (if a::cmp(Op::Igual, &(a::ler(c, "sample")), &(V::Bool(true))) { a::chama(c, "t", &[a::txt("glacier.player.style.sample")], &[]) } else { a::ler(c, "sample") }).verdadeiro() }
fn t224(c: &C<'_>, o: &mut String) { a::poe(c, "sample", o); }
fn v224(c: &C<'_>) -> Option<V> { a::lida(c, "sample") }
fn b224(c: &C<'_>) -> bool { a::lida(c, "sample").is_some_and(|v| v.verdadeiro()) }
fn t225(c: &C<'_>, o: &mut String) { a::poe(c, "shortcuts", o); }
fn v225(c: &C<'_>) -> Option<V> { a::lida(c, "shortcuts") }
fn b225(c: &C<'_>) -> bool { a::lida(c, "shortcuts").is_some_and(|v| v.verdadeiro()) }
fn t226(c: &C<'_>, o: &mut String) { a::poe(c, "slot_controls", o); }
fn v226(c: &C<'_>) -> Option<V> { a::lida(c, "slot_controls") }
fn b226(c: &C<'_>) -> bool { a::lida(c, "slot_controls").is_some_and(|v| v.verdadeiro()) }
fn t227(c: &C<'_>, o: &mut String) { a::poe(c, "soltando", o); }
fn v227(c: &C<'_>) -> Option<V> { a::lida(c, "soltando") }
fn b227(c: &C<'_>) -> bool { a::lida(c, "soltando").is_some_and(|v| v.verdadeiro()) }
fn t228(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.decimals", "0", o); }
fn v228(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.decimals", "0") }
fn b228(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.decimals", "0").is_some_and(|v| v.verdadeiro()) }
fn t229(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.indeterminado", "Trabalhando…", o); }
fn v229(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.indeterminado", "Trabalhando…") }
fn b229(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.indeterminado", "Trabalhando…").is_some_and(|v| v.verdadeiro()) }
fn t230(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.kind", o); }
fn v230(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.kind") }
fn b230(c: &C<'_>) -> bool { a::lida(c, "__dialog.kind").is_some_and(|v| v.verdadeiro()) }
fn t231(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.label", o); }
fn v231(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.label") }
fn b231(c: &C<'_>) -> bool { a::lida(c, "__dialog.label").is_some_and(|v| v.verdadeiro()) }
fn t232(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.max", "100", o); }
fn v232(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.max", "100") }
fn b232(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.max", "100").is_some_and(|v| v.verdadeiro()) }
fn t233(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.min", "0", o); }
fn v233(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.min", "0") }
fn b233(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.min", "0").is_some_and(|v| v.verdadeiro()) }
fn t234(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.pct", o); }
fn v234(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.pct") }
fn b234(c: &C<'_>) -> bool { a::lida(c, "__dialog.pct").is_some_and(|v| v.verdadeiro()) }
fn t235(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.placeholder", o); }
fn v235(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.placeholder") }
fn b235(c: &C<'_>) -> bool { a::lida(c, "__dialog.placeholder").is_some_and(|v| v.verdadeiro()) }
fn t236(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.size", "16", o); }
fn v236(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.size", "16") }
fn b236(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.size", "16").is_some_and(|v| v.verdadeiro()) }
fn t237(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.size", "220", o); }
fn v237(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.size", "220") }
fn b237(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.size", "220").is_some_and(|v| v.verdadeiro()) }
fn t238(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.step", "1", o); }
fn v238(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.step", "1") }
fn b238(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.step", "1").is_some_and(|v| v.verdadeiro()) }
fn t239(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.value", o); }
fn v239(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.value") }
fn b239(c: &C<'_>) -> bool { a::lida(c, "__dialog.value").is_some_and(|v| v.verdadeiro()) }
fn t240(c: &C<'_>, o: &mut String) { a::poe(c, "accept", o); }
fn v240(c: &C<'_>) -> Option<V> { a::lida(c, "accept") }
fn b240(c: &C<'_>) -> bool { a::lida(c, "accept").is_some_and(|v| v.verdadeiro()) }
fn t241(c: &C<'_>, o: &mut String) { a::poe(c, "action_class", o); }
fn v241(c: &C<'_>) -> Option<V> { a::lida(c, "action_class") }
fn b241(c: &C<'_>) -> bool { a::lida(c, "action_class").is_some_and(|v| v.verdadeiro()) }
fn t242(c: &C<'_>, o: &mut String) { a::poe(c, "actions_class", o); }
fn v242(c: &C<'_>) -> Option<V> { a::lida(c, "actions_class") }
fn b242(c: &C<'_>) -> bool { a::lida(c, "actions_class").is_some_and(|v| v.verdadeiro()) }
fn t243(c: &C<'_>, o: &mut String) { a::poe_ou(c, "action", "", o); }
fn v243(c: &C<'_>) -> Option<V> { a::lida_ou(c, "action", "") }
fn b243(c: &C<'_>) -> bool { a::lida_ou(c, "action", "").is_some_and(|v| v.verdadeiro()) }
fn t244(c: &C<'_>, o: &mut String) { a::poe(c, "action", o); }
fn v244(c: &C<'_>) -> Option<V> { a::lida(c, "action") }
fn b244(c: &C<'_>) -> bool { a::lida(c, "action").is_some_and(|v| v.verdadeiro()) }
fn t245(c: &C<'_>, o: &mut String) { a::poe_ou(c, "active_bold", "true", o); }
fn v245(c: &C<'_>) -> Option<V> { a::lida_ou(c, "active_bold", "true") }
fn b245(c: &C<'_>) -> bool { a::lida_ou(c, "active_bold", "true").is_some_and(|v| v.verdadeiro()) }
fn t246(c: &C<'_>, o: &mut String) { a::poe(c, "active", o); }
fn v246(c: &C<'_>) -> Option<V> { a::lida(c, "active") }
fn b246(c: &C<'_>) -> bool { a::lida(c, "active").is_some_and(|v| v.verdadeiro()) }
fn t247(c: &C<'_>, o: &mut String) { a::poe_ou(c, "align_y", "center", o); }
fn v247(c: &C<'_>) -> Option<V> { a::lida_ou(c, "align_y", "center") }
fn b247(c: &C<'_>) -> bool { a::lida_ou(c, "align_y", "center").is_some_and(|v| v.verdadeiro()) }
fn t248(c: &C<'_>, o: &mut String) { a::poe_ou(c, "anchor", "top-right", o); }
fn v248(c: &C<'_>) -> Option<V> { a::lida_ou(c, "anchor", "top-right") }
fn b248(c: &C<'_>) -> bool { a::lida_ou(c, "anchor", "top-right").is_some_and(|v| v.verdadeiro()) }
fn t249(c: &C<'_>, o: &mut String) { a::poe(c, "audio_lang", o); }
fn v249(c: &C<'_>) -> Option<V> { a::lida(c, "audio_lang") }
fn b249(c: &C<'_>) -> bool { a::lida(c, "audio_lang").is_some_and(|v| v.verdadeiro()) }
fn t250(c: &C<'_>, o: &mut String) { a::poe(c, "autoplay", o); }
fn v250(c: &C<'_>) -> Option<V> { a::lida(c, "autoplay") }
fn b250(c: &C<'_>) -> bool { a::lida(c, "autoplay").is_some_and(|v| v.verdadeiro()) }
fn t251(c: &C<'_>, o: &mut String) { a::poe(c, "back_label", o); }
fn v251(c: &C<'_>) -> Option<V> { a::lida(c, "back_label") }
fn b251(c: &C<'_>) -> bool { a::lida(c, "back_label").is_some_and(|v| v.verdadeiro()) }
fn t252(c: &C<'_>, o: &mut String) { a::poe(c, "background", o); }
fn v252(c: &C<'_>) -> Option<V> { a::lida(c, "background") }
fn b252(c: &C<'_>) -> bool { a::lida(c, "background").is_some_and(|v| v.verdadeiro()) }
fn t253(c: &C<'_>, o: &mut String) { a::poe(c, "badge_bg", o); }
fn v253(c: &C<'_>) -> Option<V> { a::lida(c, "badge_bg") }
fn b253(c: &C<'_>) -> bool { a::lida(c, "badge_bg").is_some_and(|v| v.verdadeiro()) }
fn t254(c: &C<'_>, o: &mut String) { a::poe(c, "badge_fg", o); }
fn v254(c: &C<'_>) -> Option<V> { a::lida(c, "badge_fg") }
fn b254(c: &C<'_>) -> bool { a::lida(c, "badge_fg").is_some_and(|v| v.verdadeiro()) }
fn t255(c: &C<'_>, o: &mut String) { a::poe_ou(c, "badge_size", "13", o); }
fn v255(c: &C<'_>) -> Option<V> { a::lida_ou(c, "badge_size", "13") }
fn b255(c: &C<'_>) -> bool { a::lida_ou(c, "badge_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t256(c: &C<'_>, o: &mut String) { a::poe_ou(c, "badge_text", "Badge", o); }
fn v256(c: &C<'_>) -> Option<V> { a::lida_ou(c, "badge_text", "Badge") }
fn b256(c: &C<'_>) -> bool { a::lida_ou(c, "badge_text", "Badge").is_some_and(|v| v.verdadeiro()) }
fn t257(c: &C<'_>, o: &mut String) { a::poe(c, "bg", o); }
fn v257(c: &C<'_>) -> Option<V> { a::lida(c, "bg") }
fn b257(c: &C<'_>) -> bool { a::lida(c, "bg").is_some_and(|v| v.verdadeiro()) }
fn t258(c: &C<'_>, o: &mut String) { a::poe(c, "body_class", o); }
fn v258(c: &C<'_>) -> Option<V> { a::lida(c, "body_class") }
fn b258(c: &C<'_>) -> bool { a::lida(c, "body_class").is_some_and(|v| v.verdadeiro()) }
fn t259(c: &C<'_>, o: &mut String) { a::poe(c, "button_class", o); }
fn v259(c: &C<'_>) -> Option<V> { a::lida(c, "button_class") }
fn b259(c: &C<'_>) -> bool { a::lida(c, "button_class").is_some_and(|v| v.verdadeiro()) }
fn t260(c: &C<'_>, o: &mut String) { a::poe(c, "cancel_label", o); }
fn v260(c: &C<'_>) -> Option<V> { a::lida(c, "cancel_label") }
fn b260(c: &C<'_>) -> bool { a::lida(c, "cancel_label").is_some_and(|v| v.verdadeiro()) }
fn t261(c: &C<'_>, o: &mut String) { a::poe(c, "class", o); }
fn v261(c: &C<'_>) -> Option<V> { a::lida(c, "class") }
fn b261(c: &C<'_>) -> bool { a::lida(c, "class").is_some_and(|v| v.verdadeiro()) }
fn t262(c: &C<'_>, o: &mut String) { a::poe_ou(c, "cmd.hint", "", o); }
fn v262(c: &C<'_>) -> Option<V> { a::lida_ou(c, "cmd.hint", "") }
fn b262(c: &C<'_>) -> bool { a::lida_ou(c, "cmd.hint", "").is_some_and(|v| v.verdadeiro()) }
fn t263(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.hint", o); }
fn v263(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.hint") }
fn b263(c: &C<'_>) -> bool { a::lida(c, "cmd.hint").is_some_and(|v| v.verdadeiro()) }
fn t264(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.label", o); }
fn v264(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.label") }
fn b264(c: &C<'_>) -> bool { a::lida(c, "cmd.label").is_some_and(|v| v.verdadeiro()) }
fn t265(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.label", o); o.push_str(" "); a::poe_ou(c, "cmd.hint", "", o); o.push_str(" "); a::poe_ou(c, "cmd.keywords", "", o);  }
fn t266(c: &C<'_>, o: &mut String) { a::poe_ou(c, "cmd.shortcut", "", o); }
fn v266(c: &C<'_>) -> Option<V> { a::lida_ou(c, "cmd.shortcut", "") }
fn b266(c: &C<'_>) -> bool { a::lida_ou(c, "cmd.shortcut", "").is_some_and(|v| v.verdadeiro()) }
fn t267(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.shortcut", o); }
fn v267(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.shortcut") }
fn b267(c: &C<'_>) -> bool { a::lida(c, "cmd.shortcut").is_some_and(|v| v.verdadeiro()) }
fn t268(c: &C<'_>, o: &mut String) { a::poe_ou(c, "color", "#45475A", o); }
fn v268(c: &C<'_>) -> Option<V> { a::lida_ou(c, "color", "#45475A") }
fn b268(c: &C<'_>) -> bool { a::lida_ou(c, "color", "#45475A").is_some_and(|v| v.verdadeiro()) }
fn t269(c: &C<'_>, o: &mut String) { a::poe(c, "content_class", o); }
fn v269(c: &C<'_>) -> Option<V> { a::lida(c, "content_class") }
fn b269(c: &C<'_>) -> bool { a::lida(c, "content_class").is_some_and(|v| v.verdadeiro()) }
fn t270(c: &C<'_>, o: &mut String) { a::poe_ou(c, "corner", "se", o); }
fn v270(c: &C<'_>) -> Option<V> { a::lida_ou(c, "corner", "se") }
fn b270(c: &C<'_>) -> bool { a::lida_ou(c, "corner", "se").is_some_and(|v| v.verdadeiro()) }
fn t271(c: &C<'_>, o: &mut String) { a::poe_ou(c, "dec_text", "−", o); }
fn v271(c: &C<'_>) -> Option<V> { a::lida_ou(c, "dec_text", "−") }
fn b271(c: &C<'_>) -> bool { a::lida_ou(c, "dec_text", "−").is_some_and(|v| v.verdadeiro()) }
fn t272(c: &C<'_>, o: &mut String) { a::poe_ou(c, "dec_text", "▾", o); }
fn v272(c: &C<'_>) -> Option<V> { a::lida_ou(c, "dec_text", "▾") }
fn b272(c: &C<'_>) -> bool { a::lida_ou(c, "dec_text", "▾").is_some_and(|v| v.verdadeiro()) }
fn t273(c: &C<'_>, o: &mut String) { a::poe_ou(c, "description", "", o); }
fn v273(c: &C<'_>) -> Option<V> { a::lida_ou(c, "description", "") }
fn b273(c: &C<'_>) -> bool { a::lida_ou(c, "description", "").is_some_and(|v| v.verdadeiro()) }
fn t274(c: &C<'_>, o: &mut String) { a::poe(c, "description", o); }
fn v274(c: &C<'_>) -> Option<V> { a::lida(c, "description") }
fn b274(c: &C<'_>) -> bool { a::lida(c, "description").is_some_and(|v| v.verdadeiro()) }
fn t275(c: &C<'_>, o: &mut String) { a::poe(c, "destructive", o); }
fn v275(c: &C<'_>) -> Option<V> { a::lida(c, "destructive") }
fn b275(c: &C<'_>) -> bool { a::lida(c, "destructive").is_some_and(|v| v.verdadeiro()) }
fn t276(c: &C<'_>, o: &mut String) { a::poe_ou(c, "disabled", "false", o); }
fn v276(c: &C<'_>) -> Option<V> { a::lida_ou(c, "disabled", "false") }
fn b276(c: &C<'_>) -> bool { a::lida_ou(c, "disabled", "false").is_some_and(|v| v.verdadeiro()) }
fn t277(c: &C<'_>, o: &mut String) { a::poe_ou(c, "divider", "true", o); }
fn v277(c: &C<'_>) -> Option<V> { a::lida_ou(c, "divider", "true") }
fn b277(c: &C<'_>) -> bool { a::lida_ou(c, "divider", "true").is_some_and(|v| v.verdadeiro()) }
fn t278(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])).texto()); }
fn v278(c: &C<'_>) -> Option<V> { Some(a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])) }
fn b278(c: &C<'_>) -> bool { (a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])).verdadeiro() }
fn t279(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "duration", &[a::ler(c, "filme.position")], &[])).texto()); o.push_str(" / "); o.push_str(&(a::chama(c, "duration", &[a::ler(c, "filme.duration")], &[])).texto());  }
fn t280(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "duration", &[a::ler(c, "sob")], &[])).texto()); }
fn v280(c: &C<'_>) -> Option<V> { Some(a::chama(c, "duration", &[a::ler(c, "sob")], &[])) }
fn b280(c: &C<'_>) -> bool { (a::chama(c, "duration", &[a::ler(c, "sob")], &[])).verdadeiro() }
fn t281(c: &C<'_>, o: &mut String) { a::poe_ou(c, "duration", "180", o); }
fn v281(c: &C<'_>) -> Option<V> { a::lida_ou(c, "duration", "180") }
fn b281(c: &C<'_>) -> bool { a::lida_ou(c, "duration", "180").is_some_and(|v| v.verdadeiro()) }
fn t282(c: &C<'_>, o: &mut String) { a::poe_ou(c, "error", "", o); }
fn v282(c: &C<'_>) -> Option<V> { a::lida_ou(c, "error", "") }
fn b282(c: &C<'_>) -> bool { a::lida_ou(c, "error", "").is_some_and(|v| v.verdadeiro()) }
fn t283(c: &C<'_>, o: &mut String) { a::poe(c, "error", o); }
fn v283(c: &C<'_>) -> Option<V> { a::lida(c, "error") }
fn b283(c: &C<'_>) -> bool { a::lida(c, "error").is_some_and(|v| v.verdadeiro()) }
fn t284(c: &C<'_>, o: &mut String) { a::poe(c, "f.forced", o); }
fn v284(c: &C<'_>) -> Option<V> { a::lida(c, "f.forced") }
fn b284(c: &C<'_>) -> bool { a::lida(c, "f.forced").is_some_and(|v| v.verdadeiro()) }
fn t285(c: &C<'_>, o: &mut String) { a::poe(c, "fam", o); }
fn v285(c: &C<'_>) -> Option<V> { a::lida(c, "fam") }
fn b285(c: &C<'_>) -> bool { a::lida(c, "fam").is_some_and(|v| v.verdadeiro()) }
fn t286(c: &C<'_>, o: &mut String) { a::poe(c, "fg", o); }
fn v286(c: &C<'_>) -> Option<V> { a::lida(c, "fg") }
fn b286(c: &C<'_>) -> bool { a::lida(c, "fg").is_some_and(|v| v.verdadeiro()) }
fn t287(c: &C<'_>, o: &mut String) { a::poe(c, "field_class", o); }
fn v287(c: &C<'_>) -> Option<V> { a::lida(c, "field_class") }
fn b287(c: &C<'_>) -> bool { a::lida(c, "field_class").is_some_and(|v| v.verdadeiro()) }
fn t288(c: &C<'_>, o: &mut String) { a::poe(c, "filme.duration", o); }
fn v288(c: &C<'_>) -> Option<V> { a::lida(c, "filme.duration") }
fn b288(c: &C<'_>) -> bool { a::lida(c, "filme.duration").is_some_and(|v| v.verdadeiro()) }
fn t289(c: &C<'_>, o: &mut String) { a::poe(c, "filme.notice", o); }
fn v289(c: &C<'_>) -> Option<V> { a::lida(c, "filme.notice") }
fn b289(c: &C<'_>) -> bool { a::lida(c, "filme.notice").is_some_and(|v| v.verdadeiro()) }
fn t290(c: &C<'_>, o: &mut String) { a::poe(c, "filme.position", o); }
fn v290(c: &C<'_>) -> Option<V> { a::lida(c, "filme.position") }
fn b290(c: &C<'_>) -> bool { a::lida(c, "filme.position").is_some_and(|v| v.verdadeiro()) }
fn t291(c: &C<'_>, o: &mut String) { a::poe(c, "filter", o); }
fn v291(c: &C<'_>) -> Option<V> { a::lida(c, "filter") }
fn b291(c: &C<'_>) -> bool { a::lida(c, "filter").is_some_and(|v| v.verdadeiro()) }
fn t292(c: &C<'_>, o: &mut String) { a::poe(c, "finish_label", o); }
fn v292(c: &C<'_>) -> Option<V> { a::lida(c, "finish_label") }
fn b292(c: &C<'_>) -> bool { a::lida(c, "finish_label").is_some_and(|v| v.verdadeiro()) }
fn t293(c: &C<'_>, o: &mut String) { a::poe(c, "fit", o); }
fn v293(c: &C<'_>) -> Option<V> { a::lida(c, "fit") }
fn b293(c: &C<'_>) -> bool { a::lida(c, "fit").is_some_and(|v| v.verdadeiro()) }
fn t294(c: &C<'_>, o: &mut String) { a::poe_ou(c, "flat", "false", o); }
fn v294(c: &C<'_>) -> Option<V> { a::lida_ou(c, "flat", "false") }
fn b294(c: &C<'_>) -> bool { a::lida_ou(c, "flat", "false").is_some_and(|v| v.verdadeiro()) }
fn t295(c: &C<'_>, o: &mut String) { a::poe(c, "footer_class", o); }
fn v295(c: &C<'_>) -> Option<V> { a::lida(c, "footer_class") }
fn b295(c: &C<'_>) -> bool { a::lida(c, "footer_class").is_some_and(|v| v.verdadeiro()) }
fn t296(c: &C<'_>, o: &mut String) { a::poe(c, "form_control", o); }
fn v296(c: &C<'_>) -> Option<V> { a::lida(c, "form_control") }
fn b296(c: &C<'_>) -> bool { a::lida(c, "form_control").is_some_and(|v| v.verdadeiro()) }
fn t297(c: &C<'_>, o: &mut String) { a::poe(c, "gestures", o); }
fn v297(c: &C<'_>) -> Option<V> { a::lida(c, "gestures") }
fn b297(c: &C<'_>) -> bool { a::lida(c, "gestures").is_some_and(|v| v.verdadeiro()) }
fn t298(c: &C<'_>, o: &mut String) { a::poe(c, "glyph_class", o); }
fn v298(c: &C<'_>) -> Option<V> { a::lida(c, "glyph_class") }
fn b298(c: &C<'_>) -> bool { a::lida(c, "glyph_class").is_some_and(|v| v.verdadeiro()) }
fn t299(c: &C<'_>, o: &mut String) { a::poe_ou(c, "glyph_size", "11", o); }
fn v299(c: &C<'_>) -> Option<V> { a::lida_ou(c, "glyph_size", "11") }
fn b299(c: &C<'_>) -> bool { a::lida_ou(c, "glyph_size", "11").is_some_and(|v| v.verdadeiro()) }
fn t300(c: &C<'_>, o: &mut String) { a::poe_ou(c, "glyph_size", "15", o); }
fn v300(c: &C<'_>) -> Option<V> { a::lida_ou(c, "glyph_size", "15") }
fn b300(c: &C<'_>) -> bool { a::lida_ou(c, "glyph_size", "15").is_some_and(|v| v.verdadeiro()) }
fn t301(c: &C<'_>, o: &mut String) { a::poe_ou(c, "head_padding", "9 12", o); }
fn v301(c: &C<'_>) -> Option<V> { a::lida_ou(c, "head_padding", "9 12") }
fn b301(c: &C<'_>) -> bool { a::lida_ou(c, "head_padding", "9 12").is_some_and(|v| v.verdadeiro()) }
fn t302(c: &C<'_>, o: &mut String) { a::poe(c, "header_class", o); }
fn v302(c: &C<'_>) -> Option<V> { a::lida(c, "header_class") }
fn b302(c: &C<'_>) -> bool { a::lida(c, "header_class").is_some_and(|v| v.verdadeiro()) }
fn t303(c: &C<'_>, o: &mut String) { a::poe_ou(c, "header", "true", o); }
fn v303(c: &C<'_>) -> Option<V> { a::lida_ou(c, "header", "true") }
fn b303(c: &C<'_>) -> bool { a::lida_ou(c, "header", "true").is_some_and(|v| v.verdadeiro()) }
fn t304(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "16", o); }
fn v304(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "16") }
fn b304(c: &C<'_>) -> bool { a::lida_ou(c, "height", "16").is_some_and(|v| v.verdadeiro()) }
fn t305(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "220", o); }
fn v305(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "220") }
fn b305(c: &C<'_>) -> bool { a::lida_ou(c, "height", "220").is_some_and(|v| v.verdadeiro()) }
fn t306(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "240", o); }
fn v306(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "240") }
fn b306(c: &C<'_>) -> bool { a::lida_ou(c, "height", "240").is_some_and(|v| v.verdadeiro()) }
fn t307(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "fill", o); }
fn v307(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "fill") }
fn b307(c: &C<'_>) -> bool { a::lida_ou(c, "height", "fill").is_some_and(|v| v.verdadeiro()) }
fn t308(c: &C<'_>, o: &mut String) { a::poe(c, "height", o); }
fn v308(c: &C<'_>) -> Option<V> { a::lida(c, "height") }
fn b308(c: &C<'_>) -> bool { a::lida(c, "height").is_some_and(|v| v.verdadeiro()) }
fn t309(c: &C<'_>, o: &mut String) { a::poe(c, "hide_after", o); }
fn v309(c: &C<'_>) -> Option<V> { a::lida(c, "hide_after") }
fn b309(c: &C<'_>) -> bool { a::lida(c, "hide_after").is_some_and(|v| v.verdadeiro()) }
fn t310(c: &C<'_>, o: &mut String) { a::poe(c, "icon_color", o); }
fn v310(c: &C<'_>) -> Option<V> { a::lida(c, "icon_color") }
fn b310(c: &C<'_>) -> bool { a::lida(c, "icon_color").is_some_and(|v| v.verdadeiro()) }
fn t311(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon_size", "16", o); }
fn v311(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon_size", "16") }
fn b311(c: &C<'_>) -> bool { a::lida_ou(c, "icon_size", "16").is_some_and(|v| v.verdadeiro()) }
fn t312(c: &C<'_>, o: &mut String) { a::poe(c, "icon_src", o); }
fn v312(c: &C<'_>) -> Option<V> { a::lida(c, "icon_src") }
fn b312(c: &C<'_>) -> bool { a::lida(c, "icon_src").is_some_and(|v| v.verdadeiro()) }
fn t313(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon", "", o); }
fn v313(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon", "") }
fn b313(c: &C<'_>) -> bool { a::lida_ou(c, "icon", "").is_some_and(|v| v.verdadeiro()) }
fn t314(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon", "●", o); }
fn v314(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon", "●") }
fn b314(c: &C<'_>) -> bool { a::lida_ou(c, "icon", "●").is_some_and(|v| v.verdadeiro()) }
fn t315(c: &C<'_>, o: &mut String) { a::poe(c, "icon", o); }
fn v315(c: &C<'_>) -> Option<V> { a::lida(c, "icon") }
fn b315(c: &C<'_>) -> bool { a::lida(c, "icon").is_some_and(|v| v.verdadeiro()) }
fn t316(c: &C<'_>, o: &mut String) { a::poe(c, "id", o); }
fn v316(c: &C<'_>) -> Option<V> { a::lida(c, "id") }
fn b316(c: &C<'_>) -> bool { a::lida(c, "id").is_some_and(|v| v.verdadeiro()) }
fn t317(c: &C<'_>, o: &mut String) { a::poe(c, "image_class", o); }
fn v317(c: &C<'_>) -> Option<V> { a::lida(c, "image_class") }
fn b317(c: &C<'_>) -> bool { a::lida(c, "image_class").is_some_and(|v| v.verdadeiro()) }
fn t318(c: &C<'_>, o: &mut String) { a::poe_ou(c, "inc_text", "+", o); }
fn v318(c: &C<'_>) -> Option<V> { a::lida_ou(c, "inc_text", "+") }
fn b318(c: &C<'_>) -> bool { a::lida_ou(c, "inc_text", "+").is_some_and(|v| v.verdadeiro()) }
fn t319(c: &C<'_>, o: &mut String) { a::poe_ou(c, "inc_text", "▴", o); }
fn v319(c: &C<'_>) -> Option<V> { a::lida_ou(c, "inc_text", "▴") }
fn b319(c: &C<'_>) -> bool { a::lida_ou(c, "inc_text", "▴").is_some_and(|v| v.verdadeiro()) }
fn t320(c: &C<'_>, o: &mut String) { a::poe_ou(c, "initials", "?", o); }
fn v320(c: &C<'_>) -> Option<V> { a::lida_ou(c, "initials", "?") }
fn b320(c: &C<'_>) -> bool { a::lida_ou(c, "initials", "?").is_some_and(|v| v.verdadeiro()) }
fn t321(c: &C<'_>, o: &mut String) { a::poe(c, "input_class", o); }
fn v321(c: &C<'_>) -> Option<V> { a::lida(c, "input_class") }
fn b321(c: &C<'_>) -> bool { a::lida(c, "input_class").is_some_and(|v| v.verdadeiro()) }
fn t322(c: &C<'_>, o: &mut String) { a::poe(c, "it.id", o); }
fn v322(c: &C<'_>) -> Option<V> { a::lida(c, "it.id") }
fn b322(c: &C<'_>) -> bool { a::lida(c, "it.id").is_some_and(|v| v.verdadeiro()) }
fn t323(c: &C<'_>, o: &mut String) { a::poe(c, "it.label", o); }
fn v323(c: &C<'_>) -> Option<V> { a::lida(c, "it.label") }
fn b323(c: &C<'_>) -> bool { a::lida(c, "it.label").is_some_and(|v| v.verdadeiro()) }
fn t324(c: &C<'_>, o: &mut String) { a::poe(c, "it.sub", o); }
fn v324(c: &C<'_>) -> Option<V> { a::lida(c, "it.sub") }
fn b324(c: &C<'_>) -> bool { a::lida(c, "it.sub").is_some_and(|v| v.verdadeiro()) }
fn t325(c: &C<'_>, o: &mut String) { a::poe_ou(c, "items", "__fonts", o); }
fn v325(c: &C<'_>) -> Option<V> { a::lida_ou(c, "items", "__fonts") }
fn b325(c: &C<'_>) -> bool { a::lida_ou(c, "items", "__fonts").is_some_and(|v| v.verdadeiro()) }
fn t326(c: &C<'_>, o: &mut String) { a::poe(c, "items", o); }
fn v326(c: &C<'_>) -> Option<V> { a::lida(c, "items") }
fn b326(c: &C<'_>) -> bool { a::lida(c, "items").is_some_and(|v| v.verdadeiro()) }
fn t327(c: &C<'_>, o: &mut String) { a::poe(c, "keep_awake", o); }
fn v327(c: &C<'_>) -> Option<V> { a::lida(c, "keep_awake") }
fn b327(c: &C<'_>) -> bool { a::lida(c, "keep_awake").is_some_and(|v| v.verdadeiro()) }
fn t328(c: &C<'_>, o: &mut String) { a::poe(c, "keys", o); }
fn v328(c: &C<'_>) -> Option<V> { a::lida(c, "keys") }
fn b328(c: &C<'_>) -> bool { a::lida(c, "keys").is_some_and(|v| v.verdadeiro()) }
fn t329(c: &C<'_>, o: &mut String) { a::poe(c, "label_class", o); }
fn v329(c: &C<'_>) -> Option<V> { a::lida(c, "label_class") }
fn b329(c: &C<'_>) -> bool { a::lida(c, "label_class").is_some_and(|v| v.verdadeiro()) }
fn t330(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label_position", "top", o); }
fn v330(c: &C<'_>) -> Option<V> { a::lida_ou(c, "label_position", "top") }
fn b330(c: &C<'_>) -> bool { a::lida_ou(c, "label_position", "top").is_some_and(|v| v.verdadeiro()) }
fn t331(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label_width", "140", o); }
fn v331(c: &C<'_>) -> Option<V> { a::lida_ou(c, "label_width", "140") }
fn b331(c: &C<'_>) -> bool { a::lida_ou(c, "label_width", "140").is_some_and(|v| v.verdadeiro()) }
fn t332(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label", "", o); a::poe_ou(c, "slot_aside", "", o);  }
fn t333(c: &C<'_>, o: &mut String) { a::poe(c, "label", o); }
fn v333(c: &C<'_>) -> Option<V> { a::lida(c, "label") }
fn b333(c: &C<'_>) -> bool { a::lida(c, "label").is_some_and(|v| v.verdadeiro()) }
fn t334(c: &C<'_>, o: &mut String) { a::poe(c, "label", o); o.push_str(" "); a::poe_ou(c, "caret", "▾", o);  }
fn t335(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "column", o); }
fn v335(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "column") }
fn b335(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "column").is_some_and(|v| v.verdadeiro()) }
fn t336(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "horizontal", o); }
fn v336(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "horizontal") }
fn b336(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "horizontal").is_some_and(|v| v.verdadeiro()) }
fn t337(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "icon", o); }
fn v337(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "icon") }
fn b337(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "icon").is_some_and(|v| v.verdadeiro()) }
fn t338(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "stacked", o); }
fn v338(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "stacked") }
fn b338(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "stacked").is_some_and(|v| v.verdadeiro()) }
fn t339(c: &C<'_>, o: &mut String) { a::poe(c, "list_class", o); }
fn v339(c: &C<'_>) -> Option<V> { a::lida(c, "list_class") }
fn b339(c: &C<'_>) -> bool { a::lida(c, "list_class").is_some_and(|v| v.verdadeiro()) }
fn t340(c: &C<'_>, o: &mut String) { a::poe(c, "loop", o); }
fn v340(c: &C<'_>) -> Option<V> { a::lida(c, "loop") }
fn b340(c: &C<'_>) -> bool { a::lida(c, "loop").is_some_and(|v| v.verdadeiro()) }
fn t341(c: &C<'_>, o: &mut String) { a::poe_ou(c, "max_height", "320", o); }
fn v341(c: &C<'_>) -> Option<V> { a::lida_ou(c, "max_height", "320") }
fn b341(c: &C<'_>) -> bool { a::lida_ou(c, "max_height", "320").is_some_and(|v| v.verdadeiro()) }
fn t342(c: &C<'_>, o: &mut String) { a::poe(c, "max_render_height", o); }
fn v342(c: &C<'_>) -> Option<V> { a::lida(c, "max_render_height") }
fn b342(c: &C<'_>) -> bool { a::lida(c, "max_render_height").is_some_and(|v| v.verdadeiro()) }
fn t343(c: &C<'_>, o: &mut String) { a::poe(c, "message", o); }
fn v343(c: &C<'_>) -> Option<V> { a::lida(c, "message") }
fn b343(c: &C<'_>) -> bool { a::lida(c, "message").is_some_and(|v| v.verdadeiro()) }
fn t344(c: &C<'_>, o: &mut String) { a::poe_ou(c, "mode", "single", o); }
fn v344(c: &C<'_>) -> Option<V> { a::lida_ou(c, "mode", "single") }
fn b344(c: &C<'_>) -> bool { a::lida_ou(c, "mode", "single").is_some_and(|v| v.verdadeiro()) }
fn t345(c: &C<'_>, o: &mut String) { a::poe_ou(c, "msg", "", o); }
fn v345(c: &C<'_>) -> Option<V> { a::lida_ou(c, "msg", "") }
fn b345(c: &C<'_>) -> bool { a::lida_ou(c, "msg", "").is_some_and(|v| v.verdadeiro()) }
fn t346(c: &C<'_>, o: &mut String) { a::poe(c, "muted", o); }
fn v346(c: &C<'_>) -> Option<V> { a::lida(c, "muted") }
fn b346(c: &C<'_>) -> bool { a::lida(c, "muted").is_some_and(|v| v.verdadeiro()) }
fn t347(c: &C<'_>, o: &mut String) { a::poe(c, "name", o); }
fn v347(c: &C<'_>) -> Option<V> { a::lida(c, "name") }
fn b347(c: &C<'_>) -> bool { a::lida(c, "name").is_some_and(|v| v.verdadeiro()) }
fn t348(c: &C<'_>, o: &mut String) { a::poe(c, "network", o); }
fn v348(c: &C<'_>) -> Option<V> { a::lida(c, "network") }
fn b348(c: &C<'_>) -> bool { a::lida(c, "network").is_some_and(|v| v.verdadeiro()) }
fn t349(c: &C<'_>, o: &mut String) { a::poe(c, "next_label", o); }
fn v349(c: &C<'_>) -> Option<V> { a::lida(c, "next_label") }
fn b349(c: &C<'_>) -> bool { a::lida(c, "next_label").is_some_and(|v| v.verdadeiro()) }
fn t350(c: &C<'_>, o: &mut String) { a::poe(c, "nome", o); }
fn v350(c: &C<'_>) -> Option<V> { a::lida(c, "nome") }
fn b350(c: &C<'_>) -> bool { a::lida(c, "nome").is_some_and(|v| v.verdadeiro()) }
fn t351(c: &C<'_>, o: &mut String) { a::poe(c, "on_cancel", o); }
fn v351(c: &C<'_>) -> Option<V> { a::lida(c, "on_cancel") }
fn b351(c: &C<'_>) -> bool { a::lida(c, "on_cancel").is_some_and(|v| v.verdadeiro()) }
fn t352(c: &C<'_>, o: &mut String) { a::poe(c, "on_click", o); }
fn v352(c: &C<'_>) -> Option<V> { a::lida(c, "on_click") }
fn b352(c: &C<'_>) -> bool { a::lida(c, "on_click").is_some_and(|v| v.verdadeiro()) }
fn t353(c: &C<'_>, o: &mut String) { a::poe(c, "on_close", o); }
fn v353(c: &C<'_>) -> Option<V> { a::lida(c, "on_close") }
fn b353(c: &C<'_>) -> bool { a::lida(c, "on_close").is_some_and(|v| v.verdadeiro()) }
fn t354(c: &C<'_>, o: &mut String) { a::poe(c, "on_ended", o); }
fn v354(c: &C<'_>) -> Option<V> { a::lida(c, "on_ended") }
fn b354(c: &C<'_>) -> bool { a::lida(c, "on_ended").is_some_and(|v| v.verdadeiro()) }
fn t355(c: &C<'_>, o: &mut String) { a::poe(c, "on_error", o); }
fn v355(c: &C<'_>) -> Option<V> { a::lida(c, "on_error") }
fn b355(c: &C<'_>) -> bool { a::lida(c, "on_error").is_some_and(|v| v.verdadeiro()) }
fn t356(c: &C<'_>, o: &mut String) { a::poe(c, "on_finish", o); }
fn v356(c: &C<'_>) -> Option<V> { a::lida(c, "on_finish") }
fn b356(c: &C<'_>) -> bool { a::lida(c, "on_finish").is_some_and(|v| v.verdadeiro()) }
fn t357(c: &C<'_>, o: &mut String) { a::poe(c, "on_ready", o); }
fn v357(c: &C<'_>) -> Option<V> { a::lida(c, "on_ready") }
fn b357(c: &C<'_>) -> bool { a::lida(c, "on_ready").is_some_and(|v| v.verdadeiro()) }
fn t358(c: &C<'_>, o: &mut String) { a::poe(c, "on_remove", o); }
fn v358(c: &C<'_>) -> Option<V> { a::lida(c, "on_remove") }
fn b358(c: &C<'_>) -> bool { a::lida(c, "on_remove").is_some_and(|v| v.verdadeiro()) }
fn t359(c: &C<'_>, o: &mut String) { a::poe(c, "on_subtitle_style", o); }
fn v359(c: &C<'_>) -> Option<V> { a::lida(c, "on_subtitle_style") }
fn b359(c: &C<'_>) -> bool { a::lida(c, "on_subtitle_style").is_some_and(|v| v.verdadeiro()) }
fn t360(c: &C<'_>, o: &mut String) { a::poe(c, "on_tracks", o); }
fn v360(c: &C<'_>) -> Option<V> { a::lida(c, "on_tracks") }
fn b360(c: &C<'_>) -> bool { a::lida(c, "on_tracks").is_some_and(|v| v.verdadeiro()) }
fn t361(c: &C<'_>, o: &mut String) { a::poe(c, "open", o); }
fn v361(c: &C<'_>) -> Option<V> { a::lida(c, "open") }
fn b361(c: &C<'_>) -> bool { a::lida(c, "open").is_some_and(|v| v.verdadeiro()) }
fn t362(c: &C<'_>, o: &mut String) { a::poe(c, "opt.id", o); }
fn v362(c: &C<'_>) -> Option<V> { a::lida(c, "opt.id") }
fn b362(c: &C<'_>) -> bool { a::lida(c, "opt.id").is_some_and(|v| v.verdadeiro()) }
fn t363(c: &C<'_>, o: &mut String) { a::poe(c, "opt.label", o); }
fn v363(c: &C<'_>) -> Option<V> { a::lida(c, "opt.label") }
fn b363(c: &C<'_>) -> bool { a::lida(c, "opt.label").is_some_and(|v| v.verdadeiro()) }
fn t364(c: &C<'_>, o: &mut String) { a::poe(c, "option_class", o); }
fn v364(c: &C<'_>) -> Option<V> { a::lida(c, "option_class") }
fn b364(c: &C<'_>) -> bool { a::lida(c, "option_class").is_some_and(|v| v.verdadeiro()) }
fn t365(c: &C<'_>, o: &mut String) { a::poe(c, "options_class", o); }
fn v365(c: &C<'_>) -> Option<V> { a::lida(c, "options_class") }
fn b365(c: &C<'_>) -> bool { a::lida(c, "options_class").is_some_and(|v| v.verdadeiro()) }
fn t366(c: &C<'_>, o: &mut String) { a::poe_ou(c, "order", "", o); }
fn v366(c: &C<'_>) -> Option<V> { a::lida_ou(c, "order", "") }
fn b366(c: &C<'_>) -> bool { a::lida_ou(c, "order", "").is_some_and(|v| v.verdadeiro()) }
fn t367(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "0", o); }
fn v367(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "0") }
fn b367(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "0").is_some_and(|v| v.verdadeiro()) }
fn t368(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "12", o); }
fn v368(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "12") }
fn b368(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "12").is_some_and(|v| v.verdadeiro()) }
fn t369(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "16", o); }
fn v369(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "16") }
fn b369(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "16").is_some_and(|v| v.verdadeiro()) }
fn t370(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "4 10", o); }
fn v370(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "4 10") }
fn b370(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "4 10").is_some_and(|v| v.verdadeiro()) }
fn t371(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "6 8", o); }
fn v371(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "6 8") }
fn b371(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "6 8").is_some_and(|v| v.verdadeiro()) }
fn t372(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "7 14", o); }
fn v372(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "7 14") }
fn b372(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "7 14").is_some_and(|v| v.verdadeiro()) }
fn t373(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 12", o); }
fn v373(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 12") }
fn b373(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 12").is_some_and(|v| v.verdadeiro()) }
fn t374(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 16", o); }
fn v374(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 16") }
fn b374(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 16").is_some_and(|v| v.verdadeiro()) }
fn t375(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 2", o); }
fn v375(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 2") }
fn b375(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 2").is_some_and(|v| v.verdadeiro()) }
fn t376(c: &C<'_>, o: &mut String) { a::poe_ou(c, "page_spacing", "12", o); }
fn v376(c: &C<'_>) -> Option<V> { a::lida_ou(c, "page_spacing", "12") }
fn b376(c: &C<'_>) -> bool { a::lida_ou(c, "page_spacing", "12").is_some_and(|v| v.verdadeiro()) }
fn t377(c: &C<'_>, o: &mut String) { a::poe(c, "par.label", o); }
fn v377(c: &C<'_>) -> Option<V> { a::lida(c, "par.label") }
fn b377(c: &C<'_>) -> bool { a::lida(c, "par.label").is_some_and(|v| v.verdadeiro()) }
fn t378(c: &C<'_>, o: &mut String) { a::poe_ou(c, "par.value", "", o); }
fn v378(c: &C<'_>) -> Option<V> { a::lida_ou(c, "par.value", "") }
fn b378(c: &C<'_>) -> bool { a::lida_ou(c, "par.value", "").is_some_and(|v| v.verdadeiro()) }
fn t379(c: &C<'_>, o: &mut String) { a::poe(c, "par.value", o); }
fn v379(c: &C<'_>) -> Option<V> { a::lida(c, "par.value") }
fn b379(c: &C<'_>) -> bool { a::lida(c, "par.value").is_some_and(|v| v.verdadeiro()) }
fn t380(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "percent", &[match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("size")], &[])) { V::Nulo => V::Num(1.0f64), v => v }], &[])).texto()); }
fn v380(c: &C<'_>) -> Option<V> { Some(a::chama(c, "percent", &[match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("size")], &[])) { V::Nulo => V::Num(1.0f64), v => v }], &[])) }
fn b380(c: &C<'_>) -> bool { (a::chama(c, "percent", &[match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("size")], &[])) { V::Nulo => V::Num(1.0f64), v => v }], &[])).verdadeiro() }
fn t381(c: &C<'_>, o: &mut String) { a::poe_ou(c, "placeholder", "Digite um comando…", o); }
fn v381(c: &C<'_>) -> Option<V> { a::lida_ou(c, "placeholder", "Digite um comando…") }
fn b381(c: &C<'_>) -> bool { a::lida_ou(c, "placeholder", "Digite um comando…").is_some_and(|v| v.verdadeiro()) }
fn t382(c: &C<'_>, o: &mut String) { a::poe(c, "placeholder", o); }
fn v382(c: &C<'_>) -> Option<V> { a::lida(c, "placeholder") }
fn b382(c: &C<'_>) -> bool { a::lida(c, "placeholder").is_some_and(|v| v.verdadeiro()) }
fn t383(c: &C<'_>, o: &mut String) { a::poe(c, "poster", o); }
fn v383(c: &C<'_>) -> Option<V> { a::lida(c, "poster") }
fn b383(c: &C<'_>) -> bool { a::lida(c, "poster").is_some_and(|v| v.verdadeiro()) }
fn t384(c: &C<'_>, o: &mut String) { a::poe_ou(c, "prefix", "", o); }
fn v384(c: &C<'_>) -> Option<V> { a::lida_ou(c, "prefix", "") }
fn b384(c: &C<'_>) -> bool { a::lida_ou(c, "prefix", "").is_some_and(|v| v.verdadeiro()) }
fn t385(c: &C<'_>, o: &mut String) { a::poe(c, "prefix", o); }
fn v385(c: &C<'_>) -> Option<V> { a::lida(c, "prefix") }
fn b385(c: &C<'_>) -> bool { a::lida(c, "prefix").is_some_and(|v| v.verdadeiro()) }
fn t386(c: &C<'_>, o: &mut String) { a::poe(c, "preview", o); }
fn v386(c: &C<'_>) -> Option<V> { a::lida(c, "preview") }
fn b386(c: &C<'_>) -> bool { a::lida(c, "preview").is_some_and(|v| v.verdadeiro()) }
fn t387(c: &C<'_>, o: &mut String) { a::poe_ou(c, "radius", "4", o); }
fn v387(c: &C<'_>) -> Option<V> { a::lida_ou(c, "radius", "4") }
fn b387(c: &C<'_>) -> bool { a::lida_ou(c, "radius", "4").is_some_and(|v| v.verdadeiro()) }
fn t388(c: &C<'_>, o: &mut String) { a::poe(c, "reject", o); }
fn v388(c: &C<'_>) -> Option<V> { a::lida(c, "reject") }
fn b388(c: &C<'_>) -> bool { a::lida(c, "reject").is_some_and(|v| v.verdadeiro()) }
fn t389(c: &C<'_>, o: &mut String) { a::poe_ou(c, "required", "false", o); }
fn v389(c: &C<'_>) -> Option<V> { a::lida_ou(c, "required", "false") }
fn b389(c: &C<'_>) -> bool { a::lida_ou(c, "required", "false").is_some_and(|v| v.verdadeiro()) }
fn t390(c: &C<'_>, o: &mut String) { a::poe(c, "row_class", o); }
fn v390(c: &C<'_>) -> Option<V> { a::lida(c, "row_class") }
fn b390(c: &C<'_>) -> bool { a::lida(c, "row_class").is_some_and(|v| v.verdadeiro()) }
fn t391(c: &C<'_>, o: &mut String) { a::poe_ou(c, "rules", "", o); }
fn v391(c: &C<'_>) -> Option<V> { a::lida_ou(c, "rules", "") }
fn b391(c: &C<'_>) -> bool { a::lida_ou(c, "rules", "").is_some_and(|v| v.verdadeiro()) }
fn t392(c: &C<'_>, o: &mut String) { a::poe(c, "selected", o); }
fn v392(c: &C<'_>) -> Option<V> { a::lida(c, "selected") }
fn b392(c: &C<'_>) -> bool { a::lida(c, "selected").is_some_and(|v| v.verdadeiro()) }
fn t393(c: &C<'_>, o: &mut String) { a::poe_ou(c, "shape", "box", o); }
fn v393(c: &C<'_>) -> Option<V> { a::lida_ou(c, "shape", "box") }
fn b393(c: &C<'_>) -> bool { a::lida_ou(c, "shape", "box").is_some_and(|v| v.verdadeiro()) }
fn t394(c: &C<'_>, o: &mut String) { a::poe_ou(c, "show", "true", o); }
fn v394(c: &C<'_>) -> Option<V> { a::lida_ou(c, "show", "true") }
fn b394(c: &C<'_>) -> bool { a::lida_ou(c, "show", "true").is_some_and(|v| v.verdadeiro()) }
fn t395(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "10", o); }
fn v395(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "10") }
fn b395(c: &C<'_>) -> bool { a::lida_ou(c, "size", "10").is_some_and(|v| v.verdadeiro()) }
fn t396(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "12", o); }
fn v396(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "12") }
fn b396(c: &C<'_>) -> bool { a::lida_ou(c, "size", "12").is_some_and(|v| v.verdadeiro()) }
fn t397(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "13", o); }
fn v397(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "13") }
fn b397(c: &C<'_>) -> bool { a::lida_ou(c, "size", "13").is_some_and(|v| v.verdadeiro()) }
fn t398(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "14", o); }
fn v398(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "14") }
fn b398(c: &C<'_>) -> bool { a::lida_ou(c, "size", "14").is_some_and(|v| v.verdadeiro()) }
fn t399(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "15", o); }
fn v399(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "15") }
fn b399(c: &C<'_>) -> bool { a::lida_ou(c, "size", "15").is_some_and(|v| v.verdadeiro()) }
fn t400(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "240", o); }
fn v400(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "240") }
fn b400(c: &C<'_>) -> bool { a::lida_ou(c, "size", "240").is_some_and(|v| v.verdadeiro()) }
fn t401(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "40", o); }
fn v401(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "40") }
fn b401(c: &C<'_>) -> bool { a::lida_ou(c, "size", "40").is_some_and(|v| v.verdadeiro()) }
fn t402(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_actions", "false", o); }
fn v402(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_actions", "false") }
fn b402(c: &C<'_>) -> bool { a::lida_ou(c, "slot_actions", "false").is_some_and(|v| v.verdadeiro()) }
fn t403(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_aside", "false", o); }
fn v403(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_aside", "false") }
fn b403(c: &C<'_>) -> bool { a::lida_ou(c, "slot_aside", "false").is_some_and(|v| v.verdadeiro()) }
fn t404(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_footer", "false", o); }
fn v404(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_footer", "false") }
fn b404(c: &C<'_>) -> bool { a::lida_ou(c, "slot_footer", "false").is_some_and(|v| v.verdadeiro()) }
fn t405(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_prefix", "false", o); }
fn v405(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_prefix", "false") }
fn b405(c: &C<'_>) -> bool { a::lida_ou(c, "slot_prefix", "false").is_some_and(|v| v.verdadeiro()) }
fn t406(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_suffix", "false", o); }
fn v406(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_suffix", "false") }
fn b406(c: &C<'_>) -> bool { a::lida_ou(c, "slot_suffix", "false").is_some_and(|v| v.verdadeiro()) }
fn t407(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "10", o); }
fn v407(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "10") }
fn b407(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "10").is_some_and(|v| v.verdadeiro()) }
fn t408(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "12", o); }
fn v408(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "12") }
fn b408(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "12").is_some_and(|v| v.verdadeiro()) }
fn t409(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "14", o); }
fn v409(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "14") }
fn b409(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "14").is_some_and(|v| v.verdadeiro()) }
fn t410(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "16", o); }
fn v410(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "16") }
fn b410(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "16").is_some_and(|v| v.verdadeiro()) }
fn t411(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "2", o); }
fn v411(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "2") }
fn b411(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "2").is_some_and(|v| v.verdadeiro()) }
fn t412(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "4", o); }
fn v412(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "4") }
fn b412(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "4").is_some_and(|v| v.verdadeiro()) }
fn t413(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "6", o); }
fn v413(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "6") }
fn b413(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "6").is_some_and(|v| v.verdadeiro()) }
fn t414(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "8", o); }
fn v414(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "8") }
fn b414(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "8").is_some_and(|v| v.verdadeiro()) }
fn t415(c: &C<'_>, o: &mut String) { a::poe(c, "speed", o); }
fn v415(c: &C<'_>) -> Option<V> { a::lida(c, "speed") }
fn b415(c: &C<'_>) -> bool { a::lida(c, "speed").is_some_and(|v| v.verdadeiro()) }
fn t416(c: &C<'_>, o: &mut String) { a::poe(c, "src", o); }
fn v416(c: &C<'_>) -> Option<V> { a::lida(c, "src") }
fn b416(c: &C<'_>) -> bool { a::lida(c, "src").is_some_and(|v| v.verdadeiro()) }
fn t417(c: &C<'_>, o: &mut String) { a::poe(c, "start", o); }
fn v417(c: &C<'_>) -> Option<V> { a::lida(c, "start") }
fn b417(c: &C<'_>) -> bool { a::lida(c, "start").is_some_and(|v| v.verdadeiro()) }
fn t418(c: &C<'_>, o: &mut String) { a::poe(c, "state", o); }
fn v418(c: &C<'_>) -> Option<V> { a::lida(c, "state") }
fn b418(c: &C<'_>) -> bool { a::lida(c, "state").is_some_and(|v| v.verdadeiro()) }
fn t419(c: &C<'_>, o: &mut String) { a::poe(c, "steps", o); }
fn v419(c: &C<'_>) -> Option<V> { a::lida(c, "steps") }
fn b419(c: &C<'_>) -> bool { a::lida(c, "steps").is_some_and(|v| v.verdadeiro()) }
fn t420(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle_delay", o); }
fn v420(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle_delay") }
fn b420(c: &C<'_>) -> bool { a::lida(c, "subtitle_delay").is_some_and(|v| v.verdadeiro()) }
fn t421(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle_encoding", o); }
fn v421(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle_encoding") }
fn b421(c: &C<'_>) -> bool { a::lida(c, "subtitle_encoding").is_some_and(|v| v.verdadeiro()) }
fn t422(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle_lang", o); }
fn v422(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle_lang") }
fn b422(c: &C<'_>) -> bool { a::lida(c, "subtitle_lang").is_some_and(|v| v.verdadeiro()) }
fn t423(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle_sidecar", o); }
fn v423(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle_sidecar") }
fn b423(c: &C<'_>) -> bool { a::lida(c, "subtitle_sidecar").is_some_and(|v| v.verdadeiro()) }
fn t424(c: &C<'_>, o: &mut String) { a::poe_ou(c, "subtitle_size", "13", o); }
fn v424(c: &C<'_>) -> Option<V> { a::lida_ou(c, "subtitle_size", "13") }
fn b424(c: &C<'_>) -> bool { a::lida_ou(c, "subtitle_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t425(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle_style", o); }
fn v425(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle_style") }
fn b425(c: &C<'_>) -> bool { a::lida(c, "subtitle_style").is_some_and(|v| v.verdadeiro()) }
fn t426(c: &C<'_>, o: &mut String) { a::poe(c, "subtitles", o); }
fn v426(c: &C<'_>) -> Option<V> { a::lida(c, "subtitles") }
fn b426(c: &C<'_>) -> bool { a::lida(c, "subtitles").is_some_and(|v| v.verdadeiro()) }
fn t427(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle", o); }
fn v427(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle") }
fn b427(c: &C<'_>) -> bool { a::lida(c, "subtitle").is_some_and(|v| v.verdadeiro()) }
fn t428(c: &C<'_>, o: &mut String) { a::poe(c, "sub", o); }
fn v428(c: &C<'_>) -> Option<V> { a::lida(c, "sub") }
fn b428(c: &C<'_>) -> bool { a::lida(c, "sub").is_some_and(|v| v.verdadeiro()) }
fn t429(c: &C<'_>, o: &mut String) { a::poe_ou(c, "suffix", "", o); }
fn v429(c: &C<'_>) -> Option<V> { a::lida_ou(c, "suffix", "") }
fn b429(c: &C<'_>) -> bool { a::lida_ou(c, "suffix", "").is_some_and(|v| v.verdadeiro()) }
fn t430(c: &C<'_>, o: &mut String) { a::poe(c, "suffix", o); }
fn v430(c: &C<'_>) -> Option<V> { a::lida(c, "suffix") }
fn b430(c: &C<'_>) -> bool { a::lida(c, "suffix").is_some_and(|v| v.verdadeiro()) }
fn t431(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.audio")], &[])).texto()); }
fn v431(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.audio")], &[])) }
fn b431(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.audio")], &[])).verdadeiro() }
fn t432(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.delay")], &[])).texto()); }
fn v432(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.delay")], &[])) }
fn b432(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.delay")], &[])).verdadeiro() }
fn t433(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.delay_less")], &[])).texto()); }
fn v433(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.delay_less")], &[])) }
fn b433(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.delay_less")], &[])).verdadeiro() }
fn t434(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.delay_more")], &[])).texto()); }
fn v434(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.delay_more")], &[])) }
fn b434(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.delay_more")], &[])).verdadeiro() }
fn t435(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.delay_note")], &[("n", a::ler(c, "filme.subtitle_delay"))])).texto()); }
fn v435(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.delay_note")], &[("n", a::ler(c, "filme.subtitle_delay"))])) }
fn b435(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.delay_note")], &[("n", a::ler(c, "filme.subtitle_delay"))])).verdadeiro() }
fn t436(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.drop_subtitle")], &[])).texto()); }
fn v436(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.drop_subtitle")], &[])) }
fn b436(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.drop_subtitle")], &[])).verdadeiro() }
fn t437(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encoding")], &[])).texto()); }
fn v437(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encoding")], &[])) }
fn b437(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encoding")], &[])).verdadeiro() }
fn t438(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.arabic")], &[])).texto()); }
fn v438(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.arabic")], &[])) }
fn b438(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.arabic")], &[])).verdadeiro() }
fn t439(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.auto")], &[])).texto()); }
fn v439(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.auto")], &[])) }
fn b439(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.auto")], &[])).verdadeiro() }
fn t440(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.central")], &[])).texto()); }
fn v440(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.central")], &[])) }
fn b440(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.central")], &[])).verdadeiro() }
fn t441(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.chinese")], &[])).texto()); }
fn v441(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.chinese")], &[])) }
fn b441(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.chinese")], &[])).verdadeiro() }
fn t442(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.cyrillic")], &[])).texto()); }
fn v442(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.cyrillic")], &[])) }
fn b442(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.cyrillic")], &[])).verdadeiro() }
fn t443(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.greek")], &[])).texto()); }
fn v443(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.greek")], &[])) }
fn b443(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.greek")], &[])).verdadeiro() }
fn t444(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.hebrew")], &[])).texto()); }
fn v444(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.hebrew")], &[])) }
fn b444(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.hebrew")], &[])).verdadeiro() }
fn t445(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.japanese")], &[])).texto()); }
fn v445(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.japanese")], &[])) }
fn b445(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.japanese")], &[])).verdadeiro() }
fn t446(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.korean")], &[])).texto()); }
fn v446(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.korean")], &[])) }
fn b446(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.korean")], &[])).verdadeiro() }
fn t447(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.turkish")], &[])).texto()); }
fn v447(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.turkish")], &[])) }
fn b447(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.turkish")], &[])).verdadeiro() }
fn t448(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.encodings.western")], &[])).texto()); }
fn v448(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.encodings.western")], &[])) }
fn b448(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.encodings.western")], &[])).verdadeiro() }
fn t449(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.forced")], &[])).texto()); }
fn v449(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.forced")], &[])) }
fn b449(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.forced")], &[])).verdadeiro() }
fn t450(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.no_subtitles")], &[])).texto()); }
fn v450(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.no_subtitles")], &[])) }
fn b450(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.no_subtitles")], &[])).verdadeiro() }
fn t451(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.open_file")], &[])).texto()); }
fn v451(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.open_file")], &[])) }
fn b451(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.open_file")], &[])).verdadeiro() }
fn t452(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.pause")], &[])).texto()); }
fn v452(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.pause")], &[])) }
fn b452(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.pause")], &[])).verdadeiro() }
fn t453(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.play")], &[])).texto()); }
fn v453(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.play")], &[])) }
fn b453(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.play")], &[])).verdadeiro() }
fn t454(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.position")], &[])).texto()); }
fn v454(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.position")], &[])) }
fn b454(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.position")], &[])).verdadeiro() }
fn t455(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.replay")], &[])).texto()); }
fn v455(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.replay")], &[])) }
fn b455(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.replay")], &[])).verdadeiro() }
fn t456(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.retry")], &[])).texto()); }
fn v456(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.retry")], &[])) }
fn b456(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.retry")], &[])).verdadeiro() }
fn t457(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.settings")], &[])).texto()); }
fn v457(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.settings")], &[])) }
fn b457(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.settings")], &[])).verdadeiro() }
fn t458(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.speed")], &[])).texto()); }
fn v458(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.speed")], &[])) }
fn b458(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.speed")], &[])).verdadeiro() }
fn t459(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.background")], &[])).texto()); }
fn v459(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.background")], &[])) }
fn b459(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.background")], &[])).verdadeiro() }
fn t460(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.bold")], &[])).texto()); }
fn v460(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.bold")], &[])) }
fn b460(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.bold")], &[])).verdadeiro() }
fn t461(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.color")], &[])).texto()); }
fn v461(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.color")], &[])) }
fn b461(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.color")], &[])).verdadeiro() }
fn t462(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.font")], &[])).texto()); }
fn v462(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.font")], &[])) }
fn b462(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.font")], &[])).verdadeiro() }
fn t463(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.font_default")], &[])).texto()); }
fn v463(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.font_default")], &[])) }
fn b463(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.font_default")], &[])).verdadeiro() }
fn t464(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.font_mono")], &[])).texto()); }
fn v464(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.font_mono")], &[])) }
fn b464(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.font_mono")], &[])).verdadeiro() }
fn t465(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.font_serif")], &[])).texto()); }
fn v465(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.font_serif")], &[])) }
fn b465(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.font_serif")], &[])).verdadeiro() }
fn t466(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.full")], &[])).texto()); }
fn v466(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.full")], &[])) }
fn b466(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.full")], &[])).verdadeiro() }
fn t467(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.half")], &[])).texto()); }
fn v467(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.half")], &[])) }
fn b467(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.half")], &[])).verdadeiro() }
fn t468(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[]))])).texto()); }
fn v468(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[]))])) }
fn b468(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[]))])).verdadeiro() }
fn t469(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[]))])).texto()); }
fn v469(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[]))])) }
fn b469(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[]))])).verdadeiro() }
fn t470(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[]))])).texto()); }
fn v470(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[]))])) }
fn b470(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.less")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[]))])).verdadeiro() }
fn t471(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[]))])).texto()); }
fn v471(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[]))])) }
fn b471(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[]))])).verdadeiro() }
fn t472(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[]))])).texto()); }
fn v472(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[]))])) }
fn b472(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[]))])).verdadeiro() }
fn t473(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[]))])).texto()); }
fn v473(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[]))])) }
fn b473(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.more")], &[("name", a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[]))])).verdadeiro() }
fn t474(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.none")], &[])).texto()); }
fn v474(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.none")], &[])) }
fn b474(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.none")], &[])).verdadeiro() }
fn t475(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[])).texto()); }
fn v475(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[])) }
fn b475(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.outline")], &[])).verdadeiro() }
fn t476(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.override")], &[])).texto()); }
fn v476(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.override")], &[])) }
fn b476(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.override")], &[])).verdadeiro() }
fn t477(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[])).texto()); }
fn v477(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[])) }
fn b477(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.position")], &[])).verdadeiro() }
fn t478(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.reset")], &[])).texto()); }
fn v478(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.reset")], &[])) }
fn b478(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.reset")], &[])).verdadeiro() }
fn t479(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[])).texto()); }
fn v479(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[])) }
fn b479(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.style.size")], &[])).verdadeiro() }
fn t480(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[])).texto()); }
fn v480(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[])) }
fn b480(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.subtitles")], &[])).verdadeiro() }
fn t481(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "t", &[a::txt("glacier.player.volume")], &[])).texto()); }
fn v481(c: &C<'_>) -> Option<V> { Some(a::chama(c, "t", &[a::txt("glacier.player.volume")], &[])) }
fn b481(c: &C<'_>) -> bool { (a::chama(c, "t", &[a::txt("glacier.player.volume")], &[])).verdadeiro() }
fn t482(c: &C<'_>, o: &mut String) { a::poe(c, "tab.id", o); }
fn v482(c: &C<'_>) -> Option<V> { a::lida(c, "tab.id") }
fn b482(c: &C<'_>) -> bool { a::lida(c, "tab.id").is_some_and(|v| v.verdadeiro()) }
fn t483(c: &C<'_>, o: &mut String) { a::poe(c, "tab.label", o); }
fn v483(c: &C<'_>) -> Option<V> { a::lida(c, "tab.label") }
fn b483(c: &C<'_>) -> bool { a::lida(c, "tab.label").is_some_and(|v| v.verdadeiro()) }
fn t484(c: &C<'_>, o: &mut String) { a::poe(c, "tab_active_class", o); }
fn v484(c: &C<'_>) -> Option<V> { a::lida(c, "tab_active_class") }
fn b484(c: &C<'_>) -> bool { a::lida(c, "tab_active_class").is_some_and(|v| v.verdadeiro()) }
fn t485(c: &C<'_>, o: &mut String) { a::poe(c, "tab_class", o); }
fn v485(c: &C<'_>) -> Option<V> { a::lida(c, "tab_class") }
fn b485(c: &C<'_>) -> bool { a::lida(c, "tab_class").is_some_and(|v| v.verdadeiro()) }
fn t486(c: &C<'_>, o: &mut String) { a::poe_ou(c, "tab_padding", "7 14", o); }
fn v486(c: &C<'_>) -> Option<V> { a::lida_ou(c, "tab_padding", "7 14") }
fn b486(c: &C<'_>) -> bool { a::lida_ou(c, "tab_padding", "7 14").is_some_and(|v| v.verdadeiro()) }
fn t487(c: &C<'_>, o: &mut String) { a::poe_ou(c, "text_size", "12", o); }
fn v487(c: &C<'_>) -> Option<V> { a::lida_ou(c, "text_size", "12") }
fn b487(c: &C<'_>) -> bool { a::lida_ou(c, "text_size", "12").is_some_and(|v| v.verdadeiro()) }
fn t488(c: &C<'_>, o: &mut String) { a::poe(c, "text", o); }
fn v488(c: &C<'_>) -> Option<V> { a::lida(c, "text") }
fn b488(c: &C<'_>) -> bool { a::lida(c, "text").is_some_and(|v| v.verdadeiro()) }
fn t489(c: &C<'_>, o: &mut String) { a::poe(c, "title_class", o); }
fn v489(c: &C<'_>) -> Option<V> { a::lida(c, "title_class") }
fn b489(c: &C<'_>) -> bool { a::lida(c, "title_class").is_some_and(|v| v.verdadeiro()) }
fn t490(c: &C<'_>, o: &mut String) { a::poe_ou(c, "title_size", "13", o); }
fn v490(c: &C<'_>) -> Option<V> { a::lida_ou(c, "title_size", "13") }
fn b490(c: &C<'_>) -> bool { a::lida_ou(c, "title_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t491(c: &C<'_>, o: &mut String) { a::poe_ou(c, "title_size", "16", o); }
fn v491(c: &C<'_>) -> Option<V> { a::lida_ou(c, "title_size", "16") }
fn b491(c: &C<'_>) -> bool { a::lida_ou(c, "title_size", "16").is_some_and(|v| v.verdadeiro()) }
fn t492(c: &C<'_>, o: &mut String) { a::poe(c, "titles", o); }
fn v492(c: &C<'_>) -> Option<V> { a::lida(c, "titles") }
fn b492(c: &C<'_>) -> bool { a::lida(c, "titles").is_some_and(|v| v.verdadeiro()) }
fn t493(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); }
fn v493(c: &C<'_>) -> Option<V> { a::lida(c, "title") }
fn b493(c: &C<'_>) -> bool { a::lida(c, "title").is_some_and(|v| v.verdadeiro()) }
fn t494(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); a::poe_ou(c, "slot_actions", "", o);  }
fn t495(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); a::poe(c, "subtitle", o);  }
fn t496(c: &C<'_>, o: &mut String) { a::poe(c, "tooltip_delay", o); }
fn v496(c: &C<'_>) -> Option<V> { a::lida(c, "tooltip_delay") }
fn b496(c: &C<'_>) -> bool { a::lida(c, "tooltip_delay").is_some_and(|v| v.verdadeiro()) }
fn t497(c: &C<'_>, o: &mut String) { a::poe_ou(c, "tooltip", "", o); }
fn v497(c: &C<'_>) -> Option<V> { a::lida_ou(c, "tooltip", "") }
fn b497(c: &C<'_>) -> bool { a::lida_ou(c, "tooltip", "").is_some_and(|v| v.verdadeiro()) }
fn t498(c: &C<'_>, o: &mut String) { a::poe(c, "tooltip", o); }
fn v498(c: &C<'_>) -> Option<V> { a::lida(c, "tooltip") }
fn b498(c: &C<'_>) -> bool { a::lida(c, "tooltip").is_some_and(|v| v.verdadeiro()) }
fn t499(c: &C<'_>, o: &mut String) { a::poe(c, "tracks", o); }
fn v499(c: &C<'_>) -> Option<V> { a::lida(c, "tracks") }
fn b499(c: &C<'_>) -> bool { a::lida(c, "tracks").is_some_and(|v| v.verdadeiro()) }
fn t500(c: &C<'_>, o: &mut String) { a::poe(c, "valid", o); }
fn v500(c: &C<'_>) -> Option<V> { a::lida(c, "valid") }
fn b500(c: &C<'_>) -> bool { a::lida(c, "valid").is_some_and(|v| v.verdadeiro()) }
fn t501(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "value_of", &[a::ler(c, "subtitle_style")], &[])).texto()); }
fn v501(c: &C<'_>) -> Option<V> { Some(a::chama(c, "value_of", &[a::ler(c, "subtitle_style")], &[])) }
fn b501(c: &C<'_>) -> bool { (a::chama(c, "value_of", &[a::ler(c, "subtitle_style")], &[])).verdadeiro() }
fn t502(c: &C<'_>, o: &mut String) { o.push_str(&(a::chama(c, "value_of", &[a::ler(c, "value")], &[])).texto()); }
fn v502(c: &C<'_>) -> Option<V> { Some(a::chama(c, "value_of", &[a::ler(c, "value")], &[])) }
fn b502(c: &C<'_>) -> bool { (a::chama(c, "value_of", &[a::ler(c, "value")], &[])).verdadeiro() }
fn t503(c: &C<'_>, o: &mut String) { o.push_str(&(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("outline")], &[])) { V::Nulo => V::Num(2.5f64), v => v }).texto()); }
fn v503(c: &C<'_>) -> Option<V> { Some(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("outline")], &[])) { V::Nulo => V::Num(2.5f64), v => v }) }
fn b503(c: &C<'_>) -> bool { (match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("outline")], &[])) { V::Nulo => V::Num(2.5f64), v => v }).verdadeiro() }
fn t504(c: &C<'_>, o: &mut String) { o.push_str(&(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("position")], &[])) { V::Nulo => V::Num(100.0f64), v => v }).texto()); }
fn v504(c: &C<'_>) -> Option<V> { Some(match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("position")], &[])) { V::Nulo => V::Num(100.0f64), v => v }) }
fn b504(c: &C<'_>) -> bool { (match (a::chama(c, "value_of", &[a::ler(c, "value"), a::txt("position")], &[])) { V::Nulo => V::Num(100.0f64), v => v }).verdadeiro() }
fn t505(c: &C<'_>, o: &mut String) { a::poe(c, "value", o); }
fn v505(c: &C<'_>) -> Option<V> { a::lida(c, "value") }
fn b505(c: &C<'_>) -> bool { a::lida(c, "value").is_some_and(|v| v.verdadeiro()) }
fn t506(c: &C<'_>, o: &mut String) { a::poe(c, "value", o); o.push_str(".bold");  }
fn t507(c: &C<'_>, o: &mut String) { a::poe(c, "value", o); o.push_str(".override");  }
fn t508(c: &C<'_>, o: &mut String) { a::poe_ou(c, "variant", "info", o); }
fn v508(c: &C<'_>) -> Option<V> { a::lida_ou(c, "variant", "info") }
fn b508(c: &C<'_>) -> bool { a::lida_ou(c, "variant", "info").is_some_and(|v| v.verdadeiro()) }
fn t509(c: &C<'_>, o: &mut String) { a::poe_ou(c, "variant", "primary", o); }
fn v509(c: &C<'_>) -> Option<V> { a::lida_ou(c, "variant", "primary") }
fn b509(c: &C<'_>) -> bool { a::lida_ou(c, "variant", "primary").is_some_and(|v| v.verdadeiro()) }
fn t510(c: &C<'_>, o: &mut String) { a::poe_ou(c, "virtualize", "0", o); }
fn v510(c: &C<'_>) -> Option<V> { a::lida_ou(c, "virtualize", "0") }
fn b510(c: &C<'_>) -> bool { a::lida_ou(c, "virtualize", "0").is_some_and(|v| v.verdadeiro()) }
fn t511(c: &C<'_>, o: &mut String) { a::poe(c, "volume", o); }
fn v511(c: &C<'_>) -> Option<V> { a::lida(c, "volume") }
fn b511(c: &C<'_>) -> bool { a::lida(c, "volume").is_some_and(|v| v.verdadeiro()) }
fn t512(c: &C<'_>, o: &mut String) { a::poe_ou(c, "width", "72", o); }
fn v512(c: &C<'_>) -> Option<V> { a::lida_ou(c, "width", "72") }
fn b512(c: &C<'_>) -> bool { a::lida_ou(c, "width", "72").is_some_and(|v| v.verdadeiro()) }
fn t513(c: &C<'_>, o: &mut String) { a::poe_ou(c, "width", "fill", o); }
fn v513(c: &C<'_>) -> Option<V> { a::lida_ou(c, "width", "fill") }
fn b513(c: &C<'_>) -> bool { a::lida_ou(c, "width", "fill").is_some_and(|v| v.verdadeiro()) }
fn t514(c: &C<'_>, o: &mut String) { a::poe(c, "width", o); }
fn v514(c: &C<'_>) -> Option<V> { a::lida(c, "width") }
fn b514(c: &C<'_>) -> bool { a::lida(c, "width").is_some_and(|v| v.verdadeiro()) }
fn t515(c: &C<'_>, o: &mut String) { o.push_str(&(V::Objeto("{}".to_string())).texto()); }
fn v515(c: &C<'_>) -> Option<V> { Some(V::Objeto("{}".to_string())) }
fn b515(c: &C<'_>) -> bool { (V::Objeto("{}".to_string())).verdadeiro() }
pub static TEXTOS: &[a::Texto] = &[
a::Texto { fonte: "__estado.{__inst}.faixas", texto: t0, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.filme", texto: t1, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.menu_ajustes", texto: t2, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.menu_audio", texto: t3, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.menu_legenda", texto: t4, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.menu_velocidade", texto: t5, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.parado", texto: t6, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.sob", texto: t7, valor: None, verdade: None },
a::Texto { fonte: "__estado.{__inst}.soltando", texto: t8, valor: None, verdade: None },
a::Texto { fonte: "accordion-body {body_class}", texto: t9, valor: None, verdade: None },
a::Texto { fonte: "accordion-head {head_class}", texto: t10, valor: None, verdade: None },
a::Texto { fonte: "accordion-mark {mark_class}", texto: t11, valor: None, verdade: None },
a::Texto { fonte: "accordion-sub {sub_class}", texto: t12, valor: None, verdade: None },
a::Texto { fonte: "alert alert-{variant|info}", texto: t13, valor: None, verdade: None },
a::Texto { fonte: "alert-description {description_class}", texto: t14, valor: None, verdade: None },
a::Texto { fonte: "alert-icon alert-icon-{variant|info}", texto: t15, valor: None, verdade: None },
a::Texto { fonte: "alert-title {title_class}", texto: t16, valor: None, verdade: None },
a::Texto { fonte: "app:{on_accept}", texto: t17, valor: None, verdade: None },
a::Texto { fonte: "app:{on_action}", texto: t18, valor: None, verdade: None },
a::Texto { fonte: "app:{on_click}", texto: t19, valor: None, verdade: None },
a::Texto { fonte: "app:{on_close}", texto: t20, valor: None, verdade: None },
a::Texto { fonte: "app:{on_destructive}", texto: t21, valor: None, verdade: None },
a::Texto { fonte: "app:{on_reject}", texto: t22, valor: None, verdade: None },
a::Texto { fonte: "app:{on_select}:{cmd.id}", texto: t23, valor: None, verdade: None },
a::Texto { fonte: "avatar-fallback {fallback_class}", texto: t24, valor: None, verdade: None },
a::Texto { fonte: "avatar-initials {initials_class}", texto: t25, valor: None, verdade: None },
a::Texto { fonte: "badge-text {text_class}", texto: t26, valor: None, verdade: None },
a::Texto { fonte: "bbox-accept {accept_class}", texto: t27, valor: None, verdade: None },
a::Texto { fonte: "bbox-destructive {destructive_class}", texto: t28, valor: None, verdade: None },
a::Texto { fonte: "bbox-reject {reject_class}", texto: t29, valor: None, verdade: None },
a::Texto { fonte: "card-subtitle {subtitle_class}", texto: t30, valor: None, verdade: None },
a::Texto { fonte: "chip-close {close_class}", texto: t31, valor: None, verdade: None },
a::Texto { fonte: "chip-label {label_class}", texto: t32, valor: None, verdade: None },
a::Texto { fonte: "command-hint {hint_class}", texto: t33, valor: None, verdade: None },
a::Texto { fonte: "command-item {item_class}", texto: t34, valor: None, verdade: None },
a::Texto { fonte: "commandlink-desc {desc_class}", texto: t35, valor: None, verdade: None },
a::Texto { fonte: "commandlink-title {title_class}", texto: t36, valor: None, verdade: None },
a::Texto { fonte: "dec:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t37, valor: None, verdade: None },
a::Texto { fonte: "dl-label {label_class}", texto: t38, valor: None, verdade: None },
a::Texto { fonte: "dl-value {value_class}", texto: t39, valor: None, verdade: None },
a::Texto { fonte: "drawer-panel {panel_class}", texto: t40, valor: None, verdade: None },
a::Texto { fonte: "edit:{value}", texto: t41, valor: None, verdade: None },
a::Texto { fonte: "edit:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t42, valor: None, verdade: None },
a::Texto { fonte: "field-description {description_class}", texto: t43, valor: None, verdade: None },
a::Texto { fonte: "field-error {error_class}", texto: t44, valor: None, verdade: None },
a::Texto { fonte: "field-label {label_class}", texto: t45, valor: None, verdade: None },
a::Texto { fonte: "fontselect-item fontselect-item-sel {item_class} {selected_class}", texto: t46, valor: None, verdade: None },
a::Texto { fonte: "fontselect-item {item_class}", texto: t47, valor: None, verdade: None },
a::Texto { fonte: "frame-box {box_class}", texto: t48, valor: None, verdade: None },
a::Texto { fonte: "frame-filled {box_class}", texto: t49, valor: None, verdade: None },
a::Texto { fonte: "groupbox-frame {frame_class}", texto: t50, valor: None, verdade: None },
a::Texto { fonte: "groupbox-title {title_class}", texto: t51, valor: None, verdade: None },
a::Texto { fonte: "inc:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t52, valor: None, verdade: None },
a::Texto { fonte: "inputgroup-addon {addon_class}", texto: t53, valor: None, verdade: None },
a::Texto { fonte: "kbd-text {text_class}", texto: t54, valor: None, verdade: None },
a::Texto { fonte: "liga:{value}|{on_change}|bold", texto: t55, valor: None, verdade: None },
a::Texto { fonte: "liga:{value}|{on_change}|override", texto: t56, valor: None, verdade: None },
a::Texto { fonte: "listview-item listview-item-sel {item_class} {selected_class}", texto: t57, valor: None, verdade: None },
a::Texto { fonte: "listview-item {item_class}", texto: t58, valor: None, verdade: None },
a::Texto { fonte: "listview-sub {sub_class}", texto: t59, valor: None, verdade: None },
a::Texto { fonte: "notification-dot {dot_class}", texto: t60, valor: None, verdade: None },
a::Texto { fonte: "only:{value}|{id}", texto: t61, valor: None, verdade: None },
a::Texto { fonte: "pick:{mode|single}|{value}|{it.id}", texto: t62, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{fam}", texto: t63, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{opt.id}", texto: t64, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{tab.id}", texto: t65, valor: None, verdade: None },
a::Texto { fonte: "player {class}", texto: t66, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"EUC-KR\") ? 'player-choice--on' : ''}", texto: t67, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"Shift_JIS\") ? 'player-choice--on' : ''}", texto: t68, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"auto\") ? 'player-choice--on' : ''}", texto: t69, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"gb18030\") ? 'player-choice--on' : ''}", texto: t70, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"windows-1250\") ? 'player-choice--on' : ''}", texto: t71, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"windows-1251\") ? 'player-choice--on' : ''}", texto: t72, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"windows-1252\") ? 'player-choice--on' : ''}", texto: t73, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"windows-1253\") ? 'player-choice--on' : ''}", texto: t74, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"windows-1254\") ? 'player-choice--on' : ''}", texto: t75, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"windows-1255\") ? 'player-choice--on' : ''}", texto: t76, valor: None, verdade: None },
a::Texto { fonte: "player-choice {(@f.encoding == \"windows-1256\") ? 'player-choice--on' : ''}", texto: t77, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@f.selected) ? 'player-item--on' : ''}", texto: t78, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 0.5) ? 'player-item--on' : ''}", texto: t79, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 0.75) ? 'player-item--on' : ''}", texto: t80, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 1) ? 'player-item--on' : ''}", texto: t81, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 1.25) ? 'player-item--on' : ''}", texto: t82, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 1.5) ? 'player-item--on' : ''}", texto: t83, valor: None, verdade: None },
a::Texto { fonte: "player-item {(@filme.speed == 2) ? 'player-item--on' : ''}", texto: t84, valor: None, verdade: None },
a::Texto { fonte: "player-item-text {(@f.selected) ? 'player-item-text--on' : ''}", texto: t85, valor: None, verdade: None },
a::Texto { fonte: "player-{name}", texto: t86, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|background|#000000", texto: t87, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|background|#00000000", texto: t88, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|background|#00000080", texto: t89, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|color|#7FD8FF", texto: t90, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|color|#8FE388", texto: t91, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|color|#BFBFBF", texto: t92, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|color|#FFB08A", texto: t93, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|color|#FFE55C", texto: t94, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|color|#FFFFFF", texto: t95, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|font|", texto: t96, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|font|mono", texto: t97, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|font|serif", texto: t98, valor: None, verdade: None },
a::Texto { fonte: "poe:{value}|{on_change}|font|{nome}", texto: t99, valor: None, verdade: None },
a::Texto { fonte: "sizegrip {grip_class}", texto: t100, valor: None, verdade: None },
a::Texto { fonte: "soma:{value}|{on_change}|outline|-0.5", texto: t101, valor: None, verdade: None },
a::Texto { fonte: "soma:{value}|{on_change}|outline|0.5", texto: t102, valor: None, verdade: None },
a::Texto { fonte: "soma:{value}|{on_change}|position|-5", texto: t103, valor: None, verdade: None },
a::Texto { fonte: "soma:{value}|{on_change}|position|5", texto: t104, valor: None, verdade: None },
a::Texto { fonte: "soma:{value}|{on_change}|size|-0.1", texto: t105, valor: None, verdade: None },
a::Texto { fonte: "soma:{value}|{on_change}|size|0.1", texto: t106, valor: None, verdade: None },
a::Texto { fonte: "spinbox-step {step_class}", texto: t107, valor: None, verdade: None },
a::Texto { fonte: "splash-panel {panel_class}", texto: t108, valor: None, verdade: None },
a::Texto { fonte: "stackview-page {page_class}", texto: t109, valor: None, verdade: None },
a::Texto { fonte: "statusbar {bar_class}", texto: t110, valor: None, verdade: None },
a::Texto { fonte: "statusbar-message {message_class}", texto: t111, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-choice {((value_of(@value, \"background\") ?? \"#00000000\") == \"#000000\") ? 'subtitlestyle-choice--on' : ''}", texto: t112, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-choice {((value_of(@value, \"background\") ?? \"#00000000\") == \"#00000000\") ? 'subtitlestyle-choice--on' : ''}", texto: t113, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-choice {((value_of(@value, \"background\") ?? \"#00000000\") == \"#00000080\") ? 'subtitlestyle-choice--on' : ''}", texto: t114, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-choice {((value_of(@value, \"font\") ?? \"\") == \"\") ? 'subtitlestyle-choice--on' : ''}", texto: t115, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-choice {((value_of(@value, \"font\") ?? \"\") == \"mono\") ? 'subtitlestyle-choice--on' : ''}", texto: t116, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-choice {((value_of(@value, \"font\") ?? \"\") == \"serif\") ? 'subtitlestyle-choice--on' : ''}", texto: t117, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-choice {(value_of(@value, \"font\") == @nome) ? 'subtitlestyle-choice--on' : ''}", texto: t118, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-color {((value_of(@value, \"color\") ?? \"#FFFFFF\") == \"#7FD8FF\") ? 'subtitlestyle-color--on' : ''}", texto: t119, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-color {((value_of(@value, \"color\") ?? \"#FFFFFF\") == \"#8FE388\") ? 'subtitlestyle-color--on' : ''}", texto: t120, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-color {((value_of(@value, \"color\") ?? \"#FFFFFF\") == \"#BFBFBF\") ? 'subtitlestyle-color--on' : ''}", texto: t121, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-color {((value_of(@value, \"color\") ?? \"#FFFFFF\") == \"#FFB08A\") ? 'subtitlestyle-color--on' : ''}", texto: t122, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-color {((value_of(@value, \"color\") ?? \"#FFFFFF\") == \"#FFE55C\") ? 'subtitlestyle-color--on' : ''}", texto: t123, valor: None, verdade: None },
a::Texto { fonte: "subtitlestyle-color {((value_of(@value, \"color\") ?? \"#FFFFFF\") == \"#FFFFFF\") ? 'subtitlestyle-color--on' : ''}", texto: t124, valor: None, verdade: None },
a::Texto { fonte: "tab tab-active {tab_class} {tab_active_class}", texto: t125, valor: None, verdade: None },
a::Texto { fonte: "tab {tab_class}", texto: t126, valor: None, verdade: None },
a::Texto { fonte: "tabs-page {page_class}", texto: t127, valor: None, verdade: None },
a::Texto { fonte: "toggle:{value}|{id}", texto: t128, valor: None, verdade: None },
a::Texto { fonte: "toolbar {bar_class}", texto: t129, valor: None, verdade: None },
a::Texto { fonte: "toolbutton-icon {icon_class}", texto: t130, valor: None, verdade: None },
a::Texto { fonte: "toolbutton-label {label_class}", texto: t131, valor: None, verdade: None },
a::Texto { fonte: "video:add_subtitle:{@name}", texto: t132, valor: None, verdade: None },
a::Texto { fonte: "video:next_audio:{@name}", texto: t133, valor: None, verdade: None },
a::Texto { fonte: "video:open_subtitle:{@name}", texto: t134, valor: None, verdade: None },
a::Texto { fonte: "video:pause:{@name}", texto: t135, valor: None, verdade: None },
a::Texto { fonte: "video:play:{@name}", texto: t136, valor: None, verdade: None },
a::Texto { fonte: "video:seek:{@name}", texto: t137, valor: None, verdade: None },
a::Texto { fonte: "video:select:{@name}:{\"audio\"}:{@f.id}", texto: t138, valor: None, verdade: None },
a::Texto { fonte: "video:select:{@name}:{\"subtitles\"}", texto: t139, valor: None, verdade: None },
a::Texto { fonte: "video:select:{@name}:{\"subtitles\"}:{@f.id}", texto: t140, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{-5}", texto: t141, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{-600}", texto: t142, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{-60}", texto: t143, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{5}", texto: t144, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{600}", texto: t145, valor: None, verdade: None },
a::Texto { fonte: "video:skip:{@name}:{60}", texto: t146, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{0.5}", texto: t147, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{0.75}", texto: t148, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{1.25}", texto: t149, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{1.5}", texto: t150, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{1}", texto: t151, valor: None, verdade: None },
a::Texto { fonte: "video:speed:{@name}:{2}", texto: t152, valor: None, verdade: None },
a::Texto { fonte: "video:speed_by:{@name}:{-1}", texto: t153, valor: None, verdade: None },
a::Texto { fonte: "video:speed_by:{@name}:{1}", texto: t154, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_delay_by:{@name}:{-0.1}", texto: t155, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_delay_by:{@name}:{-1}", texto: t156, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_delay_by:{@name}:{-5}", texto: t157, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_delay_by:{@name}:{0.1}", texto: t158, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_delay_by:{@name}:{1}", texto: t159, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_delay_by:{@name}:{5}", texto: t160, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"EUC-KR\"}", texto: t161, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"Shift_JIS\"}", texto: t162, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"auto\"}", texto: t163, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"gb18030\"}", texto: t164, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"windows-1250\"}", texto: t165, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"windows-1251\"}", texto: t166, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"windows-1252\"}", texto: t167, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"windows-1253\"}", texto: t168, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"windows-1254\"}", texto: t169, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"windows-1255\"}", texto: t170, valor: None, verdade: None },
a::Texto { fonte: "video:subtitle_encoding:{@name}:{\"windows-1256\"}", texto: t171, valor: None, verdade: None },
a::Texto { fonte: "video:toggle:{@name}", texto: t172, valor: None, verdade: None },
a::Texto { fonte: "video:toggle_mute:{@name}", texto: t173, valor: None, verdade: None },
a::Texto { fonte: "video:toggle_subtitles:{@name}", texto: t174, valor: None, verdade: None },
a::Texto { fonte: "video:volume:{@name}", texto: t175, valor: None, verdade: None },
a::Texto { fonte: "video:volume_by:{@name}:{-0.05}", texto: t176, valor: None, verdade: None },
a::Texto { fonte: "video:volume_by:{@name}:{0.05}", texto: t177, valor: None, verdade: None },
a::Texto { fonte: "window:resize:{corner|se}", texto: t178, valor: None, verdade: None },
a::Texto { fonte: "window:toggle_fullscreen:{\"player-@name\"}", texto: t179, valor: None, verdade: None },
a::Texto { fonte: "zera:{value}|{on_change}", texto: t180, valor: None, verdade: None },
a::Texto { fonte: "{!@parado && (@title || @slot_top)}", texto: t181, valor: Some(v181), verdade: Some(b181) },
a::Texto { fonte: "{!@parado && @filme.status != \"error\"}", texto: t182, valor: Some(v182), verdade: Some(b182) },
a::Texto { fonte: "{\"audio\" in @features && len(@faixas.audio) > 1}", texto: t183, valor: Some(v183), verdade: Some(b183) },
a::Texto { fonte: "{\"fullscreen\" in @features}", texto: t184, valor: Some(v184), verdade: Some(b184) },
a::Texto { fonte: "{\"play\" in @features}", texto: t185, valor: Some(v185), verdade: Some(b185) },
a::Texto { fonte: "{\"settings\" in @features}", texto: t186, valor: Some(v186), verdade: Some(b186) },
a::Texto { fonte: "{\"speed\" in @features}", texto: t187, valor: Some(v187), verdade: Some(b187) },
a::Texto { fonte: "{\"subtitles\" in @features}", texto: t188, valor: Some(v188), verdade: Some(b188) },
a::Texto { fonte: "{\"time\" in @features}", texto: t189, valor: Some(v189), verdade: Some(b189) },
a::Texto { fonte: "{\"volume\" in @features}", texto: t190, valor: Some(v190), verdade: Some(b190) },
a::Texto { fonte: "{@app.glacier_window_fullscreen ? \"glacier:exit-fullscreen\" : \"glacier:fullscreen\"}", texto: t191, valor: Some(v191), verdade: Some(b191) },
a::Texto { fonte: "{@app.glacier_window_fullscreen ? t(\"glacier.player.exit_fullscreen\") : t(\"glacier.player.fullscreen\")}", texto: t192, valor: Some(v192), verdade: Some(b192) },
a::Texto { fonte: "{@app.glacier_window_fullscreen}", texto: t193, valor: Some(v193), verdade: Some(b193) },
a::Texto { fonte: "{@buffered is not empty ? @buffered : @filme.buffered}", texto: t194, valor: Some(v194), verdade: Some(b194) },
a::Texto { fonte: "{@f.selected && @f.encoding}", texto: t195, valor: Some(v195), verdade: Some(b195) },
a::Texto { fonte: "{@f.title ? \"@f.title @f.lang\" : (@f.lang ? @f.lang : t(\"glacier.player.track\", n = @f.id))}", texto: t196, valor: Some(v196), verdade: Some(b196) },
a::Texto { fonte: "{@filme.duration > 0}", texto: t197, valor: Some(v197), verdade: Some(b197) },
a::Texto { fonte: "{@filme.muted ? 0 : @filme.volume}", texto: t198, valor: Some(v198), verdade: Some(b198) },
a::Texto { fonte: "{@filme.muted ? t(\"glacier.player.muted\") : percent(@filme.volume)}", texto: t199, valor: Some(v199), verdade: Some(b199) },
a::Texto { fonte: "{@filme.muted ? t(\"glacier.player.unmute\") : t(\"glacier.player.mute\")}", texto: t200, valor: Some(v200), verdade: Some(b200) },
a::Texto { fonte: "{@filme.muted || @filme.volume == 0 ? \"glacier:muted\" : \"glacier:volume\"}", texto: t201, valor: Some(v201), verdade: Some(b201) },
a::Texto { fonte: "{@filme.notice}", texto: t202, valor: Some(v202), verdade: Some(b202) },
a::Texto { fonte: "{@filme.notice} ", texto: t203, valor: None, verdade: None },
a::Texto { fonte: "{@filme.speed}×", texto: t204, valor: None, verdade: None },
a::Texto { fonte: "{@filme.status == \"ended\"}", texto: t205, valor: Some(v205), verdade: Some(b205) },
a::Texto { fonte: "{@filme.status == \"error\"}", texto: t206, valor: Some(v206), verdade: Some(b206) },
a::Texto { fonte: "{@filme.status == \"loading\" || @filme.status == \"buffering\"}", texto: t207, valor: Some(v207), verdade: Some(b207) },
a::Texto { fonte: "{@filme.status == \"paused\"}", texto: t208, valor: Some(v208), verdade: Some(b208) },
a::Texto { fonte: "{@filme.status == \"playing\" && !@parado}", texto: t209, valor: Some(v209), verdade: Some(b209) },
a::Texto { fonte: "{@filme.status in [\"playing\", \"buffering\"]}", texto: t210, valor: Some(v210), verdade: Some(b210) },
a::Texto { fonte: "{@filme.status in [\"playing\", \"paused\"] ? \"@filme.muted @filme.volume\" : \"\"}", texto: t211, valor: Some(v211), verdade: Some(b211) },
a::Texto { fonte: "{@filme.status in [\"playing\", \"paused\"] ? @filme.speed : \"\"}", texto: t212, valor: Some(v212), verdade: Some(b212) },
a::Texto { fonte: "{@filme.status in [\"playing\", \"paused\"] ? @filme.subtitle_delay : \"\"}", texto: t213, valor: Some(v213), verdade: Some(b213) },
a::Texto { fonte: "{@filme.subtitle_delay != 0 || @faixas.subtitles is not empty}", texto: t214, valor: Some(v214), verdade: Some(b214) },
a::Texto { fonte: "{@filme.subtitle_delay} s", texto: t215, valor: None, verdade: None },
a::Texto { fonte: "{@fonts}", texto: t216, valor: Some(v216), verdade: Some(b216) },
a::Texto { fonte: "{@hold || @filme.status != \"playing\" || @menu_velocidade || @menu_audio || @menu_legenda || @menu_ajustes}", texto: t217, valor: Some(v217), verdade: Some(b217) },
a::Texto { fonte: "{@menu_ajustes ? \"\" : t(\"glacier.player.settings\")}", texto: t218, valor: Some(v218), verdade: Some(b218) },
a::Texto { fonte: "{@menu_audio ? \"\" : t(\"glacier.player.audio\")}", texto: t219, valor: Some(v219), verdade: Some(b219) },
a::Texto { fonte: "{@menu_legenda ? \"\" : t(\"glacier.player.subtitles\")}", texto: t220, valor: Some(v220), verdade: Some(b220) },
a::Texto { fonte: "{@menu_velocidade ? \"\" : t(\"glacier.player.speed\")}", texto: t221, valor: Some(v221), verdade: Some(b221) },
a::Texto { fonte: "{@parado ? 0 : @subtitle_inset}", texto: t222, valor: Some(v222), verdade: Some(b222) },
a::Texto { fonte: "{@sample == true ? t(\"glacier.player.style.sample\") : @sample}", texto: t223, valor: Some(v223), verdade: Some(b223) },
a::Texto { fonte: "{@sample}", texto: t224, valor: Some(v224), verdade: Some(b224) },
a::Texto { fonte: "{@shortcuts}", texto: t225, valor: Some(v225), verdade: Some(b225) },
a::Texto { fonte: "{@slot_controls}", texto: t226, valor: Some(v226), verdade: Some(b226) },
a::Texto { fonte: "{@soltando}", texto: t227, valor: Some(v227), verdade: Some(b227) },
a::Texto { fonte: "{__dialog.decimals|0}", texto: t228, valor: Some(v228), verdade: Some(b228) },
a::Texto { fonte: "{__dialog.indeterminado|Trabalhando…}", texto: t229, valor: Some(v229), verdade: Some(b229) },
a::Texto { fonte: "{__dialog.kind}", texto: t230, valor: Some(v230), verdade: Some(b230) },
a::Texto { fonte: "{__dialog.label}", texto: t231, valor: Some(v231), verdade: Some(b231) },
a::Texto { fonte: "{__dialog.max|100}", texto: t232, valor: Some(v232), verdade: Some(b232) },
a::Texto { fonte: "{__dialog.min|0}", texto: t233, valor: Some(v233), verdade: Some(b233) },
a::Texto { fonte: "{__dialog.pct}", texto: t234, valor: Some(v234), verdade: Some(b234) },
a::Texto { fonte: "{__dialog.placeholder}", texto: t235, valor: Some(v235), verdade: Some(b235) },
a::Texto { fonte: "{__dialog.size|16}", texto: t236, valor: Some(v236), verdade: Some(b236) },
a::Texto { fonte: "{__dialog.size|220}", texto: t237, valor: Some(v237), verdade: Some(b237) },
a::Texto { fonte: "{__dialog.step|1}", texto: t238, valor: Some(v238), verdade: Some(b238) },
a::Texto { fonte: "{__dialog.value}", texto: t239, valor: Some(v239), verdade: Some(b239) },
a::Texto { fonte: "{accept}", texto: t240, valor: Some(v240), verdade: Some(b240) },
a::Texto { fonte: "{action_class}", texto: t241, valor: Some(v241), verdade: Some(b241) },
a::Texto { fonte: "{actions_class}", texto: t242, valor: Some(v242), verdade: Some(b242) },
a::Texto { fonte: "{action|}", texto: t243, valor: Some(v243), verdade: Some(b243) },
a::Texto { fonte: "{action}", texto: t244, valor: Some(v244), verdade: Some(b244) },
a::Texto { fonte: "{active_bold|true}", texto: t245, valor: Some(v245), verdade: Some(b245) },
a::Texto { fonte: "{active}", texto: t246, valor: Some(v246), verdade: Some(b246) },
a::Texto { fonte: "{align_y|center}", texto: t247, valor: Some(v247), verdade: Some(b247) },
a::Texto { fonte: "{anchor|top-right}", texto: t248, valor: Some(v248), verdade: Some(b248) },
a::Texto { fonte: "{audio_lang}", texto: t249, valor: Some(v249), verdade: Some(b249) },
a::Texto { fonte: "{autoplay}", texto: t250, valor: Some(v250), verdade: Some(b250) },
a::Texto { fonte: "{back_label}", texto: t251, valor: Some(v251), verdade: Some(b251) },
a::Texto { fonte: "{background}", texto: t252, valor: Some(v252), verdade: Some(b252) },
a::Texto { fonte: "{badge_bg}", texto: t253, valor: Some(v253), verdade: Some(b253) },
a::Texto { fonte: "{badge_fg}", texto: t254, valor: Some(v254), verdade: Some(b254) },
a::Texto { fonte: "{badge_size|13}", texto: t255, valor: Some(v255), verdade: Some(b255) },
a::Texto { fonte: "{badge_text|Badge}", texto: t256, valor: Some(v256), verdade: Some(b256) },
a::Texto { fonte: "{bg}", texto: t257, valor: Some(v257), verdade: Some(b257) },
a::Texto { fonte: "{body_class}", texto: t258, valor: Some(v258), verdade: Some(b258) },
a::Texto { fonte: "{button_class}", texto: t259, valor: Some(v259), verdade: Some(b259) },
a::Texto { fonte: "{cancel_label}", texto: t260, valor: Some(v260), verdade: Some(b260) },
a::Texto { fonte: "{class}", texto: t261, valor: Some(v261), verdade: Some(b261) },
a::Texto { fonte: "{cmd.hint|}", texto: t262, valor: Some(v262), verdade: Some(b262) },
a::Texto { fonte: "{cmd.hint}", texto: t263, valor: Some(v263), verdade: Some(b263) },
a::Texto { fonte: "{cmd.label}", texto: t264, valor: Some(v264), verdade: Some(b264) },
a::Texto { fonte: "{cmd.label} {cmd.hint|} {cmd.keywords|}", texto: t265, valor: None, verdade: None },
a::Texto { fonte: "{cmd.shortcut|}", texto: t266, valor: Some(v266), verdade: Some(b266) },
a::Texto { fonte: "{cmd.shortcut}", texto: t267, valor: Some(v267), verdade: Some(b267) },
a::Texto { fonte: "{color|#45475A}", texto: t268, valor: Some(v268), verdade: Some(b268) },
a::Texto { fonte: "{content_class}", texto: t269, valor: Some(v269), verdade: Some(b269) },
a::Texto { fonte: "{corner|se}", texto: t270, valor: Some(v270), verdade: Some(b270) },
a::Texto { fonte: "{dec_text|−}", texto: t271, valor: Some(v271), verdade: Some(b271) },
a::Texto { fonte: "{dec_text|▾}", texto: t272, valor: Some(v272), verdade: Some(b272) },
a::Texto { fonte: "{description|}", texto: t273, valor: Some(v273), verdade: Some(b273) },
a::Texto { fonte: "{description}", texto: t274, valor: Some(v274), verdade: Some(b274) },
a::Texto { fonte: "{destructive}", texto: t275, valor: Some(v275), verdade: Some(b275) },
a::Texto { fonte: "{disabled|false}", texto: t276, valor: Some(v276), verdade: Some(b276) },
a::Texto { fonte: "{divider|true}", texto: t277, valor: Some(v277), verdade: Some(b277) },
a::Texto { fonte: "{duration(@filme.position)}", texto: t278, valor: Some(v278), verdade: Some(b278) },
a::Texto { fonte: "{duration(@filme.position)} / {duration(@filme.duration)}", texto: t279, valor: None, verdade: None },
a::Texto { fonte: "{duration(@sob)}", texto: t280, valor: Some(v280), verdade: Some(b280) },
a::Texto { fonte: "{duration|180}", texto: t281, valor: Some(v281), verdade: Some(b281) },
a::Texto { fonte: "{error|}", texto: t282, valor: Some(v282), verdade: Some(b282) },
a::Texto { fonte: "{error}", texto: t283, valor: Some(v283), verdade: Some(b283) },
a::Texto { fonte: "{f.forced}", texto: t284, valor: Some(v284), verdade: Some(b284) },
a::Texto { fonte: "{fam}", texto: t285, valor: Some(v285), verdade: Some(b285) },
a::Texto { fonte: "{fg}", texto: t286, valor: Some(v286), verdade: Some(b286) },
a::Texto { fonte: "{field_class}", texto: t287, valor: Some(v287), verdade: Some(b287) },
a::Texto { fonte: "{filme.duration}", texto: t288, valor: Some(v288), verdade: Some(b288) },
a::Texto { fonte: "{filme.notice}", texto: t289, valor: Some(v289), verdade: Some(b289) },
a::Texto { fonte: "{filme.position}", texto: t290, valor: Some(v290), verdade: Some(b290) },
a::Texto { fonte: "{filter}", texto: t291, valor: Some(v291), verdade: Some(b291) },
a::Texto { fonte: "{finish_label}", texto: t292, valor: Some(v292), verdade: Some(b292) },
a::Texto { fonte: "{fit}", texto: t293, valor: Some(v293), verdade: Some(b293) },
a::Texto { fonte: "{flat|false}", texto: t294, valor: Some(v294), verdade: Some(b294) },
a::Texto { fonte: "{footer_class}", texto: t295, valor: Some(v295), verdade: Some(b295) },
a::Texto { fonte: "{form_control}", texto: t296, valor: Some(v296), verdade: Some(b296) },
a::Texto { fonte: "{gestures}", texto: t297, valor: Some(v297), verdade: Some(b297) },
a::Texto { fonte: "{glyph_class}", texto: t298, valor: Some(v298), verdade: Some(b298) },
a::Texto { fonte: "{glyph_size|11}", texto: t299, valor: Some(v299), verdade: Some(b299) },
a::Texto { fonte: "{glyph_size|15}", texto: t300, valor: Some(v300), verdade: Some(b300) },
a::Texto { fonte: "{head_padding|9 12}", texto: t301, valor: Some(v301), verdade: Some(b301) },
a::Texto { fonte: "{header_class}", texto: t302, valor: Some(v302), verdade: Some(b302) },
a::Texto { fonte: "{header|true}", texto: t303, valor: Some(v303), verdade: Some(b303) },
a::Texto { fonte: "{height|16}", texto: t304, valor: Some(v304), verdade: Some(b304) },
a::Texto { fonte: "{height|220}", texto: t305, valor: Some(v305), verdade: Some(b305) },
a::Texto { fonte: "{height|240}", texto: t306, valor: Some(v306), verdade: Some(b306) },
a::Texto { fonte: "{height|fill}", texto: t307, valor: Some(v307), verdade: Some(b307) },
a::Texto { fonte: "{height}", texto: t308, valor: Some(v308), verdade: Some(b308) },
a::Texto { fonte: "{hide_after}", texto: t309, valor: Some(v309), verdade: Some(b309) },
a::Texto { fonte: "{icon_color}", texto: t310, valor: Some(v310), verdade: Some(b310) },
a::Texto { fonte: "{icon_size|16}", texto: t311, valor: Some(v311), verdade: Some(b311) },
a::Texto { fonte: "{icon_src}", texto: t312, valor: Some(v312), verdade: Some(b312) },
a::Texto { fonte: "{icon|}", texto: t313, valor: Some(v313), verdade: Some(b313) },
a::Texto { fonte: "{icon|●}", texto: t314, valor: Some(v314), verdade: Some(b314) },
a::Texto { fonte: "{icon}", texto: t315, valor: Some(v315), verdade: Some(b315) },
a::Texto { fonte: "{id}", texto: t316, valor: Some(v316), verdade: Some(b316) },
a::Texto { fonte: "{image_class}", texto: t317, valor: Some(v317), verdade: Some(b317) },
a::Texto { fonte: "{inc_text|+}", texto: t318, valor: Some(v318), verdade: Some(b318) },
a::Texto { fonte: "{inc_text|▴}", texto: t319, valor: Some(v319), verdade: Some(b319) },
a::Texto { fonte: "{initials|?}", texto: t320, valor: Some(v320), verdade: Some(b320) },
a::Texto { fonte: "{input_class}", texto: t321, valor: Some(v321), verdade: Some(b321) },
a::Texto { fonte: "{it.id}", texto: t322, valor: Some(v322), verdade: Some(b322) },
a::Texto { fonte: "{it.label}", texto: t323, valor: Some(v323), verdade: Some(b323) },
a::Texto { fonte: "{it.sub}", texto: t324, valor: Some(v324), verdade: Some(b324) },
a::Texto { fonte: "{items|__fonts}", texto: t325, valor: Some(v325), verdade: Some(b325) },
a::Texto { fonte: "{items}", texto: t326, valor: Some(v326), verdade: Some(b326) },
a::Texto { fonte: "{keep_awake}", texto: t327, valor: Some(v327), verdade: Some(b327) },
a::Texto { fonte: "{keys}", texto: t328, valor: Some(v328), verdade: Some(b328) },
a::Texto { fonte: "{label_class}", texto: t329, valor: Some(v329), verdade: Some(b329) },
a::Texto { fonte: "{label_position|top}", texto: t330, valor: Some(v330), verdade: Some(b330) },
a::Texto { fonte: "{label_width|140}", texto: t331, valor: Some(v331), verdade: Some(b331) },
a::Texto { fonte: "{label|}{slot_aside|}", texto: t332, valor: None, verdade: None },
a::Texto { fonte: "{label}", texto: t333, valor: Some(v333), verdade: Some(b333) },
a::Texto { fonte: "{label} {caret|▾}", texto: t334, valor: None, verdade: None },
a::Texto { fonte: "{layout|column}", texto: t335, valor: Some(v335), verdade: Some(b335) },
a::Texto { fonte: "{layout|horizontal}", texto: t336, valor: Some(v336), verdade: Some(b336) },
a::Texto { fonte: "{layout|icon}", texto: t337, valor: Some(v337), verdade: Some(b337) },
a::Texto { fonte: "{layout|stacked}", texto: t338, valor: Some(v338), verdade: Some(b338) },
a::Texto { fonte: "{list_class}", texto: t339, valor: Some(v339), verdade: Some(b339) },
a::Texto { fonte: "{loop}", texto: t340, valor: Some(v340), verdade: Some(b340) },
a::Texto { fonte: "{max_height|320}", texto: t341, valor: Some(v341), verdade: Some(b341) },
a::Texto { fonte: "{max_render_height}", texto: t342, valor: Some(v342), verdade: Some(b342) },
a::Texto { fonte: "{message}", texto: t343, valor: Some(v343), verdade: Some(b343) },
a::Texto { fonte: "{mode|single}", texto: t344, valor: Some(v344), verdade: Some(b344) },
a::Texto { fonte: "{msg|}", texto: t345, valor: Some(v345), verdade: Some(b345) },
a::Texto { fonte: "{muted}", texto: t346, valor: Some(v346), verdade: Some(b346) },
a::Texto { fonte: "{name}", texto: t347, valor: Some(v347), verdade: Some(b347) },
a::Texto { fonte: "{network}", texto: t348, valor: Some(v348), verdade: Some(b348) },
a::Texto { fonte: "{next_label}", texto: t349, valor: Some(v349), verdade: Some(b349) },
a::Texto { fonte: "{nome}", texto: t350, valor: Some(v350), verdade: Some(b350) },
a::Texto { fonte: "{on_cancel}", texto: t351, valor: Some(v351), verdade: Some(b351) },
a::Texto { fonte: "{on_click}", texto: t352, valor: Some(v352), verdade: Some(b352) },
a::Texto { fonte: "{on_close}", texto: t353, valor: Some(v353), verdade: Some(b353) },
a::Texto { fonte: "{on_ended}", texto: t354, valor: Some(v354), verdade: Some(b354) },
a::Texto { fonte: "{on_error}", texto: t355, valor: Some(v355), verdade: Some(b355) },
a::Texto { fonte: "{on_finish}", texto: t356, valor: Some(v356), verdade: Some(b356) },
a::Texto { fonte: "{on_ready}", texto: t357, valor: Some(v357), verdade: Some(b357) },
a::Texto { fonte: "{on_remove}", texto: t358, valor: Some(v358), verdade: Some(b358) },
a::Texto { fonte: "{on_subtitle_style}", texto: t359, valor: Some(v359), verdade: Some(b359) },
a::Texto { fonte: "{on_tracks}", texto: t360, valor: Some(v360), verdade: Some(b360) },
a::Texto { fonte: "{open}", texto: t361, valor: Some(v361), verdade: Some(b361) },
a::Texto { fonte: "{opt.id}", texto: t362, valor: Some(v362), verdade: Some(b362) },
a::Texto { fonte: "{opt.label}", texto: t363, valor: Some(v363), verdade: Some(b363) },
a::Texto { fonte: "{option_class}", texto: t364, valor: Some(v364), verdade: Some(b364) },
a::Texto { fonte: "{options_class}", texto: t365, valor: Some(v365), verdade: Some(b365) },
a::Texto { fonte: "{order|}", texto: t366, valor: Some(v366), verdade: Some(b366) },
a::Texto { fonte: "{padding|0}", texto: t367, valor: Some(v367), verdade: Some(b367) },
a::Texto { fonte: "{padding|12}", texto: t368, valor: Some(v368), verdade: Some(b368) },
a::Texto { fonte: "{padding|16}", texto: t369, valor: Some(v369), verdade: Some(b369) },
a::Texto { fonte: "{padding|4 10}", texto: t370, valor: Some(v370), verdade: Some(b370) },
a::Texto { fonte: "{padding|6 8}", texto: t371, valor: Some(v371), verdade: Some(b371) },
a::Texto { fonte: "{padding|7 14}", texto: t372, valor: Some(v372), verdade: Some(b372) },
a::Texto { fonte: "{padding|8 12}", texto: t373, valor: Some(v373), verdade: Some(b373) },
a::Texto { fonte: "{padding|8 16}", texto: t374, valor: Some(v374), verdade: Some(b374) },
a::Texto { fonte: "{padding|8 2}", texto: t375, valor: Some(v375), verdade: Some(b375) },
a::Texto { fonte: "{page_spacing|12}", texto: t376, valor: Some(v376), verdade: Some(b376) },
a::Texto { fonte: "{par.label}", texto: t377, valor: Some(v377), verdade: Some(b377) },
a::Texto { fonte: "{par.value|}", texto: t378, valor: Some(v378), verdade: Some(b378) },
a::Texto { fonte: "{par.value}", texto: t379, valor: Some(v379), verdade: Some(b379) },
a::Texto { fonte: "{percent(value_of(@value, \"size\") ?? 1)}", texto: t380, valor: Some(v380), verdade: Some(b380) },
a::Texto { fonte: "{placeholder|Digite um comando…}", texto: t381, valor: Some(v381), verdade: Some(b381) },
a::Texto { fonte: "{placeholder}", texto: t382, valor: Some(v382), verdade: Some(b382) },
a::Texto { fonte: "{poster}", texto: t383, valor: Some(v383), verdade: Some(b383) },
a::Texto { fonte: "{prefix|}", texto: t384, valor: Some(v384), verdade: Some(b384) },
a::Texto { fonte: "{prefix}", texto: t385, valor: Some(v385), verdade: Some(b385) },
a::Texto { fonte: "{preview}", texto: t386, valor: Some(v386), verdade: Some(b386) },
a::Texto { fonte: "{radius|4}", texto: t387, valor: Some(v387), verdade: Some(b387) },
a::Texto { fonte: "{reject}", texto: t388, valor: Some(v388), verdade: Some(b388) },
a::Texto { fonte: "{required|false}", texto: t389, valor: Some(v389), verdade: Some(b389) },
a::Texto { fonte: "{row_class}", texto: t390, valor: Some(v390), verdade: Some(b390) },
a::Texto { fonte: "{rules|}", texto: t391, valor: Some(v391), verdade: Some(b391) },
a::Texto { fonte: "{selected}", texto: t392, valor: Some(v392), verdade: Some(b392) },
a::Texto { fonte: "{shape|box}", texto: t393, valor: Some(v393), verdade: Some(b393) },
a::Texto { fonte: "{show|true}", texto: t394, valor: Some(v394), verdade: Some(b394) },
a::Texto { fonte: "{size|10}", texto: t395, valor: Some(v395), verdade: Some(b395) },
a::Texto { fonte: "{size|12}", texto: t396, valor: Some(v396), verdade: Some(b396) },
a::Texto { fonte: "{size|13}", texto: t397, valor: Some(v397), verdade: Some(b397) },
a::Texto { fonte: "{size|14}", texto: t398, valor: Some(v398), verdade: Some(b398) },
a::Texto { fonte: "{size|15}", texto: t399, valor: Some(v399), verdade: Some(b399) },
a::Texto { fonte: "{size|240}", texto: t400, valor: Some(v400), verdade: Some(b400) },
a::Texto { fonte: "{size|40}", texto: t401, valor: Some(v401), verdade: Some(b401) },
a::Texto { fonte: "{slot_actions|false}", texto: t402, valor: Some(v402), verdade: Some(b402) },
a::Texto { fonte: "{slot_aside|false}", texto: t403, valor: Some(v403), verdade: Some(b403) },
a::Texto { fonte: "{slot_footer|false}", texto: t404, valor: Some(v404), verdade: Some(b404) },
a::Texto { fonte: "{slot_prefix|false}", texto: t405, valor: Some(v405), verdade: Some(b405) },
a::Texto { fonte: "{slot_suffix|false}", texto: t406, valor: Some(v406), verdade: Some(b406) },
a::Texto { fonte: "{spacing|10}", texto: t407, valor: Some(v407), verdade: Some(b407) },
a::Texto { fonte: "{spacing|12}", texto: t408, valor: Some(v408), verdade: Some(b408) },
a::Texto { fonte: "{spacing|14}", texto: t409, valor: Some(v409), verdade: Some(b409) },
a::Texto { fonte: "{spacing|16}", texto: t410, valor: Some(v410), verdade: Some(b410) },
a::Texto { fonte: "{spacing|2}", texto: t411, valor: Some(v411), verdade: Some(b411) },
a::Texto { fonte: "{spacing|4}", texto: t412, valor: Some(v412), verdade: Some(b412) },
a::Texto { fonte: "{spacing|6}", texto: t413, valor: Some(v413), verdade: Some(b413) },
a::Texto { fonte: "{spacing|8}", texto: t414, valor: Some(v414), verdade: Some(b414) },
a::Texto { fonte: "{speed}", texto: t415, valor: Some(v415), verdade: Some(b415) },
a::Texto { fonte: "{src}", texto: t416, valor: Some(v416), verdade: Some(b416) },
a::Texto { fonte: "{start}", texto: t417, valor: Some(v417), verdade: Some(b417) },
a::Texto { fonte: "{state}", texto: t418, valor: Some(v418), verdade: Some(b418) },
a::Texto { fonte: "{steps}", texto: t419, valor: Some(v419), verdade: Some(b419) },
a::Texto { fonte: "{subtitle_delay}", texto: t420, valor: Some(v420), verdade: Some(b420) },
a::Texto { fonte: "{subtitle_encoding}", texto: t421, valor: Some(v421), verdade: Some(b421) },
a::Texto { fonte: "{subtitle_lang}", texto: t422, valor: Some(v422), verdade: Some(b422) },
a::Texto { fonte: "{subtitle_sidecar}", texto: t423, valor: Some(v423), verdade: Some(b423) },
a::Texto { fonte: "{subtitle_size|13}", texto: t424, valor: Some(v424), verdade: Some(b424) },
a::Texto { fonte: "{subtitle_style}", texto: t425, valor: Some(v425), verdade: Some(b425) },
a::Texto { fonte: "{subtitles}", texto: t426, valor: Some(v426), verdade: Some(b426) },
a::Texto { fonte: "{subtitle}", texto: t427, valor: Some(v427), verdade: Some(b427) },
a::Texto { fonte: "{sub}", texto: t428, valor: Some(v428), verdade: Some(b428) },
a::Texto { fonte: "{suffix|}", texto: t429, valor: Some(v429), verdade: Some(b429) },
a::Texto { fonte: "{suffix}", texto: t430, valor: Some(v430), verdade: Some(b430) },
a::Texto { fonte: "{t(\"glacier.player.audio\")}", texto: t431, valor: Some(v431), verdade: Some(b431) },
a::Texto { fonte: "{t(\"glacier.player.delay\")}", texto: t432, valor: Some(v432), verdade: Some(b432) },
a::Texto { fonte: "{t(\"glacier.player.delay_less\")}", texto: t433, valor: Some(v433), verdade: Some(b433) },
a::Texto { fonte: "{t(\"glacier.player.delay_more\")}", texto: t434, valor: Some(v434), verdade: Some(b434) },
a::Texto { fonte: "{t(\"glacier.player.delay_note\", n = @filme.subtitle_delay)}", texto: t435, valor: Some(v435), verdade: Some(b435) },
a::Texto { fonte: "{t(\"glacier.player.drop_subtitle\")}", texto: t436, valor: Some(v436), verdade: Some(b436) },
a::Texto { fonte: "{t(\"glacier.player.encoding\")}", texto: t437, valor: Some(v437), verdade: Some(b437) },
a::Texto { fonte: "{t(\"glacier.player.encodings.arabic\")}", texto: t438, valor: Some(v438), verdade: Some(b438) },
a::Texto { fonte: "{t(\"glacier.player.encodings.auto\")}", texto: t439, valor: Some(v439), verdade: Some(b439) },
a::Texto { fonte: "{t(\"glacier.player.encodings.central\")}", texto: t440, valor: Some(v440), verdade: Some(b440) },
a::Texto { fonte: "{t(\"glacier.player.encodings.chinese\")}", texto: t441, valor: Some(v441), verdade: Some(b441) },
a::Texto { fonte: "{t(\"glacier.player.encodings.cyrillic\")}", texto: t442, valor: Some(v442), verdade: Some(b442) },
a::Texto { fonte: "{t(\"glacier.player.encodings.greek\")}", texto: t443, valor: Some(v443), verdade: Some(b443) },
a::Texto { fonte: "{t(\"glacier.player.encodings.hebrew\")}", texto: t444, valor: Some(v444), verdade: Some(b444) },
a::Texto { fonte: "{t(\"glacier.player.encodings.japanese\")}", texto: t445, valor: Some(v445), verdade: Some(b445) },
a::Texto { fonte: "{t(\"glacier.player.encodings.korean\")}", texto: t446, valor: Some(v446), verdade: Some(b446) },
a::Texto { fonte: "{t(\"glacier.player.encodings.turkish\")}", texto: t447, valor: Some(v447), verdade: Some(b447) },
a::Texto { fonte: "{t(\"glacier.player.encodings.western\")}", texto: t448, valor: Some(v448), verdade: Some(b448) },
a::Texto { fonte: "{t(\"glacier.player.forced\")}", texto: t449, valor: Some(v449), verdade: Some(b449) },
a::Texto { fonte: "{t(\"glacier.player.no_subtitles\")}", texto: t450, valor: Some(v450), verdade: Some(b450) },
a::Texto { fonte: "{t(\"glacier.player.open_file\")}", texto: t451, valor: Some(v451), verdade: Some(b451) },
a::Texto { fonte: "{t(\"glacier.player.pause\")}", texto: t452, valor: Some(v452), verdade: Some(b452) },
a::Texto { fonte: "{t(\"glacier.player.play\")}", texto: t453, valor: Some(v453), verdade: Some(b453) },
a::Texto { fonte: "{t(\"glacier.player.position\")}", texto: t454, valor: Some(v454), verdade: Some(b454) },
a::Texto { fonte: "{t(\"glacier.player.replay\")}", texto: t455, valor: Some(v455), verdade: Some(b455) },
a::Texto { fonte: "{t(\"glacier.player.retry\")}", texto: t456, valor: Some(v456), verdade: Some(b456) },
a::Texto { fonte: "{t(\"glacier.player.settings\")}", texto: t457, valor: Some(v457), verdade: Some(b457) },
a::Texto { fonte: "{t(\"glacier.player.speed\")}", texto: t458, valor: Some(v458), verdade: Some(b458) },
a::Texto { fonte: "{t(\"glacier.player.style.background\")}", texto: t459, valor: Some(v459), verdade: Some(b459) },
a::Texto { fonte: "{t(\"glacier.player.style.bold\")}", texto: t460, valor: Some(v460), verdade: Some(b460) },
a::Texto { fonte: "{t(\"glacier.player.style.color\")}", texto: t461, valor: Some(v461), verdade: Some(b461) },
a::Texto { fonte: "{t(\"glacier.player.style.font\")}", texto: t462, valor: Some(v462), verdade: Some(b462) },
a::Texto { fonte: "{t(\"glacier.player.style.font_default\")}", texto: t463, valor: Some(v463), verdade: Some(b463) },
a::Texto { fonte: "{t(\"glacier.player.style.font_mono\")}", texto: t464, valor: Some(v464), verdade: Some(b464) },
a::Texto { fonte: "{t(\"glacier.player.style.font_serif\")}", texto: t465, valor: Some(v465), verdade: Some(b465) },
a::Texto { fonte: "{t(\"glacier.player.style.full\")}", texto: t466, valor: Some(v466), verdade: Some(b466) },
a::Texto { fonte: "{t(\"glacier.player.style.half\")}", texto: t467, valor: Some(v467), verdade: Some(b467) },
a::Texto { fonte: "{t(\"glacier.player.style.less\", name = t(\"glacier.player.style.outline\"))}", texto: t468, valor: Some(v468), verdade: Some(b468) },
a::Texto { fonte: "{t(\"glacier.player.style.less\", name = t(\"glacier.player.style.position\"))}", texto: t469, valor: Some(v469), verdade: Some(b469) },
a::Texto { fonte: "{t(\"glacier.player.style.less\", name = t(\"glacier.player.style.size\"))}", texto: t470, valor: Some(v470), verdade: Some(b470) },
a::Texto { fonte: "{t(\"glacier.player.style.more\", name = t(\"glacier.player.style.outline\"))}", texto: t471, valor: Some(v471), verdade: Some(b471) },
a::Texto { fonte: "{t(\"glacier.player.style.more\", name = t(\"glacier.player.style.position\"))}", texto: t472, valor: Some(v472), verdade: Some(b472) },
a::Texto { fonte: "{t(\"glacier.player.style.more\", name = t(\"glacier.player.style.size\"))}", texto: t473, valor: Some(v473), verdade: Some(b473) },
a::Texto { fonte: "{t(\"glacier.player.style.none\")}", texto: t474, valor: Some(v474), verdade: Some(b474) },
a::Texto { fonte: "{t(\"glacier.player.style.outline\")}", texto: t475, valor: Some(v475), verdade: Some(b475) },
a::Texto { fonte: "{t(\"glacier.player.style.override\")}", texto: t476, valor: Some(v476), verdade: Some(b476) },
a::Texto { fonte: "{t(\"glacier.player.style.position\")}", texto: t477, valor: Some(v477), verdade: Some(b477) },
a::Texto { fonte: "{t(\"glacier.player.style.reset\")}", texto: t478, valor: Some(v478), verdade: Some(b478) },
a::Texto { fonte: "{t(\"glacier.player.style.size\")}", texto: t479, valor: Some(v479), verdade: Some(b479) },
a::Texto { fonte: "{t(\"glacier.player.subtitles\")}", texto: t480, valor: Some(v480), verdade: Some(b480) },
a::Texto { fonte: "{t(\"glacier.player.volume\")}", texto: t481, valor: Some(v481), verdade: Some(b481) },
a::Texto { fonte: "{tab.id}", texto: t482, valor: Some(v482), verdade: Some(b482) },
a::Texto { fonte: "{tab.label}", texto: t483, valor: Some(v483), verdade: Some(b483) },
a::Texto { fonte: "{tab_active_class}", texto: t484, valor: Some(v484), verdade: Some(b484) },
a::Texto { fonte: "{tab_class}", texto: t485, valor: Some(v485), verdade: Some(b485) },
a::Texto { fonte: "{tab_padding|7 14}", texto: t486, valor: Some(v486), verdade: Some(b486) },
a::Texto { fonte: "{text_size|12}", texto: t487, valor: Some(v487), verdade: Some(b487) },
a::Texto { fonte: "{text}", texto: t488, valor: Some(v488), verdade: Some(b488) },
a::Texto { fonte: "{title_class}", texto: t489, valor: Some(v489), verdade: Some(b489) },
a::Texto { fonte: "{title_size|13}", texto: t490, valor: Some(v490), verdade: Some(b490) },
a::Texto { fonte: "{title_size|16}", texto: t491, valor: Some(v491), verdade: Some(b491) },
a::Texto { fonte: "{titles}", texto: t492, valor: Some(v492), verdade: Some(b492) },
a::Texto { fonte: "{title}", texto: t493, valor: Some(v493), verdade: Some(b493) },
a::Texto { fonte: "{title}{slot_actions|}", texto: t494, valor: None, verdade: None },
a::Texto { fonte: "{title}{subtitle}", texto: t495, valor: None, verdade: None },
a::Texto { fonte: "{tooltip_delay}", texto: t496, valor: Some(v496), verdade: Some(b496) },
a::Texto { fonte: "{tooltip|}", texto: t497, valor: Some(v497), verdade: Some(b497) },
a::Texto { fonte: "{tooltip}", texto: t498, valor: Some(v498), verdade: Some(b498) },
a::Texto { fonte: "{tracks}", texto: t499, valor: Some(v499), verdade: Some(b499) },
a::Texto { fonte: "{valid}", texto: t500, valor: Some(v500), verdade: Some(b500) },
a::Texto { fonte: "{value_of(@subtitle_style)}", texto: t501, valor: Some(v501), verdade: Some(b501) },
a::Texto { fonte: "{value_of(@value)}", texto: t502, valor: Some(v502), verdade: Some(b502) },
a::Texto { fonte: "{value_of(@value, \"outline\") ?? 2.5}", texto: t503, valor: Some(v503), verdade: Some(b503) },
a::Texto { fonte: "{value_of(@value, \"position\") ?? 100}", texto: t504, valor: Some(v504), verdade: Some(b504) },
a::Texto { fonte: "{value}", texto: t505, valor: Some(v505), verdade: Some(b505) },
a::Texto { fonte: "{value}.bold", texto: t506, valor: None, verdade: None },
a::Texto { fonte: "{value}.override", texto: t507, valor: None, verdade: None },
a::Texto { fonte: "{variant|info}", texto: t508, valor: Some(v508), verdade: Some(b508) },
a::Texto { fonte: "{variant|primary}", texto: t509, valor: Some(v509), verdade: Some(b509) },
a::Texto { fonte: "{virtualize|0}", texto: t510, valor: Some(v510), verdade: Some(b510) },
a::Texto { fonte: "{volume}", texto: t511, valor: Some(v511), verdade: Some(b511) },
a::Texto { fonte: "{width|72}", texto: t512, valor: Some(v512), verdade: Some(b512) },
a::Texto { fonte: "{width|fill}", texto: t513, valor: Some(v513), verdade: Some(b513) },
a::Texto { fonte: "{width}", texto: t514, valor: Some(v514), verdade: Some(b514) },
a::Texto { fonte: "{}", texto: t515, valor: Some(v515), verdade: Some(b515) },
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
    ("inline-style::subtitlestyle#0", "\n      .subtitlestyle { spacing: 6; }\n      .subtitlestyle-sample { height: 92; }\n      .subtitlestyle-row { height: 30; spacing: 0; }\n      .subtitlestyle-group { spacing: 4; }\n      .subtitlestyle-label { size: 13; }\n      .subtitlestyle-number { width: 52; }\n      .subtitlestyle-step { width: 28; text_align: center; padding: 3 0; size: 14; border_width: 0; border_radius: 4; background: #8080803D; }\n      .subtitlestyle-step:hover { background: #80808066; }\n      .subtitlestyle-choice { padding: 4 8; size: 12; border_width: 0; border_radius: 4; background: #8080803D; }\n      .subtitlestyle-choice:hover { background: #80808066; }\n      .subtitlestyle-choice--on { background: #80808066; color: var(--player-accent, var(--primary, #4C9AFF)); }\n      .subtitlestyle-color { width: 22; height: 22; padding: 0; border_radius: 11; border_width: 2; border_color: #80808080; }\n      .subtitlestyle-color--on { border_color: var(--player-accent, var(--primary, #4C9AFF)); border_width: 3; }\n    "),
    ("inline-style::videoplayer#0", "\n      .player { container: true; }\n      .player-title { size: 15; color: var(--player-text, #FFFFFF); }\n      .player-top { padding: 10 14; spacing: 10; background: var(--player-surface, #000000A6); cursor: default; }\n      .player-bar { padding: 4 10 8 10; spacing: 2; background: var(--player-surface, #000000A6); cursor: default; }\n      .player-row { spacing: 2; }\n      .player-button { background: #00000000; color: var(--player-text, #FFFFFF); border_width: 0; border_radius: var(--player-radius, 6); padding: 7; }\n      .player-button:hover { background: var(--player-hover, #FFFFFF2E); }\n      .player-icon { color: var(--player-text, #FFFFFF); width: 20; height: 20; }\n      .player-time { padding: 0 8; }\n      .player-clock { size: 13; color: var(--player-text, #FFFFFF); }\n      .player-volume { width: 84; }\n      .player-rail { height: 4; border_radius: 2; background: var(--player-rail, #FFFFFF40); }\n      .player-buffered { height: 4; border_radius: 2; background: var(--player-buffered, #FFFFFF59); }\n      .player-played { height: 4; border_radius: 2; background: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-thumb { width: 12; height: 12; border_radius: 6; background: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-tip { padding: 3 7; border_radius: 4; background: var(--player-tip, #000000D9); }\n      .player-tip-text { size: 12; color: var(--player-text, #FFFFFF); }\n      .player-menu { width: 200; padding: 6; spacing: 2; border_radius: var(--player-radius, 6); background: var(--player-menu, #1E1E22F2); }\n      .player-menu-title { padding: 4 8; }\n      .player-menu-name { size: 12; color: var(--player-muted, #FFFFFF99); }\n      .player-item { width: fill; size: 13; padding: 6 8; border_width: 0; border_radius: 4; background: #00000000; color: var(--player-text, #FFFFFF); }\n      .player-item:hover { background: var(--player-hover, #FFFFFF2E); }\n      .player-item--on { color: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-item-text { size: 13; color: var(--player-text, #FFFFFF); }\n      .player-item-text--on { color: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-items { spacing: 2; }\n      .player-menu--wide { width: 280; }\n      .player-list { max_height: 190; }\n      .player-line { padding: 4 8; }\n      .player-step { width: 28; text_align: center; padding: 3 0; size: 14; border_width: 0; border_radius: 4; background: var(--player-hover, #FFFFFF2E); color: var(--player-text, #FFFFFF); }\n      .player-number { width: 56; }\n      .player-choice { padding: 4 8; size: 12; border_width: 0; border_radius: 4; background: var(--player-hover, #FFFFFF2E); color: var(--player-text, #FFFFFF); }\n      .player-choice--on { color: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-menu .subtitlestyle-label { color: var(--player-text, #FFFFFF); }\n      .player-menu .subtitlestyle-step { color: var(--player-text, #FFFFFF); }\n      .player-menu .subtitlestyle-choice { color: var(--player-text, #FFFFFF); }\n      .player-menu .subtitlestyle-choice--on { color: var(--player-accent, var(--primary, #4C9AFF)); }\n      .player-big { background: var(--player-surface, #000000A6); border_width: 0; border_radius: 36; padding: 18; }\n      .player-big:hover { background: var(--player-menu, #1E1E22F2); }\n      .player-big-icon { color: var(--player-text, #FFFFFF); width: 36; height: 36; }\n      .player-wait { color: var(--player-text, #FFFFFF); width: 44; height: 44; }\n      .player-note { padding: 6 12; border_radius: 6; background: var(--player-tip, #000000D9); }\n      .player-note-text { size: 16; color: var(--player-text, #FFFFFF); }\n      .player-retry { size: 15; padding: 8 14; border_width: 0; border_radius: 6; background: var(--player-tip, #000000D9); color: var(--player-text, #FFFFFF); }\n      .player-notes { padding: 16; }\n      @container (min-width: 521) {\n        .player-narrow { display: none; }\n      }\n      @container (max-width: 520) {\n        .player-volume { display: none; }\n        .player-time { padding: 0 2; }\n        .player-clock { size: 12; }\n      }\n    "),
];
