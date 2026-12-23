//! Gerado de `src/builtins`; não edite. Ver `mod.rs`.

pub(crate) static TEXTOS: &[crate::aot::Texto] = {
#[allow(warnings, clippy::all)]
mod gerado {
use crate::aot::{self as a, C, Op, V};
fn t0(c: &C<'_>, o: &mut String) { o.push_str("accordion-body "); a::poe(c, "body_class", o);  }
fn t1(c: &C<'_>, o: &mut String) { o.push_str("accordion-head "); a::poe(c, "head_class", o);  }
fn t2(c: &C<'_>, o: &mut String) { o.push_str("accordion-mark "); a::poe(c, "mark_class", o);  }
fn t3(c: &C<'_>, o: &mut String) { o.push_str("accordion-sub "); a::poe(c, "sub_class", o);  }
fn t4(c: &C<'_>, o: &mut String) { o.push_str("alert alert-"); a::poe_ou(c, "variant", "info", o);  }
fn t5(c: &C<'_>, o: &mut String) { o.push_str("alert-description "); a::poe(c, "description_class", o);  }
fn t6(c: &C<'_>, o: &mut String) { o.push_str("alert-icon alert-icon-"); a::poe_ou(c, "variant", "info", o);  }
fn t7(c: &C<'_>, o: &mut String) { o.push_str("alert-title "); a::poe(c, "title_class", o);  }
fn t8(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_accept", o);  }
fn t9(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_action", o);  }
fn t10(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_click", o);  }
fn t11(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_close", o);  }
fn t12(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_destructive", o);  }
fn t13(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_reject", o);  }
fn t14(c: &C<'_>, o: &mut String) { o.push_str("app:"); a::poe(c, "on_select", o); o.push_str(":"); a::poe(c, "cmd.id", o);  }
fn t15(c: &C<'_>, o: &mut String) { o.push_str("avatar-fallback "); a::poe(c, "fallback_class", o);  }
fn t16(c: &C<'_>, o: &mut String) { o.push_str("avatar-initials "); a::poe(c, "initials_class", o);  }
fn t17(c: &C<'_>, o: &mut String) { o.push_str("badge-text "); a::poe(c, "text_class", o);  }
fn t18(c: &C<'_>, o: &mut String) { o.push_str("bbox-accept "); a::poe(c, "accept_class", o);  }
fn t19(c: &C<'_>, o: &mut String) { o.push_str("bbox-destructive "); a::poe(c, "destructive_class", o);  }
fn t20(c: &C<'_>, o: &mut String) { o.push_str("bbox-reject "); a::poe(c, "reject_class", o);  }
fn t21(c: &C<'_>, o: &mut String) { o.push_str("card-subtitle "); a::poe(c, "subtitle_class", o);  }
fn t22(c: &C<'_>, o: &mut String) { o.push_str("chip-close "); a::poe(c, "close_class", o);  }
fn t23(c: &C<'_>, o: &mut String) { o.push_str("chip-label "); a::poe(c, "label_class", o);  }
fn t24(c: &C<'_>, o: &mut String) { o.push_str("command-hint "); a::poe(c, "hint_class", o);  }
fn t25(c: &C<'_>, o: &mut String) { o.push_str("command-item "); a::poe(c, "item_class", o);  }
fn t26(c: &C<'_>, o: &mut String) { o.push_str("commandlink-desc "); a::poe(c, "desc_class", o);  }
fn t27(c: &C<'_>, o: &mut String) { o.push_str("commandlink-title "); a::poe(c, "title_class", o);  }
fn t28(c: &C<'_>, o: &mut String) { o.push_str("dec:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t29(c: &C<'_>, o: &mut String) { o.push_str("dl-label "); a::poe(c, "label_class", o);  }
fn t30(c: &C<'_>, o: &mut String) { o.push_str("dl-value "); a::poe(c, "value_class", o);  }
fn t31(c: &C<'_>, o: &mut String) { o.push_str("drawer-panel "); a::poe(c, "panel_class", o);  }
fn t32(c: &C<'_>, o: &mut String) { o.push_str("edit:"); a::poe(c, "value", o);  }
fn t33(c: &C<'_>, o: &mut String) { o.push_str("edit:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t34(c: &C<'_>, o: &mut String) { o.push_str("field-description "); a::poe(c, "description_class", o);  }
fn t35(c: &C<'_>, o: &mut String) { o.push_str("field-error "); a::poe(c, "error_class", o);  }
fn t36(c: &C<'_>, o: &mut String) { o.push_str("field-label "); a::poe(c, "label_class", o);  }
fn t37(c: &C<'_>, o: &mut String) { o.push_str("fontselect-item fontselect-item-sel "); a::poe(c, "item_class", o); o.push_str(" "); a::poe(c, "selected_class", o);  }
fn t38(c: &C<'_>, o: &mut String) { o.push_str("fontselect-item "); a::poe(c, "item_class", o);  }
fn t39(c: &C<'_>, o: &mut String) { o.push_str("frame-box "); a::poe(c, "box_class", o);  }
fn t40(c: &C<'_>, o: &mut String) { o.push_str("frame-filled "); a::poe(c, "box_class", o);  }
fn t41(c: &C<'_>, o: &mut String) { o.push_str("groupbox-frame "); a::poe(c, "frame_class", o);  }
fn t42(c: &C<'_>, o: &mut String) { o.push_str("groupbox-title "); a::poe(c, "title_class", o);  }
fn t43(c: &C<'_>, o: &mut String) { o.push_str("inc:"); a::poe(c, "value", o); o.push_str("|"); a::poe_ou(c, "min", "0", o); o.push_str("|"); a::poe_ou(c, "max", "100", o); o.push_str("|"); a::poe_ou(c, "step", "1", o); o.push_str("|"); a::poe_ou(c, "decimals", "", o);  }
fn t44(c: &C<'_>, o: &mut String) { o.push_str("inputgroup-addon "); a::poe(c, "addon_class", o);  }
fn t45(c: &C<'_>, o: &mut String) { o.push_str("kbd-text "); a::poe(c, "text_class", o);  }
fn t46(c: &C<'_>, o: &mut String) { o.push_str("listview-item listview-item-sel "); a::poe(c, "item_class", o); o.push_str(" "); a::poe(c, "selected_class", o);  }
fn t47(c: &C<'_>, o: &mut String) { o.push_str("listview-item "); a::poe(c, "item_class", o);  }
fn t48(c: &C<'_>, o: &mut String) { o.push_str("listview-sub "); a::poe(c, "sub_class", o);  }
fn t49(c: &C<'_>, o: &mut String) { o.push_str("notification-dot "); a::poe(c, "dot_class", o);  }
fn t50(c: &C<'_>, o: &mut String) { o.push_str("only:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "id", o);  }
fn t51(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe_ou(c, "mode", "single", o); o.push_str("|"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "it.id", o);  }
fn t52(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "fam", o);  }
fn t53(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "opt.id", o);  }
fn t54(c: &C<'_>, o: &mut String) { o.push_str("pick:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "tab.id", o);  }
fn t55(c: &C<'_>, o: &mut String) { o.push_str("sizegrip "); a::poe(c, "grip_class", o);  }
fn t56(c: &C<'_>, o: &mut String) { o.push_str("spinbox-step "); a::poe(c, "step_class", o);  }
fn t57(c: &C<'_>, o: &mut String) { o.push_str("splash-panel "); a::poe(c, "panel_class", o);  }
fn t58(c: &C<'_>, o: &mut String) { o.push_str("stackview-page "); a::poe(c, "page_class", o);  }
fn t59(c: &C<'_>, o: &mut String) { o.push_str("statusbar "); a::poe(c, "bar_class", o);  }
fn t60(c: &C<'_>, o: &mut String) { o.push_str("statusbar-message "); a::poe(c, "message_class", o);  }
fn t61(c: &C<'_>, o: &mut String) { o.push_str("tab tab-active "); a::poe(c, "tab_class", o); o.push_str(" "); a::poe(c, "tab_active_class", o);  }
fn t62(c: &C<'_>, o: &mut String) { o.push_str("tab "); a::poe(c, "tab_class", o);  }
fn t63(c: &C<'_>, o: &mut String) { o.push_str("tabs-page "); a::poe(c, "page_class", o);  }
fn t64(c: &C<'_>, o: &mut String) { o.push_str("toggle:"); a::poe(c, "value", o); o.push_str("|"); a::poe(c, "id", o);  }
fn t65(c: &C<'_>, o: &mut String) { o.push_str("toolbar "); a::poe(c, "bar_class", o);  }
fn t66(c: &C<'_>, o: &mut String) { o.push_str("toolbutton-icon "); a::poe(c, "icon_class", o);  }
fn t67(c: &C<'_>, o: &mut String) { o.push_str("toolbutton-label "); a::poe(c, "label_class", o);  }
fn t68(c: &C<'_>, o: &mut String) { o.push_str("window:resize:"); a::poe_ou(c, "corner", "se", o);  }
fn t69(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.decimals", "0", o); }
fn v69(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.decimals", "0") }
fn b69(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.decimals", "0").is_some_and(|v| v.verdadeiro()) }
fn t70(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.indeterminado", "Trabalhando…", o); }
fn v70(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.indeterminado", "Trabalhando…") }
fn b70(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.indeterminado", "Trabalhando…").is_some_and(|v| v.verdadeiro()) }
fn t71(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.kind", o); }
fn v71(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.kind") }
fn b71(c: &C<'_>) -> bool { a::lida(c, "__dialog.kind").is_some_and(|v| v.verdadeiro()) }
fn t72(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.label", o); }
fn v72(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.label") }
fn b72(c: &C<'_>) -> bool { a::lida(c, "__dialog.label").is_some_and(|v| v.verdadeiro()) }
fn t73(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.max", "100", o); }
fn v73(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.max", "100") }
fn b73(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.max", "100").is_some_and(|v| v.verdadeiro()) }
fn t74(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.min", "0", o); }
fn v74(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.min", "0") }
fn b74(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.min", "0").is_some_and(|v| v.verdadeiro()) }
fn t75(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.pct", o); }
fn v75(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.pct") }
fn b75(c: &C<'_>) -> bool { a::lida(c, "__dialog.pct").is_some_and(|v| v.verdadeiro()) }
fn t76(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.placeholder", o); }
fn v76(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.placeholder") }
fn b76(c: &C<'_>) -> bool { a::lida(c, "__dialog.placeholder").is_some_and(|v| v.verdadeiro()) }
fn t77(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.size", "16", o); }
fn v77(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.size", "16") }
fn b77(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.size", "16").is_some_and(|v| v.verdadeiro()) }
fn t78(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.size", "220", o); }
fn v78(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.size", "220") }
fn b78(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.size", "220").is_some_and(|v| v.verdadeiro()) }
fn t79(c: &C<'_>, o: &mut String) { a::poe_ou(c, "__dialog.step", "1", o); }
fn v79(c: &C<'_>) -> Option<V> { a::lida_ou(c, "__dialog.step", "1") }
fn b79(c: &C<'_>) -> bool { a::lida_ou(c, "__dialog.step", "1").is_some_and(|v| v.verdadeiro()) }
fn t80(c: &C<'_>, o: &mut String) { a::poe(c, "__dialog.value", o); }
fn v80(c: &C<'_>) -> Option<V> { a::lida(c, "__dialog.value") }
fn b80(c: &C<'_>) -> bool { a::lida(c, "__dialog.value").is_some_and(|v| v.verdadeiro()) }
fn t81(c: &C<'_>, o: &mut String) { a::poe(c, "accept", o); }
fn v81(c: &C<'_>) -> Option<V> { a::lida(c, "accept") }
fn b81(c: &C<'_>) -> bool { a::lida(c, "accept").is_some_and(|v| v.verdadeiro()) }
fn t82(c: &C<'_>, o: &mut String) { a::poe(c, "action_class", o); }
fn v82(c: &C<'_>) -> Option<V> { a::lida(c, "action_class") }
fn b82(c: &C<'_>) -> bool { a::lida(c, "action_class").is_some_and(|v| v.verdadeiro()) }
fn t83(c: &C<'_>, o: &mut String) { a::poe(c, "actions_class", o); }
fn v83(c: &C<'_>) -> Option<V> { a::lida(c, "actions_class") }
fn b83(c: &C<'_>) -> bool { a::lida(c, "actions_class").is_some_and(|v| v.verdadeiro()) }
fn t84(c: &C<'_>, o: &mut String) { a::poe_ou(c, "action", "", o); }
fn v84(c: &C<'_>) -> Option<V> { a::lida_ou(c, "action", "") }
fn b84(c: &C<'_>) -> bool { a::lida_ou(c, "action", "").is_some_and(|v| v.verdadeiro()) }
fn t85(c: &C<'_>, o: &mut String) { a::poe(c, "action", o); }
fn v85(c: &C<'_>) -> Option<V> { a::lida(c, "action") }
fn b85(c: &C<'_>) -> bool { a::lida(c, "action").is_some_and(|v| v.verdadeiro()) }
fn t86(c: &C<'_>, o: &mut String) { a::poe_ou(c, "active_bold", "true", o); }
fn v86(c: &C<'_>) -> Option<V> { a::lida_ou(c, "active_bold", "true") }
fn b86(c: &C<'_>) -> bool { a::lida_ou(c, "active_bold", "true").is_some_and(|v| v.verdadeiro()) }
fn t87(c: &C<'_>, o: &mut String) { a::poe(c, "active", o); }
fn v87(c: &C<'_>) -> Option<V> { a::lida(c, "active") }
fn b87(c: &C<'_>) -> bool { a::lida(c, "active").is_some_and(|v| v.verdadeiro()) }
fn t88(c: &C<'_>, o: &mut String) { a::poe_ou(c, "align_y", "center", o); }
fn v88(c: &C<'_>) -> Option<V> { a::lida_ou(c, "align_y", "center") }
fn b88(c: &C<'_>) -> bool { a::lida_ou(c, "align_y", "center").is_some_and(|v| v.verdadeiro()) }
fn t89(c: &C<'_>, o: &mut String) { a::poe_ou(c, "anchor", "top-right", o); }
fn v89(c: &C<'_>) -> Option<V> { a::lida_ou(c, "anchor", "top-right") }
fn b89(c: &C<'_>) -> bool { a::lida_ou(c, "anchor", "top-right").is_some_and(|v| v.verdadeiro()) }
fn t90(c: &C<'_>, o: &mut String) { a::poe(c, "back_label", o); }
fn v90(c: &C<'_>) -> Option<V> { a::lida(c, "back_label") }
fn b90(c: &C<'_>) -> bool { a::lida(c, "back_label").is_some_and(|v| v.verdadeiro()) }
fn t91(c: &C<'_>, o: &mut String) { a::poe(c, "background", o); }
fn v91(c: &C<'_>) -> Option<V> { a::lida(c, "background") }
fn b91(c: &C<'_>) -> bool { a::lida(c, "background").is_some_and(|v| v.verdadeiro()) }
fn t92(c: &C<'_>, o: &mut String) { a::poe(c, "badge_bg", o); }
fn v92(c: &C<'_>) -> Option<V> { a::lida(c, "badge_bg") }
fn b92(c: &C<'_>) -> bool { a::lida(c, "badge_bg").is_some_and(|v| v.verdadeiro()) }
fn t93(c: &C<'_>, o: &mut String) { a::poe(c, "badge_fg", o); }
fn v93(c: &C<'_>) -> Option<V> { a::lida(c, "badge_fg") }
fn b93(c: &C<'_>) -> bool { a::lida(c, "badge_fg").is_some_and(|v| v.verdadeiro()) }
fn t94(c: &C<'_>, o: &mut String) { a::poe_ou(c, "badge_size", "13", o); }
fn v94(c: &C<'_>) -> Option<V> { a::lida_ou(c, "badge_size", "13") }
fn b94(c: &C<'_>) -> bool { a::lida_ou(c, "badge_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t95(c: &C<'_>, o: &mut String) { a::poe_ou(c, "badge_text", "Badge", o); }
fn v95(c: &C<'_>) -> Option<V> { a::lida_ou(c, "badge_text", "Badge") }
fn b95(c: &C<'_>) -> bool { a::lida_ou(c, "badge_text", "Badge").is_some_and(|v| v.verdadeiro()) }
fn t96(c: &C<'_>, o: &mut String) { a::poe(c, "bg", o); }
fn v96(c: &C<'_>) -> Option<V> { a::lida(c, "bg") }
fn b96(c: &C<'_>) -> bool { a::lida(c, "bg").is_some_and(|v| v.verdadeiro()) }
fn t97(c: &C<'_>, o: &mut String) { a::poe(c, "body_class", o); }
fn v97(c: &C<'_>) -> Option<V> { a::lida(c, "body_class") }
fn b97(c: &C<'_>) -> bool { a::lida(c, "body_class").is_some_and(|v| v.verdadeiro()) }
fn t98(c: &C<'_>, o: &mut String) { a::poe(c, "button_class", o); }
fn v98(c: &C<'_>) -> Option<V> { a::lida(c, "button_class") }
fn b98(c: &C<'_>) -> bool { a::lida(c, "button_class").is_some_and(|v| v.verdadeiro()) }
fn t99(c: &C<'_>, o: &mut String) { a::poe(c, "cancel_label", o); }
fn v99(c: &C<'_>) -> Option<V> { a::lida(c, "cancel_label") }
fn b99(c: &C<'_>) -> bool { a::lida(c, "cancel_label").is_some_and(|v| v.verdadeiro()) }
fn t100(c: &C<'_>, o: &mut String) { a::poe(c, "class", o); }
fn v100(c: &C<'_>) -> Option<V> { a::lida(c, "class") }
fn b100(c: &C<'_>) -> bool { a::lida(c, "class").is_some_and(|v| v.verdadeiro()) }
fn t101(c: &C<'_>, o: &mut String) { a::poe_ou(c, "cmd.hint", "", o); }
fn v101(c: &C<'_>) -> Option<V> { a::lida_ou(c, "cmd.hint", "") }
fn b101(c: &C<'_>) -> bool { a::lida_ou(c, "cmd.hint", "").is_some_and(|v| v.verdadeiro()) }
fn t102(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.hint", o); }
fn v102(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.hint") }
fn b102(c: &C<'_>) -> bool { a::lida(c, "cmd.hint").is_some_and(|v| v.verdadeiro()) }
fn t103(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.label", o); }
fn v103(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.label") }
fn b103(c: &C<'_>) -> bool { a::lida(c, "cmd.label").is_some_and(|v| v.verdadeiro()) }
fn t104(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.label", o); o.push_str(" "); a::poe_ou(c, "cmd.hint", "", o); o.push_str(" "); a::poe_ou(c, "cmd.keywords", "", o);  }
fn t105(c: &C<'_>, o: &mut String) { a::poe_ou(c, "cmd.shortcut", "", o); }
fn v105(c: &C<'_>) -> Option<V> { a::lida_ou(c, "cmd.shortcut", "") }
fn b105(c: &C<'_>) -> bool { a::lida_ou(c, "cmd.shortcut", "").is_some_and(|v| v.verdadeiro()) }
fn t106(c: &C<'_>, o: &mut String) { a::poe(c, "cmd.shortcut", o); }
fn v106(c: &C<'_>) -> Option<V> { a::lida(c, "cmd.shortcut") }
fn b106(c: &C<'_>) -> bool { a::lida(c, "cmd.shortcut").is_some_and(|v| v.verdadeiro()) }
fn t107(c: &C<'_>, o: &mut String) { a::poe_ou(c, "color", "#45475A", o); }
fn v107(c: &C<'_>) -> Option<V> { a::lida_ou(c, "color", "#45475A") }
fn b107(c: &C<'_>) -> bool { a::lida_ou(c, "color", "#45475A").is_some_and(|v| v.verdadeiro()) }
fn t108(c: &C<'_>, o: &mut String) { a::poe(c, "content_class", o); }
fn v108(c: &C<'_>) -> Option<V> { a::lida(c, "content_class") }
fn b108(c: &C<'_>) -> bool { a::lida(c, "content_class").is_some_and(|v| v.verdadeiro()) }
fn t109(c: &C<'_>, o: &mut String) { a::poe_ou(c, "corner", "se", o); }
fn v109(c: &C<'_>) -> Option<V> { a::lida_ou(c, "corner", "se") }
fn b109(c: &C<'_>) -> bool { a::lida_ou(c, "corner", "se").is_some_and(|v| v.verdadeiro()) }
fn t110(c: &C<'_>, o: &mut String) { a::poe_ou(c, "dec_text", "−", o); }
fn v110(c: &C<'_>) -> Option<V> { a::lida_ou(c, "dec_text", "−") }
fn b110(c: &C<'_>) -> bool { a::lida_ou(c, "dec_text", "−").is_some_and(|v| v.verdadeiro()) }
fn t111(c: &C<'_>, o: &mut String) { a::poe_ou(c, "dec_text", "▾", o); }
fn v111(c: &C<'_>) -> Option<V> { a::lida_ou(c, "dec_text", "▾") }
fn b111(c: &C<'_>) -> bool { a::lida_ou(c, "dec_text", "▾").is_some_and(|v| v.verdadeiro()) }
fn t112(c: &C<'_>, o: &mut String) { a::poe_ou(c, "description", "", o); }
fn v112(c: &C<'_>) -> Option<V> { a::lida_ou(c, "description", "") }
fn b112(c: &C<'_>) -> bool { a::lida_ou(c, "description", "").is_some_and(|v| v.verdadeiro()) }
fn t113(c: &C<'_>, o: &mut String) { a::poe(c, "description", o); }
fn v113(c: &C<'_>) -> Option<V> { a::lida(c, "description") }
fn b113(c: &C<'_>) -> bool { a::lida(c, "description").is_some_and(|v| v.verdadeiro()) }
fn t114(c: &C<'_>, o: &mut String) { a::poe(c, "destructive", o); }
fn v114(c: &C<'_>) -> Option<V> { a::lida(c, "destructive") }
fn b114(c: &C<'_>) -> bool { a::lida(c, "destructive").is_some_and(|v| v.verdadeiro()) }
fn t115(c: &C<'_>, o: &mut String) { a::poe_ou(c, "disabled", "false", o); }
fn v115(c: &C<'_>) -> Option<V> { a::lida_ou(c, "disabled", "false") }
fn b115(c: &C<'_>) -> bool { a::lida_ou(c, "disabled", "false").is_some_and(|v| v.verdadeiro()) }
fn t116(c: &C<'_>, o: &mut String) { a::poe_ou(c, "divider", "true", o); }
fn v116(c: &C<'_>) -> Option<V> { a::lida_ou(c, "divider", "true") }
fn b116(c: &C<'_>) -> bool { a::lida_ou(c, "divider", "true").is_some_and(|v| v.verdadeiro()) }
fn t117(c: &C<'_>, o: &mut String) { a::poe_ou(c, "duration", "180", o); }
fn v117(c: &C<'_>) -> Option<V> { a::lida_ou(c, "duration", "180") }
fn b117(c: &C<'_>) -> bool { a::lida_ou(c, "duration", "180").is_some_and(|v| v.verdadeiro()) }
fn t118(c: &C<'_>, o: &mut String) { a::poe_ou(c, "error", "", o); }
fn v118(c: &C<'_>) -> Option<V> { a::lida_ou(c, "error", "") }
fn b118(c: &C<'_>) -> bool { a::lida_ou(c, "error", "").is_some_and(|v| v.verdadeiro()) }
fn t119(c: &C<'_>, o: &mut String) { a::poe(c, "error", o); }
fn v119(c: &C<'_>) -> Option<V> { a::lida(c, "error") }
fn b119(c: &C<'_>) -> bool { a::lida(c, "error").is_some_and(|v| v.verdadeiro()) }
fn t120(c: &C<'_>, o: &mut String) { a::poe(c, "fam", o); }
fn v120(c: &C<'_>) -> Option<V> { a::lida(c, "fam") }
fn b120(c: &C<'_>) -> bool { a::lida(c, "fam").is_some_and(|v| v.verdadeiro()) }
fn t121(c: &C<'_>, o: &mut String) { a::poe(c, "fg", o); }
fn v121(c: &C<'_>) -> Option<V> { a::lida(c, "fg") }
fn b121(c: &C<'_>) -> bool { a::lida(c, "fg").is_some_and(|v| v.verdadeiro()) }
fn t122(c: &C<'_>, o: &mut String) { a::poe(c, "field_class", o); }
fn v122(c: &C<'_>) -> Option<V> { a::lida(c, "field_class") }
fn b122(c: &C<'_>) -> bool { a::lida(c, "field_class").is_some_and(|v| v.verdadeiro()) }
fn t123(c: &C<'_>, o: &mut String) { a::poe(c, "filter", o); }
fn v123(c: &C<'_>) -> Option<V> { a::lida(c, "filter") }
fn b123(c: &C<'_>) -> bool { a::lida(c, "filter").is_some_and(|v| v.verdadeiro()) }
fn t124(c: &C<'_>, o: &mut String) { a::poe(c, "finish_label", o); }
fn v124(c: &C<'_>) -> Option<V> { a::lida(c, "finish_label") }
fn b124(c: &C<'_>) -> bool { a::lida(c, "finish_label").is_some_and(|v| v.verdadeiro()) }
fn t125(c: &C<'_>, o: &mut String) { a::poe_ou(c, "flat", "false", o); }
fn v125(c: &C<'_>) -> Option<V> { a::lida_ou(c, "flat", "false") }
fn b125(c: &C<'_>) -> bool { a::lida_ou(c, "flat", "false").is_some_and(|v| v.verdadeiro()) }
fn t126(c: &C<'_>, o: &mut String) { a::poe(c, "footer_class", o); }
fn v126(c: &C<'_>) -> Option<V> { a::lida(c, "footer_class") }
fn b126(c: &C<'_>) -> bool { a::lida(c, "footer_class").is_some_and(|v| v.verdadeiro()) }
fn t127(c: &C<'_>, o: &mut String) { a::poe(c, "form_control", o); }
fn v127(c: &C<'_>) -> Option<V> { a::lida(c, "form_control") }
fn b127(c: &C<'_>) -> bool { a::lida(c, "form_control").is_some_and(|v| v.verdadeiro()) }
fn t128(c: &C<'_>, o: &mut String) { a::poe(c, "glyph_class", o); }
fn v128(c: &C<'_>) -> Option<V> { a::lida(c, "glyph_class") }
fn b128(c: &C<'_>) -> bool { a::lida(c, "glyph_class").is_some_and(|v| v.verdadeiro()) }
fn t129(c: &C<'_>, o: &mut String) { a::poe_ou(c, "glyph_size", "11", o); }
fn v129(c: &C<'_>) -> Option<V> { a::lida_ou(c, "glyph_size", "11") }
fn b129(c: &C<'_>) -> bool { a::lida_ou(c, "glyph_size", "11").is_some_and(|v| v.verdadeiro()) }
fn t130(c: &C<'_>, o: &mut String) { a::poe_ou(c, "glyph_size", "15", o); }
fn v130(c: &C<'_>) -> Option<V> { a::lida_ou(c, "glyph_size", "15") }
fn b130(c: &C<'_>) -> bool { a::lida_ou(c, "glyph_size", "15").is_some_and(|v| v.verdadeiro()) }
fn t131(c: &C<'_>, o: &mut String) { a::poe_ou(c, "head_padding", "9 12", o); }
fn v131(c: &C<'_>) -> Option<V> { a::lida_ou(c, "head_padding", "9 12") }
fn b131(c: &C<'_>) -> bool { a::lida_ou(c, "head_padding", "9 12").is_some_and(|v| v.verdadeiro()) }
fn t132(c: &C<'_>, o: &mut String) { a::poe(c, "header_class", o); }
fn v132(c: &C<'_>) -> Option<V> { a::lida(c, "header_class") }
fn b132(c: &C<'_>) -> bool { a::lida(c, "header_class").is_some_and(|v| v.verdadeiro()) }
fn t133(c: &C<'_>, o: &mut String) { a::poe_ou(c, "header", "true", o); }
fn v133(c: &C<'_>) -> Option<V> { a::lida_ou(c, "header", "true") }
fn b133(c: &C<'_>) -> bool { a::lida_ou(c, "header", "true").is_some_and(|v| v.verdadeiro()) }
fn t134(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "16", o); }
fn v134(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "16") }
fn b134(c: &C<'_>) -> bool { a::lida_ou(c, "height", "16").is_some_and(|v| v.verdadeiro()) }
fn t135(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "220", o); }
fn v135(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "220") }
fn b135(c: &C<'_>) -> bool { a::lida_ou(c, "height", "220").is_some_and(|v| v.verdadeiro()) }
fn t136(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "240", o); }
fn v136(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "240") }
fn b136(c: &C<'_>) -> bool { a::lida_ou(c, "height", "240").is_some_and(|v| v.verdadeiro()) }
fn t137(c: &C<'_>, o: &mut String) { a::poe_ou(c, "height", "fill", o); }
fn v137(c: &C<'_>) -> Option<V> { a::lida_ou(c, "height", "fill") }
fn b137(c: &C<'_>) -> bool { a::lida_ou(c, "height", "fill").is_some_and(|v| v.verdadeiro()) }
fn t138(c: &C<'_>, o: &mut String) { a::poe(c, "icon_color", o); }
fn v138(c: &C<'_>) -> Option<V> { a::lida(c, "icon_color") }
fn b138(c: &C<'_>) -> bool { a::lida(c, "icon_color").is_some_and(|v| v.verdadeiro()) }
fn t139(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon_size", "16", o); }
fn v139(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon_size", "16") }
fn b139(c: &C<'_>) -> bool { a::lida_ou(c, "icon_size", "16").is_some_and(|v| v.verdadeiro()) }
fn t140(c: &C<'_>, o: &mut String) { a::poe(c, "icon_src", o); }
fn v140(c: &C<'_>) -> Option<V> { a::lida(c, "icon_src") }
fn b140(c: &C<'_>) -> bool { a::lida(c, "icon_src").is_some_and(|v| v.verdadeiro()) }
fn t141(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon", "", o); }
fn v141(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon", "") }
fn b141(c: &C<'_>) -> bool { a::lida_ou(c, "icon", "").is_some_and(|v| v.verdadeiro()) }
fn t142(c: &C<'_>, o: &mut String) { a::poe_ou(c, "icon", "●", o); }
fn v142(c: &C<'_>) -> Option<V> { a::lida_ou(c, "icon", "●") }
fn b142(c: &C<'_>) -> bool { a::lida_ou(c, "icon", "●").is_some_and(|v| v.verdadeiro()) }
fn t143(c: &C<'_>, o: &mut String) { a::poe(c, "icon", o); }
fn v143(c: &C<'_>) -> Option<V> { a::lida(c, "icon") }
fn b143(c: &C<'_>) -> bool { a::lida(c, "icon").is_some_and(|v| v.verdadeiro()) }
fn t144(c: &C<'_>, o: &mut String) { a::poe(c, "id", o); }
fn v144(c: &C<'_>) -> Option<V> { a::lida(c, "id") }
fn b144(c: &C<'_>) -> bool { a::lida(c, "id").is_some_and(|v| v.verdadeiro()) }
fn t145(c: &C<'_>, o: &mut String) { a::poe(c, "image_class", o); }
fn v145(c: &C<'_>) -> Option<V> { a::lida(c, "image_class") }
fn b145(c: &C<'_>) -> bool { a::lida(c, "image_class").is_some_and(|v| v.verdadeiro()) }
fn t146(c: &C<'_>, o: &mut String) { a::poe_ou(c, "inc_text", "+", o); }
fn v146(c: &C<'_>) -> Option<V> { a::lida_ou(c, "inc_text", "+") }
fn b146(c: &C<'_>) -> bool { a::lida_ou(c, "inc_text", "+").is_some_and(|v| v.verdadeiro()) }
fn t147(c: &C<'_>, o: &mut String) { a::poe_ou(c, "inc_text", "▴", o); }
fn v147(c: &C<'_>) -> Option<V> { a::lida_ou(c, "inc_text", "▴") }
fn b147(c: &C<'_>) -> bool { a::lida_ou(c, "inc_text", "▴").is_some_and(|v| v.verdadeiro()) }
fn t148(c: &C<'_>, o: &mut String) { a::poe_ou(c, "initials", "?", o); }
fn v148(c: &C<'_>) -> Option<V> { a::lida_ou(c, "initials", "?") }
fn b148(c: &C<'_>) -> bool { a::lida_ou(c, "initials", "?").is_some_and(|v| v.verdadeiro()) }
fn t149(c: &C<'_>, o: &mut String) { a::poe(c, "input_class", o); }
fn v149(c: &C<'_>) -> Option<V> { a::lida(c, "input_class") }
fn b149(c: &C<'_>) -> bool { a::lida(c, "input_class").is_some_and(|v| v.verdadeiro()) }
fn t150(c: &C<'_>, o: &mut String) { a::poe(c, "it.id", o); }
fn v150(c: &C<'_>) -> Option<V> { a::lida(c, "it.id") }
fn b150(c: &C<'_>) -> bool { a::lida(c, "it.id").is_some_and(|v| v.verdadeiro()) }
fn t151(c: &C<'_>, o: &mut String) { a::poe(c, "it.label", o); }
fn v151(c: &C<'_>) -> Option<V> { a::lida(c, "it.label") }
fn b151(c: &C<'_>) -> bool { a::lida(c, "it.label").is_some_and(|v| v.verdadeiro()) }
fn t152(c: &C<'_>, o: &mut String) { a::poe(c, "it.sub", o); }
fn v152(c: &C<'_>) -> Option<V> { a::lida(c, "it.sub") }
fn b152(c: &C<'_>) -> bool { a::lida(c, "it.sub").is_some_and(|v| v.verdadeiro()) }
fn t153(c: &C<'_>, o: &mut String) { a::poe_ou(c, "items", "__fonts", o); }
fn v153(c: &C<'_>) -> Option<V> { a::lida_ou(c, "items", "__fonts") }
fn b153(c: &C<'_>) -> bool { a::lida_ou(c, "items", "__fonts").is_some_and(|v| v.verdadeiro()) }
fn t154(c: &C<'_>, o: &mut String) { a::poe(c, "items", o); }
fn v154(c: &C<'_>) -> Option<V> { a::lida(c, "items") }
fn b154(c: &C<'_>) -> bool { a::lida(c, "items").is_some_and(|v| v.verdadeiro()) }
fn t155(c: &C<'_>, o: &mut String) { a::poe(c, "keys", o); }
fn v155(c: &C<'_>) -> Option<V> { a::lida(c, "keys") }
fn b155(c: &C<'_>) -> bool { a::lida(c, "keys").is_some_and(|v| v.verdadeiro()) }
fn t156(c: &C<'_>, o: &mut String) { a::poe(c, "label_class", o); }
fn v156(c: &C<'_>) -> Option<V> { a::lida(c, "label_class") }
fn b156(c: &C<'_>) -> bool { a::lida(c, "label_class").is_some_and(|v| v.verdadeiro()) }
fn t157(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label_position", "top", o); }
fn v157(c: &C<'_>) -> Option<V> { a::lida_ou(c, "label_position", "top") }
fn b157(c: &C<'_>) -> bool { a::lida_ou(c, "label_position", "top").is_some_and(|v| v.verdadeiro()) }
fn t158(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label_width", "140", o); }
fn v158(c: &C<'_>) -> Option<V> { a::lida_ou(c, "label_width", "140") }
fn b158(c: &C<'_>) -> bool { a::lida_ou(c, "label_width", "140").is_some_and(|v| v.verdadeiro()) }
fn t159(c: &C<'_>, o: &mut String) { a::poe_ou(c, "label", "", o); a::poe_ou(c, "slot_aside", "", o);  }
fn t160(c: &C<'_>, o: &mut String) { a::poe(c, "label", o); }
fn v160(c: &C<'_>) -> Option<V> { a::lida(c, "label") }
fn b160(c: &C<'_>) -> bool { a::lida(c, "label").is_some_and(|v| v.verdadeiro()) }
fn t161(c: &C<'_>, o: &mut String) { a::poe(c, "label", o); o.push_str(" "); a::poe_ou(c, "caret", "▾", o);  }
fn t162(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "column", o); }
fn v162(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "column") }
fn b162(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "column").is_some_and(|v| v.verdadeiro()) }
fn t163(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "horizontal", o); }
fn v163(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "horizontal") }
fn b163(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "horizontal").is_some_and(|v| v.verdadeiro()) }
fn t164(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "icon", o); }
fn v164(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "icon") }
fn b164(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "icon").is_some_and(|v| v.verdadeiro()) }
fn t165(c: &C<'_>, o: &mut String) { a::poe_ou(c, "layout", "stacked", o); }
fn v165(c: &C<'_>) -> Option<V> { a::lida_ou(c, "layout", "stacked") }
fn b165(c: &C<'_>) -> bool { a::lida_ou(c, "layout", "stacked").is_some_and(|v| v.verdadeiro()) }
fn t166(c: &C<'_>, o: &mut String) { a::poe(c, "list_class", o); }
fn v166(c: &C<'_>) -> Option<V> { a::lida(c, "list_class") }
fn b166(c: &C<'_>) -> bool { a::lida(c, "list_class").is_some_and(|v| v.verdadeiro()) }
fn t167(c: &C<'_>, o: &mut String) { a::poe_ou(c, "max_height", "320", o); }
fn v167(c: &C<'_>) -> Option<V> { a::lida_ou(c, "max_height", "320") }
fn b167(c: &C<'_>) -> bool { a::lida_ou(c, "max_height", "320").is_some_and(|v| v.verdadeiro()) }
fn t168(c: &C<'_>, o: &mut String) { a::poe(c, "message", o); }
fn v168(c: &C<'_>) -> Option<V> { a::lida(c, "message") }
fn b168(c: &C<'_>) -> bool { a::lida(c, "message").is_some_and(|v| v.verdadeiro()) }
fn t169(c: &C<'_>, o: &mut String) { a::poe_ou(c, "mode", "single", o); }
fn v169(c: &C<'_>) -> Option<V> { a::lida_ou(c, "mode", "single") }
fn b169(c: &C<'_>) -> bool { a::lida_ou(c, "mode", "single").is_some_and(|v| v.verdadeiro()) }
fn t170(c: &C<'_>, o: &mut String) { a::poe_ou(c, "msg", "", o); }
fn v170(c: &C<'_>) -> Option<V> { a::lida_ou(c, "msg", "") }
fn b170(c: &C<'_>) -> bool { a::lida_ou(c, "msg", "").is_some_and(|v| v.verdadeiro()) }
fn t171(c: &C<'_>, o: &mut String) { a::poe(c, "next_label", o); }
fn v171(c: &C<'_>) -> Option<V> { a::lida(c, "next_label") }
fn b171(c: &C<'_>) -> bool { a::lida(c, "next_label").is_some_and(|v| v.verdadeiro()) }
fn t172(c: &C<'_>, o: &mut String) { a::poe(c, "on_cancel", o); }
fn v172(c: &C<'_>) -> Option<V> { a::lida(c, "on_cancel") }
fn b172(c: &C<'_>) -> bool { a::lida(c, "on_cancel").is_some_and(|v| v.verdadeiro()) }
fn t173(c: &C<'_>, o: &mut String) { a::poe(c, "on_click", o); }
fn v173(c: &C<'_>) -> Option<V> { a::lida(c, "on_click") }
fn b173(c: &C<'_>) -> bool { a::lida(c, "on_click").is_some_and(|v| v.verdadeiro()) }
fn t174(c: &C<'_>, o: &mut String) { a::poe(c, "on_close", o); }
fn v174(c: &C<'_>) -> Option<V> { a::lida(c, "on_close") }
fn b174(c: &C<'_>) -> bool { a::lida(c, "on_close").is_some_and(|v| v.verdadeiro()) }
fn t175(c: &C<'_>, o: &mut String) { a::poe(c, "on_finish", o); }
fn v175(c: &C<'_>) -> Option<V> { a::lida(c, "on_finish") }
fn b175(c: &C<'_>) -> bool { a::lida(c, "on_finish").is_some_and(|v| v.verdadeiro()) }
fn t176(c: &C<'_>, o: &mut String) { a::poe(c, "on_remove", o); }
fn v176(c: &C<'_>) -> Option<V> { a::lida(c, "on_remove") }
fn b176(c: &C<'_>) -> bool { a::lida(c, "on_remove").is_some_and(|v| v.verdadeiro()) }
fn t177(c: &C<'_>, o: &mut String) { a::poe(c, "open", o); }
fn v177(c: &C<'_>) -> Option<V> { a::lida(c, "open") }
fn b177(c: &C<'_>) -> bool { a::lida(c, "open").is_some_and(|v| v.verdadeiro()) }
fn t178(c: &C<'_>, o: &mut String) { a::poe(c, "opt.id", o); }
fn v178(c: &C<'_>) -> Option<V> { a::lida(c, "opt.id") }
fn b178(c: &C<'_>) -> bool { a::lida(c, "opt.id").is_some_and(|v| v.verdadeiro()) }
fn t179(c: &C<'_>, o: &mut String) { a::poe(c, "opt.label", o); }
fn v179(c: &C<'_>) -> Option<V> { a::lida(c, "opt.label") }
fn b179(c: &C<'_>) -> bool { a::lida(c, "opt.label").is_some_and(|v| v.verdadeiro()) }
fn t180(c: &C<'_>, o: &mut String) { a::poe(c, "option_class", o); }
fn v180(c: &C<'_>) -> Option<V> { a::lida(c, "option_class") }
fn b180(c: &C<'_>) -> bool { a::lida(c, "option_class").is_some_and(|v| v.verdadeiro()) }
fn t181(c: &C<'_>, o: &mut String) { a::poe(c, "options_class", o); }
fn v181(c: &C<'_>) -> Option<V> { a::lida(c, "options_class") }
fn b181(c: &C<'_>) -> bool { a::lida(c, "options_class").is_some_and(|v| v.verdadeiro()) }
fn t182(c: &C<'_>, o: &mut String) { a::poe_ou(c, "order", "", o); }
fn v182(c: &C<'_>) -> Option<V> { a::lida_ou(c, "order", "") }
fn b182(c: &C<'_>) -> bool { a::lida_ou(c, "order", "").is_some_and(|v| v.verdadeiro()) }
fn t183(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "0", o); }
fn v183(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "0") }
fn b183(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "0").is_some_and(|v| v.verdadeiro()) }
fn t184(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "12", o); }
fn v184(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "12") }
fn b184(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "12").is_some_and(|v| v.verdadeiro()) }
fn t185(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "16", o); }
fn v185(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "16") }
fn b185(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "16").is_some_and(|v| v.verdadeiro()) }
fn t186(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "4 10", o); }
fn v186(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "4 10") }
fn b186(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "4 10").is_some_and(|v| v.verdadeiro()) }
fn t187(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "6 8", o); }
fn v187(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "6 8") }
fn b187(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "6 8").is_some_and(|v| v.verdadeiro()) }
fn t188(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "7 14", o); }
fn v188(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "7 14") }
fn b188(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "7 14").is_some_and(|v| v.verdadeiro()) }
fn t189(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 12", o); }
fn v189(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 12") }
fn b189(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 12").is_some_and(|v| v.verdadeiro()) }
fn t190(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 16", o); }
fn v190(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 16") }
fn b190(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 16").is_some_and(|v| v.verdadeiro()) }
fn t191(c: &C<'_>, o: &mut String) { a::poe_ou(c, "padding", "8 2", o); }
fn v191(c: &C<'_>) -> Option<V> { a::lida_ou(c, "padding", "8 2") }
fn b191(c: &C<'_>) -> bool { a::lida_ou(c, "padding", "8 2").is_some_and(|v| v.verdadeiro()) }
fn t192(c: &C<'_>, o: &mut String) { a::poe_ou(c, "page_spacing", "12", o); }
fn v192(c: &C<'_>) -> Option<V> { a::lida_ou(c, "page_spacing", "12") }
fn b192(c: &C<'_>) -> bool { a::lida_ou(c, "page_spacing", "12").is_some_and(|v| v.verdadeiro()) }
fn t193(c: &C<'_>, o: &mut String) { a::poe(c, "par.label", o); }
fn v193(c: &C<'_>) -> Option<V> { a::lida(c, "par.label") }
fn b193(c: &C<'_>) -> bool { a::lida(c, "par.label").is_some_and(|v| v.verdadeiro()) }
fn t194(c: &C<'_>, o: &mut String) { a::poe_ou(c, "par.value", "", o); }
fn v194(c: &C<'_>) -> Option<V> { a::lida_ou(c, "par.value", "") }
fn b194(c: &C<'_>) -> bool { a::lida_ou(c, "par.value", "").is_some_and(|v| v.verdadeiro()) }
fn t195(c: &C<'_>, o: &mut String) { a::poe(c, "par.value", o); }
fn v195(c: &C<'_>) -> Option<V> { a::lida(c, "par.value") }
fn b195(c: &C<'_>) -> bool { a::lida(c, "par.value").is_some_and(|v| v.verdadeiro()) }
fn t196(c: &C<'_>, o: &mut String) { a::poe_ou(c, "placeholder", "Digite um comando…", o); }
fn v196(c: &C<'_>) -> Option<V> { a::lida_ou(c, "placeholder", "Digite um comando…") }
fn b196(c: &C<'_>) -> bool { a::lida_ou(c, "placeholder", "Digite um comando…").is_some_and(|v| v.verdadeiro()) }
fn t197(c: &C<'_>, o: &mut String) { a::poe(c, "placeholder", o); }
fn v197(c: &C<'_>) -> Option<V> { a::lida(c, "placeholder") }
fn b197(c: &C<'_>) -> bool { a::lida(c, "placeholder").is_some_and(|v| v.verdadeiro()) }
fn t198(c: &C<'_>, o: &mut String) { a::poe_ou(c, "prefix", "", o); }
fn v198(c: &C<'_>) -> Option<V> { a::lida_ou(c, "prefix", "") }
fn b198(c: &C<'_>) -> bool { a::lida_ou(c, "prefix", "").is_some_and(|v| v.verdadeiro()) }
fn t199(c: &C<'_>, o: &mut String) { a::poe(c, "prefix", o); }
fn v199(c: &C<'_>) -> Option<V> { a::lida(c, "prefix") }
fn b199(c: &C<'_>) -> bool { a::lida(c, "prefix").is_some_and(|v| v.verdadeiro()) }
fn t200(c: &C<'_>, o: &mut String) { a::poe(c, "preview", o); }
fn v200(c: &C<'_>) -> Option<V> { a::lida(c, "preview") }
fn b200(c: &C<'_>) -> bool { a::lida(c, "preview").is_some_and(|v| v.verdadeiro()) }
fn t201(c: &C<'_>, o: &mut String) { a::poe_ou(c, "radius", "4", o); }
fn v201(c: &C<'_>) -> Option<V> { a::lida_ou(c, "radius", "4") }
fn b201(c: &C<'_>) -> bool { a::lida_ou(c, "radius", "4").is_some_and(|v| v.verdadeiro()) }
fn t202(c: &C<'_>, o: &mut String) { a::poe(c, "reject", o); }
fn v202(c: &C<'_>) -> Option<V> { a::lida(c, "reject") }
fn b202(c: &C<'_>) -> bool { a::lida(c, "reject").is_some_and(|v| v.verdadeiro()) }
fn t203(c: &C<'_>, o: &mut String) { a::poe_ou(c, "required", "false", o); }
fn v203(c: &C<'_>) -> Option<V> { a::lida_ou(c, "required", "false") }
fn b203(c: &C<'_>) -> bool { a::lida_ou(c, "required", "false").is_some_and(|v| v.verdadeiro()) }
fn t204(c: &C<'_>, o: &mut String) { a::poe(c, "row_class", o); }
fn v204(c: &C<'_>) -> Option<V> { a::lida(c, "row_class") }
fn b204(c: &C<'_>) -> bool { a::lida(c, "row_class").is_some_and(|v| v.verdadeiro()) }
fn t205(c: &C<'_>, o: &mut String) { a::poe_ou(c, "rules", "", o); }
fn v205(c: &C<'_>) -> Option<V> { a::lida_ou(c, "rules", "") }
fn b205(c: &C<'_>) -> bool { a::lida_ou(c, "rules", "").is_some_and(|v| v.verdadeiro()) }
fn t206(c: &C<'_>, o: &mut String) { a::poe(c, "selected", o); }
fn v206(c: &C<'_>) -> Option<V> { a::lida(c, "selected") }
fn b206(c: &C<'_>) -> bool { a::lida(c, "selected").is_some_and(|v| v.verdadeiro()) }
fn t207(c: &C<'_>, o: &mut String) { a::poe_ou(c, "shape", "box", o); }
fn v207(c: &C<'_>) -> Option<V> { a::lida_ou(c, "shape", "box") }
fn b207(c: &C<'_>) -> bool { a::lida_ou(c, "shape", "box").is_some_and(|v| v.verdadeiro()) }
fn t208(c: &C<'_>, o: &mut String) { a::poe_ou(c, "show", "true", o); }
fn v208(c: &C<'_>) -> Option<V> { a::lida_ou(c, "show", "true") }
fn b208(c: &C<'_>) -> bool { a::lida_ou(c, "show", "true").is_some_and(|v| v.verdadeiro()) }
fn t209(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "10", o); }
fn v209(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "10") }
fn b209(c: &C<'_>) -> bool { a::lida_ou(c, "size", "10").is_some_and(|v| v.verdadeiro()) }
fn t210(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "12", o); }
fn v210(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "12") }
fn b210(c: &C<'_>) -> bool { a::lida_ou(c, "size", "12").is_some_and(|v| v.verdadeiro()) }
fn t211(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "13", o); }
fn v211(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "13") }
fn b211(c: &C<'_>) -> bool { a::lida_ou(c, "size", "13").is_some_and(|v| v.verdadeiro()) }
fn t212(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "14", o); }
fn v212(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "14") }
fn b212(c: &C<'_>) -> bool { a::lida_ou(c, "size", "14").is_some_and(|v| v.verdadeiro()) }
fn t213(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "15", o); }
fn v213(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "15") }
fn b213(c: &C<'_>) -> bool { a::lida_ou(c, "size", "15").is_some_and(|v| v.verdadeiro()) }
fn t214(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "240", o); }
fn v214(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "240") }
fn b214(c: &C<'_>) -> bool { a::lida_ou(c, "size", "240").is_some_and(|v| v.verdadeiro()) }
fn t215(c: &C<'_>, o: &mut String) { a::poe_ou(c, "size", "40", o); }
fn v215(c: &C<'_>) -> Option<V> { a::lida_ou(c, "size", "40") }
fn b215(c: &C<'_>) -> bool { a::lida_ou(c, "size", "40").is_some_and(|v| v.verdadeiro()) }
fn t216(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_actions", "false", o); }
fn v216(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_actions", "false") }
fn b216(c: &C<'_>) -> bool { a::lida_ou(c, "slot_actions", "false").is_some_and(|v| v.verdadeiro()) }
fn t217(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_aside", "false", o); }
fn v217(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_aside", "false") }
fn b217(c: &C<'_>) -> bool { a::lida_ou(c, "slot_aside", "false").is_some_and(|v| v.verdadeiro()) }
fn t218(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_footer", "false", o); }
fn v218(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_footer", "false") }
fn b218(c: &C<'_>) -> bool { a::lida_ou(c, "slot_footer", "false").is_some_and(|v| v.verdadeiro()) }
fn t219(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_prefix", "false", o); }
fn v219(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_prefix", "false") }
fn b219(c: &C<'_>) -> bool { a::lida_ou(c, "slot_prefix", "false").is_some_and(|v| v.verdadeiro()) }
fn t220(c: &C<'_>, o: &mut String) { a::poe_ou(c, "slot_suffix", "false", o); }
fn v220(c: &C<'_>) -> Option<V> { a::lida_ou(c, "slot_suffix", "false") }
fn b220(c: &C<'_>) -> bool { a::lida_ou(c, "slot_suffix", "false").is_some_and(|v| v.verdadeiro()) }
fn t221(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "10", o); }
fn v221(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "10") }
fn b221(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "10").is_some_and(|v| v.verdadeiro()) }
fn t222(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "12", o); }
fn v222(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "12") }
fn b222(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "12").is_some_and(|v| v.verdadeiro()) }
fn t223(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "14", o); }
fn v223(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "14") }
fn b223(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "14").is_some_and(|v| v.verdadeiro()) }
fn t224(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "16", o); }
fn v224(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "16") }
fn b224(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "16").is_some_and(|v| v.verdadeiro()) }
fn t225(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "2", o); }
fn v225(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "2") }
fn b225(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "2").is_some_and(|v| v.verdadeiro()) }
fn t226(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "4", o); }
fn v226(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "4") }
fn b226(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "4").is_some_and(|v| v.verdadeiro()) }
fn t227(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "6", o); }
fn v227(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "6") }
fn b227(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "6").is_some_and(|v| v.verdadeiro()) }
fn t228(c: &C<'_>, o: &mut String) { a::poe_ou(c, "spacing", "8", o); }
fn v228(c: &C<'_>) -> Option<V> { a::lida_ou(c, "spacing", "8") }
fn b228(c: &C<'_>) -> bool { a::lida_ou(c, "spacing", "8").is_some_and(|v| v.verdadeiro()) }
fn t229(c: &C<'_>, o: &mut String) { a::poe(c, "src", o); }
fn v229(c: &C<'_>) -> Option<V> { a::lida(c, "src") }
fn b229(c: &C<'_>) -> bool { a::lida(c, "src").is_some_and(|v| v.verdadeiro()) }
fn t230(c: &C<'_>, o: &mut String) { a::poe(c, "steps", o); }
fn v230(c: &C<'_>) -> Option<V> { a::lida(c, "steps") }
fn b230(c: &C<'_>) -> bool { a::lida(c, "steps").is_some_and(|v| v.verdadeiro()) }
fn t231(c: &C<'_>, o: &mut String) { a::poe_ou(c, "subtitle_size", "13", o); }
fn v231(c: &C<'_>) -> Option<V> { a::lida_ou(c, "subtitle_size", "13") }
fn b231(c: &C<'_>) -> bool { a::lida_ou(c, "subtitle_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t232(c: &C<'_>, o: &mut String) { a::poe(c, "subtitle", o); }
fn v232(c: &C<'_>) -> Option<V> { a::lida(c, "subtitle") }
fn b232(c: &C<'_>) -> bool { a::lida(c, "subtitle").is_some_and(|v| v.verdadeiro()) }
fn t233(c: &C<'_>, o: &mut String) { a::poe(c, "sub", o); }
fn v233(c: &C<'_>) -> Option<V> { a::lida(c, "sub") }
fn b233(c: &C<'_>) -> bool { a::lida(c, "sub").is_some_and(|v| v.verdadeiro()) }
fn t234(c: &C<'_>, o: &mut String) { a::poe_ou(c, "suffix", "", o); }
fn v234(c: &C<'_>) -> Option<V> { a::lida_ou(c, "suffix", "") }
fn b234(c: &C<'_>) -> bool { a::lida_ou(c, "suffix", "").is_some_and(|v| v.verdadeiro()) }
fn t235(c: &C<'_>, o: &mut String) { a::poe(c, "suffix", o); }
fn v235(c: &C<'_>) -> Option<V> { a::lida(c, "suffix") }
fn b235(c: &C<'_>) -> bool { a::lida(c, "suffix").is_some_and(|v| v.verdadeiro()) }
fn t236(c: &C<'_>, o: &mut String) { a::poe(c, "tab.id", o); }
fn v236(c: &C<'_>) -> Option<V> { a::lida(c, "tab.id") }
fn b236(c: &C<'_>) -> bool { a::lida(c, "tab.id").is_some_and(|v| v.verdadeiro()) }
fn t237(c: &C<'_>, o: &mut String) { a::poe(c, "tab.label", o); }
fn v237(c: &C<'_>) -> Option<V> { a::lida(c, "tab.label") }
fn b237(c: &C<'_>) -> bool { a::lida(c, "tab.label").is_some_and(|v| v.verdadeiro()) }
fn t238(c: &C<'_>, o: &mut String) { a::poe(c, "tab_active_class", o); }
fn v238(c: &C<'_>) -> Option<V> { a::lida(c, "tab_active_class") }
fn b238(c: &C<'_>) -> bool { a::lida(c, "tab_active_class").is_some_and(|v| v.verdadeiro()) }
fn t239(c: &C<'_>, o: &mut String) { a::poe(c, "tab_class", o); }
fn v239(c: &C<'_>) -> Option<V> { a::lida(c, "tab_class") }
fn b239(c: &C<'_>) -> bool { a::lida(c, "tab_class").is_some_and(|v| v.verdadeiro()) }
fn t240(c: &C<'_>, o: &mut String) { a::poe_ou(c, "tab_padding", "7 14", o); }
fn v240(c: &C<'_>) -> Option<V> { a::lida_ou(c, "tab_padding", "7 14") }
fn b240(c: &C<'_>) -> bool { a::lida_ou(c, "tab_padding", "7 14").is_some_and(|v| v.verdadeiro()) }
fn t241(c: &C<'_>, o: &mut String) { a::poe_ou(c, "text_size", "12", o); }
fn v241(c: &C<'_>) -> Option<V> { a::lida_ou(c, "text_size", "12") }
fn b241(c: &C<'_>) -> bool { a::lida_ou(c, "text_size", "12").is_some_and(|v| v.verdadeiro()) }
fn t242(c: &C<'_>, o: &mut String) { a::poe(c, "text", o); }
fn v242(c: &C<'_>) -> Option<V> { a::lida(c, "text") }
fn b242(c: &C<'_>) -> bool { a::lida(c, "text").is_some_and(|v| v.verdadeiro()) }
fn t243(c: &C<'_>, o: &mut String) { a::poe(c, "title_class", o); }
fn v243(c: &C<'_>) -> Option<V> { a::lida(c, "title_class") }
fn b243(c: &C<'_>) -> bool { a::lida(c, "title_class").is_some_and(|v| v.verdadeiro()) }
fn t244(c: &C<'_>, o: &mut String) { a::poe_ou(c, "title_size", "13", o); }
fn v244(c: &C<'_>) -> Option<V> { a::lida_ou(c, "title_size", "13") }
fn b244(c: &C<'_>) -> bool { a::lida_ou(c, "title_size", "13").is_some_and(|v| v.verdadeiro()) }
fn t245(c: &C<'_>, o: &mut String) { a::poe_ou(c, "title_size", "16", o); }
fn v245(c: &C<'_>) -> Option<V> { a::lida_ou(c, "title_size", "16") }
fn b245(c: &C<'_>) -> bool { a::lida_ou(c, "title_size", "16").is_some_and(|v| v.verdadeiro()) }
fn t246(c: &C<'_>, o: &mut String) { a::poe(c, "titles", o); }
fn v246(c: &C<'_>) -> Option<V> { a::lida(c, "titles") }
fn b246(c: &C<'_>) -> bool { a::lida(c, "titles").is_some_and(|v| v.verdadeiro()) }
fn t247(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); }
fn v247(c: &C<'_>) -> Option<V> { a::lida(c, "title") }
fn b247(c: &C<'_>) -> bool { a::lida(c, "title").is_some_and(|v| v.verdadeiro()) }
fn t248(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); a::poe_ou(c, "slot_actions", "", o);  }
fn t249(c: &C<'_>, o: &mut String) { a::poe(c, "title", o); a::poe(c, "subtitle", o);  }
fn t250(c: &C<'_>, o: &mut String) { a::poe(c, "tooltip_delay", o); }
fn v250(c: &C<'_>) -> Option<V> { a::lida(c, "tooltip_delay") }
fn b250(c: &C<'_>) -> bool { a::lida(c, "tooltip_delay").is_some_and(|v| v.verdadeiro()) }
fn t251(c: &C<'_>, o: &mut String) { a::poe_ou(c, "tooltip", "", o); }
fn v251(c: &C<'_>) -> Option<V> { a::lida_ou(c, "tooltip", "") }
fn b251(c: &C<'_>) -> bool { a::lida_ou(c, "tooltip", "").is_some_and(|v| v.verdadeiro()) }
fn t252(c: &C<'_>, o: &mut String) { a::poe(c, "tooltip", o); }
fn v252(c: &C<'_>) -> Option<V> { a::lida(c, "tooltip") }
fn b252(c: &C<'_>) -> bool { a::lida(c, "tooltip").is_some_and(|v| v.verdadeiro()) }
fn t253(c: &C<'_>, o: &mut String) { a::poe(c, "valid", o); }
fn v253(c: &C<'_>) -> Option<V> { a::lida(c, "valid") }
fn b253(c: &C<'_>) -> bool { a::lida(c, "valid").is_some_and(|v| v.verdadeiro()) }
fn t254(c: &C<'_>, o: &mut String) { a::poe(c, "value", o); }
fn v254(c: &C<'_>) -> Option<V> { a::lida(c, "value") }
fn b254(c: &C<'_>) -> bool { a::lida(c, "value").is_some_and(|v| v.verdadeiro()) }
fn t255(c: &C<'_>, o: &mut String) { a::poe_ou(c, "variant", "info", o); }
fn v255(c: &C<'_>) -> Option<V> { a::lida_ou(c, "variant", "info") }
fn b255(c: &C<'_>) -> bool { a::lida_ou(c, "variant", "info").is_some_and(|v| v.verdadeiro()) }
fn t256(c: &C<'_>, o: &mut String) { a::poe_ou(c, "variant", "primary", o); }
fn v256(c: &C<'_>) -> Option<V> { a::lida_ou(c, "variant", "primary") }
fn b256(c: &C<'_>) -> bool { a::lida_ou(c, "variant", "primary").is_some_and(|v| v.verdadeiro()) }
fn t257(c: &C<'_>, o: &mut String) { a::poe_ou(c, "virtualize", "0", o); }
fn v257(c: &C<'_>) -> Option<V> { a::lida_ou(c, "virtualize", "0") }
fn b257(c: &C<'_>) -> bool { a::lida_ou(c, "virtualize", "0").is_some_and(|v| v.verdadeiro()) }
fn t258(c: &C<'_>, o: &mut String) { a::poe_ou(c, "width", "72", o); }
fn v258(c: &C<'_>) -> Option<V> { a::lida_ou(c, "width", "72") }
fn b258(c: &C<'_>) -> bool { a::lida_ou(c, "width", "72").is_some_and(|v| v.verdadeiro()) }
fn t259(c: &C<'_>, o: &mut String) { a::poe_ou(c, "width", "fill", o); }
fn v259(c: &C<'_>) -> Option<V> { a::lida_ou(c, "width", "fill") }
fn b259(c: &C<'_>) -> bool { a::lida_ou(c, "width", "fill").is_some_and(|v| v.verdadeiro()) }
pub static TEXTOS: &[a::Texto] = &[
a::Texto { fonte: "accordion-body {body_class}", texto: t0, valor: None, verdade: None },
a::Texto { fonte: "accordion-head {head_class}", texto: t1, valor: None, verdade: None },
a::Texto { fonte: "accordion-mark {mark_class}", texto: t2, valor: None, verdade: None },
a::Texto { fonte: "accordion-sub {sub_class}", texto: t3, valor: None, verdade: None },
a::Texto { fonte: "alert alert-{variant|info}", texto: t4, valor: None, verdade: None },
a::Texto { fonte: "alert-description {description_class}", texto: t5, valor: None, verdade: None },
a::Texto { fonte: "alert-icon alert-icon-{variant|info}", texto: t6, valor: None, verdade: None },
a::Texto { fonte: "alert-title {title_class}", texto: t7, valor: None, verdade: None },
a::Texto { fonte: "app:{on_accept}", texto: t8, valor: None, verdade: None },
a::Texto { fonte: "app:{on_action}", texto: t9, valor: None, verdade: None },
a::Texto { fonte: "app:{on_click}", texto: t10, valor: None, verdade: None },
a::Texto { fonte: "app:{on_close}", texto: t11, valor: None, verdade: None },
a::Texto { fonte: "app:{on_destructive}", texto: t12, valor: None, verdade: None },
a::Texto { fonte: "app:{on_reject}", texto: t13, valor: None, verdade: None },
a::Texto { fonte: "app:{on_select}:{cmd.id}", texto: t14, valor: None, verdade: None },
a::Texto { fonte: "avatar-fallback {fallback_class}", texto: t15, valor: None, verdade: None },
a::Texto { fonte: "avatar-initials {initials_class}", texto: t16, valor: None, verdade: None },
a::Texto { fonte: "badge-text {text_class}", texto: t17, valor: None, verdade: None },
a::Texto { fonte: "bbox-accept {accept_class}", texto: t18, valor: None, verdade: None },
a::Texto { fonte: "bbox-destructive {destructive_class}", texto: t19, valor: None, verdade: None },
a::Texto { fonte: "bbox-reject {reject_class}", texto: t20, valor: None, verdade: None },
a::Texto { fonte: "card-subtitle {subtitle_class}", texto: t21, valor: None, verdade: None },
a::Texto { fonte: "chip-close {close_class}", texto: t22, valor: None, verdade: None },
a::Texto { fonte: "chip-label {label_class}", texto: t23, valor: None, verdade: None },
a::Texto { fonte: "command-hint {hint_class}", texto: t24, valor: None, verdade: None },
a::Texto { fonte: "command-item {item_class}", texto: t25, valor: None, verdade: None },
a::Texto { fonte: "commandlink-desc {desc_class}", texto: t26, valor: None, verdade: None },
a::Texto { fonte: "commandlink-title {title_class}", texto: t27, valor: None, verdade: None },
a::Texto { fonte: "dec:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t28, valor: None, verdade: None },
a::Texto { fonte: "dl-label {label_class}", texto: t29, valor: None, verdade: None },
a::Texto { fonte: "dl-value {value_class}", texto: t30, valor: None, verdade: None },
a::Texto { fonte: "drawer-panel {panel_class}", texto: t31, valor: None, verdade: None },
a::Texto { fonte: "edit:{value}", texto: t32, valor: None, verdade: None },
a::Texto { fonte: "edit:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t33, valor: None, verdade: None },
a::Texto { fonte: "field-description {description_class}", texto: t34, valor: None, verdade: None },
a::Texto { fonte: "field-error {error_class}", texto: t35, valor: None, verdade: None },
a::Texto { fonte: "field-label {label_class}", texto: t36, valor: None, verdade: None },
a::Texto { fonte: "fontselect-item fontselect-item-sel {item_class} {selected_class}", texto: t37, valor: None, verdade: None },
a::Texto { fonte: "fontselect-item {item_class}", texto: t38, valor: None, verdade: None },
a::Texto { fonte: "frame-box {box_class}", texto: t39, valor: None, verdade: None },
a::Texto { fonte: "frame-filled {box_class}", texto: t40, valor: None, verdade: None },
a::Texto { fonte: "groupbox-frame {frame_class}", texto: t41, valor: None, verdade: None },
a::Texto { fonte: "groupbox-title {title_class}", texto: t42, valor: None, verdade: None },
a::Texto { fonte: "inc:{value}|{min|0}|{max|100}|{step|1}|{decimals|}", texto: t43, valor: None, verdade: None },
a::Texto { fonte: "inputgroup-addon {addon_class}", texto: t44, valor: None, verdade: None },
a::Texto { fonte: "kbd-text {text_class}", texto: t45, valor: None, verdade: None },
a::Texto { fonte: "listview-item listview-item-sel {item_class} {selected_class}", texto: t46, valor: None, verdade: None },
a::Texto { fonte: "listview-item {item_class}", texto: t47, valor: None, verdade: None },
a::Texto { fonte: "listview-sub {sub_class}", texto: t48, valor: None, verdade: None },
a::Texto { fonte: "notification-dot {dot_class}", texto: t49, valor: None, verdade: None },
a::Texto { fonte: "only:{value}|{id}", texto: t50, valor: None, verdade: None },
a::Texto { fonte: "pick:{mode|single}|{value}|{it.id}", texto: t51, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{fam}", texto: t52, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{opt.id}", texto: t53, valor: None, verdade: None },
a::Texto { fonte: "pick:{value}|{tab.id}", texto: t54, valor: None, verdade: None },
a::Texto { fonte: "sizegrip {grip_class}", texto: t55, valor: None, verdade: None },
a::Texto { fonte: "spinbox-step {step_class}", texto: t56, valor: None, verdade: None },
a::Texto { fonte: "splash-panel {panel_class}", texto: t57, valor: None, verdade: None },
a::Texto { fonte: "stackview-page {page_class}", texto: t58, valor: None, verdade: None },
a::Texto { fonte: "statusbar {bar_class}", texto: t59, valor: None, verdade: None },
a::Texto { fonte: "statusbar-message {message_class}", texto: t60, valor: None, verdade: None },
a::Texto { fonte: "tab tab-active {tab_class} {tab_active_class}", texto: t61, valor: None, verdade: None },
a::Texto { fonte: "tab {tab_class}", texto: t62, valor: None, verdade: None },
a::Texto { fonte: "tabs-page {page_class}", texto: t63, valor: None, verdade: None },
a::Texto { fonte: "toggle:{value}|{id}", texto: t64, valor: None, verdade: None },
a::Texto { fonte: "toolbar {bar_class}", texto: t65, valor: None, verdade: None },
a::Texto { fonte: "toolbutton-icon {icon_class}", texto: t66, valor: None, verdade: None },
a::Texto { fonte: "toolbutton-label {label_class}", texto: t67, valor: None, verdade: None },
a::Texto { fonte: "window:resize:{corner|se}", texto: t68, valor: None, verdade: None },
a::Texto { fonte: "{__dialog.decimals|0}", texto: t69, valor: Some(v69), verdade: Some(b69) },
a::Texto { fonte: "{__dialog.indeterminado|Trabalhando…}", texto: t70, valor: Some(v70), verdade: Some(b70) },
a::Texto { fonte: "{__dialog.kind}", texto: t71, valor: Some(v71), verdade: Some(b71) },
a::Texto { fonte: "{__dialog.label}", texto: t72, valor: Some(v72), verdade: Some(b72) },
a::Texto { fonte: "{__dialog.max|100}", texto: t73, valor: Some(v73), verdade: Some(b73) },
a::Texto { fonte: "{__dialog.min|0}", texto: t74, valor: Some(v74), verdade: Some(b74) },
a::Texto { fonte: "{__dialog.pct}", texto: t75, valor: Some(v75), verdade: Some(b75) },
a::Texto { fonte: "{__dialog.placeholder}", texto: t76, valor: Some(v76), verdade: Some(b76) },
a::Texto { fonte: "{__dialog.size|16}", texto: t77, valor: Some(v77), verdade: Some(b77) },
a::Texto { fonte: "{__dialog.size|220}", texto: t78, valor: Some(v78), verdade: Some(b78) },
a::Texto { fonte: "{__dialog.step|1}", texto: t79, valor: Some(v79), verdade: Some(b79) },
a::Texto { fonte: "{__dialog.value}", texto: t80, valor: Some(v80), verdade: Some(b80) },
a::Texto { fonte: "{accept}", texto: t81, valor: Some(v81), verdade: Some(b81) },
a::Texto { fonte: "{action_class}", texto: t82, valor: Some(v82), verdade: Some(b82) },
a::Texto { fonte: "{actions_class}", texto: t83, valor: Some(v83), verdade: Some(b83) },
a::Texto { fonte: "{action|}", texto: t84, valor: Some(v84), verdade: Some(b84) },
a::Texto { fonte: "{action}", texto: t85, valor: Some(v85), verdade: Some(b85) },
a::Texto { fonte: "{active_bold|true}", texto: t86, valor: Some(v86), verdade: Some(b86) },
a::Texto { fonte: "{active}", texto: t87, valor: Some(v87), verdade: Some(b87) },
a::Texto { fonte: "{align_y|center}", texto: t88, valor: Some(v88), verdade: Some(b88) },
a::Texto { fonte: "{anchor|top-right}", texto: t89, valor: Some(v89), verdade: Some(b89) },
a::Texto { fonte: "{back_label}", texto: t90, valor: Some(v90), verdade: Some(b90) },
a::Texto { fonte: "{background}", texto: t91, valor: Some(v91), verdade: Some(b91) },
a::Texto { fonte: "{badge_bg}", texto: t92, valor: Some(v92), verdade: Some(b92) },
a::Texto { fonte: "{badge_fg}", texto: t93, valor: Some(v93), verdade: Some(b93) },
a::Texto { fonte: "{badge_size|13}", texto: t94, valor: Some(v94), verdade: Some(b94) },
a::Texto { fonte: "{badge_text|Badge}", texto: t95, valor: Some(v95), verdade: Some(b95) },
a::Texto { fonte: "{bg}", texto: t96, valor: Some(v96), verdade: Some(b96) },
a::Texto { fonte: "{body_class}", texto: t97, valor: Some(v97), verdade: Some(b97) },
a::Texto { fonte: "{button_class}", texto: t98, valor: Some(v98), verdade: Some(b98) },
a::Texto { fonte: "{cancel_label}", texto: t99, valor: Some(v99), verdade: Some(b99) },
a::Texto { fonte: "{class}", texto: t100, valor: Some(v100), verdade: Some(b100) },
a::Texto { fonte: "{cmd.hint|}", texto: t101, valor: Some(v101), verdade: Some(b101) },
a::Texto { fonte: "{cmd.hint}", texto: t102, valor: Some(v102), verdade: Some(b102) },
a::Texto { fonte: "{cmd.label}", texto: t103, valor: Some(v103), verdade: Some(b103) },
a::Texto { fonte: "{cmd.label} {cmd.hint|} {cmd.keywords|}", texto: t104, valor: None, verdade: None },
a::Texto { fonte: "{cmd.shortcut|}", texto: t105, valor: Some(v105), verdade: Some(b105) },
a::Texto { fonte: "{cmd.shortcut}", texto: t106, valor: Some(v106), verdade: Some(b106) },
a::Texto { fonte: "{color|#45475A}", texto: t107, valor: Some(v107), verdade: Some(b107) },
a::Texto { fonte: "{content_class}", texto: t108, valor: Some(v108), verdade: Some(b108) },
a::Texto { fonte: "{corner|se}", texto: t109, valor: Some(v109), verdade: Some(b109) },
a::Texto { fonte: "{dec_text|−}", texto: t110, valor: Some(v110), verdade: Some(b110) },
a::Texto { fonte: "{dec_text|▾}", texto: t111, valor: Some(v111), verdade: Some(b111) },
a::Texto { fonte: "{description|}", texto: t112, valor: Some(v112), verdade: Some(b112) },
a::Texto { fonte: "{description}", texto: t113, valor: Some(v113), verdade: Some(b113) },
a::Texto { fonte: "{destructive}", texto: t114, valor: Some(v114), verdade: Some(b114) },
a::Texto { fonte: "{disabled|false}", texto: t115, valor: Some(v115), verdade: Some(b115) },
a::Texto { fonte: "{divider|true}", texto: t116, valor: Some(v116), verdade: Some(b116) },
a::Texto { fonte: "{duration|180}", texto: t117, valor: Some(v117), verdade: Some(b117) },
a::Texto { fonte: "{error|}", texto: t118, valor: Some(v118), verdade: Some(b118) },
a::Texto { fonte: "{error}", texto: t119, valor: Some(v119), verdade: Some(b119) },
a::Texto { fonte: "{fam}", texto: t120, valor: Some(v120), verdade: Some(b120) },
a::Texto { fonte: "{fg}", texto: t121, valor: Some(v121), verdade: Some(b121) },
a::Texto { fonte: "{field_class}", texto: t122, valor: Some(v122), verdade: Some(b122) },
a::Texto { fonte: "{filter}", texto: t123, valor: Some(v123), verdade: Some(b123) },
a::Texto { fonte: "{finish_label}", texto: t124, valor: Some(v124), verdade: Some(b124) },
a::Texto { fonte: "{flat|false}", texto: t125, valor: Some(v125), verdade: Some(b125) },
a::Texto { fonte: "{footer_class}", texto: t126, valor: Some(v126), verdade: Some(b126) },
a::Texto { fonte: "{form_control}", texto: t127, valor: Some(v127), verdade: Some(b127) },
a::Texto { fonte: "{glyph_class}", texto: t128, valor: Some(v128), verdade: Some(b128) },
a::Texto { fonte: "{glyph_size|11}", texto: t129, valor: Some(v129), verdade: Some(b129) },
a::Texto { fonte: "{glyph_size|15}", texto: t130, valor: Some(v130), verdade: Some(b130) },
a::Texto { fonte: "{head_padding|9 12}", texto: t131, valor: Some(v131), verdade: Some(b131) },
a::Texto { fonte: "{header_class}", texto: t132, valor: Some(v132), verdade: Some(b132) },
a::Texto { fonte: "{header|true}", texto: t133, valor: Some(v133), verdade: Some(b133) },
a::Texto { fonte: "{height|16}", texto: t134, valor: Some(v134), verdade: Some(b134) },
a::Texto { fonte: "{height|220}", texto: t135, valor: Some(v135), verdade: Some(b135) },
a::Texto { fonte: "{height|240}", texto: t136, valor: Some(v136), verdade: Some(b136) },
a::Texto { fonte: "{height|fill}", texto: t137, valor: Some(v137), verdade: Some(b137) },
a::Texto { fonte: "{icon_color}", texto: t138, valor: Some(v138), verdade: Some(b138) },
a::Texto { fonte: "{icon_size|16}", texto: t139, valor: Some(v139), verdade: Some(b139) },
a::Texto { fonte: "{icon_src}", texto: t140, valor: Some(v140), verdade: Some(b140) },
a::Texto { fonte: "{icon|}", texto: t141, valor: Some(v141), verdade: Some(b141) },
a::Texto { fonte: "{icon|●}", texto: t142, valor: Some(v142), verdade: Some(b142) },
a::Texto { fonte: "{icon}", texto: t143, valor: Some(v143), verdade: Some(b143) },
a::Texto { fonte: "{id}", texto: t144, valor: Some(v144), verdade: Some(b144) },
a::Texto { fonte: "{image_class}", texto: t145, valor: Some(v145), verdade: Some(b145) },
a::Texto { fonte: "{inc_text|+}", texto: t146, valor: Some(v146), verdade: Some(b146) },
a::Texto { fonte: "{inc_text|▴}", texto: t147, valor: Some(v147), verdade: Some(b147) },
a::Texto { fonte: "{initials|?}", texto: t148, valor: Some(v148), verdade: Some(b148) },
a::Texto { fonte: "{input_class}", texto: t149, valor: Some(v149), verdade: Some(b149) },
a::Texto { fonte: "{it.id}", texto: t150, valor: Some(v150), verdade: Some(b150) },
a::Texto { fonte: "{it.label}", texto: t151, valor: Some(v151), verdade: Some(b151) },
a::Texto { fonte: "{it.sub}", texto: t152, valor: Some(v152), verdade: Some(b152) },
a::Texto { fonte: "{items|__fonts}", texto: t153, valor: Some(v153), verdade: Some(b153) },
a::Texto { fonte: "{items}", texto: t154, valor: Some(v154), verdade: Some(b154) },
a::Texto { fonte: "{keys}", texto: t155, valor: Some(v155), verdade: Some(b155) },
a::Texto { fonte: "{label_class}", texto: t156, valor: Some(v156), verdade: Some(b156) },
a::Texto { fonte: "{label_position|top}", texto: t157, valor: Some(v157), verdade: Some(b157) },
a::Texto { fonte: "{label_width|140}", texto: t158, valor: Some(v158), verdade: Some(b158) },
a::Texto { fonte: "{label|}{slot_aside|}", texto: t159, valor: None, verdade: None },
a::Texto { fonte: "{label}", texto: t160, valor: Some(v160), verdade: Some(b160) },
a::Texto { fonte: "{label} {caret|▾}", texto: t161, valor: None, verdade: None },
a::Texto { fonte: "{layout|column}", texto: t162, valor: Some(v162), verdade: Some(b162) },
a::Texto { fonte: "{layout|horizontal}", texto: t163, valor: Some(v163), verdade: Some(b163) },
a::Texto { fonte: "{layout|icon}", texto: t164, valor: Some(v164), verdade: Some(b164) },
a::Texto { fonte: "{layout|stacked}", texto: t165, valor: Some(v165), verdade: Some(b165) },
a::Texto { fonte: "{list_class}", texto: t166, valor: Some(v166), verdade: Some(b166) },
a::Texto { fonte: "{max_height|320}", texto: t167, valor: Some(v167), verdade: Some(b167) },
a::Texto { fonte: "{message}", texto: t168, valor: Some(v168), verdade: Some(b168) },
a::Texto { fonte: "{mode|single}", texto: t169, valor: Some(v169), verdade: Some(b169) },
a::Texto { fonte: "{msg|}", texto: t170, valor: Some(v170), verdade: Some(b170) },
a::Texto { fonte: "{next_label}", texto: t171, valor: Some(v171), verdade: Some(b171) },
a::Texto { fonte: "{on_cancel}", texto: t172, valor: Some(v172), verdade: Some(b172) },
a::Texto { fonte: "{on_click}", texto: t173, valor: Some(v173), verdade: Some(b173) },
a::Texto { fonte: "{on_close}", texto: t174, valor: Some(v174), verdade: Some(b174) },
a::Texto { fonte: "{on_finish}", texto: t175, valor: Some(v175), verdade: Some(b175) },
a::Texto { fonte: "{on_remove}", texto: t176, valor: Some(v176), verdade: Some(b176) },
a::Texto { fonte: "{open}", texto: t177, valor: Some(v177), verdade: Some(b177) },
a::Texto { fonte: "{opt.id}", texto: t178, valor: Some(v178), verdade: Some(b178) },
a::Texto { fonte: "{opt.label}", texto: t179, valor: Some(v179), verdade: Some(b179) },
a::Texto { fonte: "{option_class}", texto: t180, valor: Some(v180), verdade: Some(b180) },
a::Texto { fonte: "{options_class}", texto: t181, valor: Some(v181), verdade: Some(b181) },
a::Texto { fonte: "{order|}", texto: t182, valor: Some(v182), verdade: Some(b182) },
a::Texto { fonte: "{padding|0}", texto: t183, valor: Some(v183), verdade: Some(b183) },
a::Texto { fonte: "{padding|12}", texto: t184, valor: Some(v184), verdade: Some(b184) },
a::Texto { fonte: "{padding|16}", texto: t185, valor: Some(v185), verdade: Some(b185) },
a::Texto { fonte: "{padding|4 10}", texto: t186, valor: Some(v186), verdade: Some(b186) },
a::Texto { fonte: "{padding|6 8}", texto: t187, valor: Some(v187), verdade: Some(b187) },
a::Texto { fonte: "{padding|7 14}", texto: t188, valor: Some(v188), verdade: Some(b188) },
a::Texto { fonte: "{padding|8 12}", texto: t189, valor: Some(v189), verdade: Some(b189) },
a::Texto { fonte: "{padding|8 16}", texto: t190, valor: Some(v190), verdade: Some(b190) },
a::Texto { fonte: "{padding|8 2}", texto: t191, valor: Some(v191), verdade: Some(b191) },
a::Texto { fonte: "{page_spacing|12}", texto: t192, valor: Some(v192), verdade: Some(b192) },
a::Texto { fonte: "{par.label}", texto: t193, valor: Some(v193), verdade: Some(b193) },
a::Texto { fonte: "{par.value|}", texto: t194, valor: Some(v194), verdade: Some(b194) },
a::Texto { fonte: "{par.value}", texto: t195, valor: Some(v195), verdade: Some(b195) },
a::Texto { fonte: "{placeholder|Digite um comando…}", texto: t196, valor: Some(v196), verdade: Some(b196) },
a::Texto { fonte: "{placeholder}", texto: t197, valor: Some(v197), verdade: Some(b197) },
a::Texto { fonte: "{prefix|}", texto: t198, valor: Some(v198), verdade: Some(b198) },
a::Texto { fonte: "{prefix}", texto: t199, valor: Some(v199), verdade: Some(b199) },
a::Texto { fonte: "{preview}", texto: t200, valor: Some(v200), verdade: Some(b200) },
a::Texto { fonte: "{radius|4}", texto: t201, valor: Some(v201), verdade: Some(b201) },
a::Texto { fonte: "{reject}", texto: t202, valor: Some(v202), verdade: Some(b202) },
a::Texto { fonte: "{required|false}", texto: t203, valor: Some(v203), verdade: Some(b203) },
a::Texto { fonte: "{row_class}", texto: t204, valor: Some(v204), verdade: Some(b204) },
a::Texto { fonte: "{rules|}", texto: t205, valor: Some(v205), verdade: Some(b205) },
a::Texto { fonte: "{selected}", texto: t206, valor: Some(v206), verdade: Some(b206) },
a::Texto { fonte: "{shape|box}", texto: t207, valor: Some(v207), verdade: Some(b207) },
a::Texto { fonte: "{show|true}", texto: t208, valor: Some(v208), verdade: Some(b208) },
a::Texto { fonte: "{size|10}", texto: t209, valor: Some(v209), verdade: Some(b209) },
a::Texto { fonte: "{size|12}", texto: t210, valor: Some(v210), verdade: Some(b210) },
a::Texto { fonte: "{size|13}", texto: t211, valor: Some(v211), verdade: Some(b211) },
a::Texto { fonte: "{size|14}", texto: t212, valor: Some(v212), verdade: Some(b212) },
a::Texto { fonte: "{size|15}", texto: t213, valor: Some(v213), verdade: Some(b213) },
a::Texto { fonte: "{size|240}", texto: t214, valor: Some(v214), verdade: Some(b214) },
a::Texto { fonte: "{size|40}", texto: t215, valor: Some(v215), verdade: Some(b215) },
a::Texto { fonte: "{slot_actions|false}", texto: t216, valor: Some(v216), verdade: Some(b216) },
a::Texto { fonte: "{slot_aside|false}", texto: t217, valor: Some(v217), verdade: Some(b217) },
a::Texto { fonte: "{slot_footer|false}", texto: t218, valor: Some(v218), verdade: Some(b218) },
a::Texto { fonte: "{slot_prefix|false}", texto: t219, valor: Some(v219), verdade: Some(b219) },
a::Texto { fonte: "{slot_suffix|false}", texto: t220, valor: Some(v220), verdade: Some(b220) },
a::Texto { fonte: "{spacing|10}", texto: t221, valor: Some(v221), verdade: Some(b221) },
a::Texto { fonte: "{spacing|12}", texto: t222, valor: Some(v222), verdade: Some(b222) },
a::Texto { fonte: "{spacing|14}", texto: t223, valor: Some(v223), verdade: Some(b223) },
a::Texto { fonte: "{spacing|16}", texto: t224, valor: Some(v224), verdade: Some(b224) },
a::Texto { fonte: "{spacing|2}", texto: t225, valor: Some(v225), verdade: Some(b225) },
a::Texto { fonte: "{spacing|4}", texto: t226, valor: Some(v226), verdade: Some(b226) },
a::Texto { fonte: "{spacing|6}", texto: t227, valor: Some(v227), verdade: Some(b227) },
a::Texto { fonte: "{spacing|8}", texto: t228, valor: Some(v228), verdade: Some(b228) },
a::Texto { fonte: "{src}", texto: t229, valor: Some(v229), verdade: Some(b229) },
a::Texto { fonte: "{steps}", texto: t230, valor: Some(v230), verdade: Some(b230) },
a::Texto { fonte: "{subtitle_size|13}", texto: t231, valor: Some(v231), verdade: Some(b231) },
a::Texto { fonte: "{subtitle}", texto: t232, valor: Some(v232), verdade: Some(b232) },
a::Texto { fonte: "{sub}", texto: t233, valor: Some(v233), verdade: Some(b233) },
a::Texto { fonte: "{suffix|}", texto: t234, valor: Some(v234), verdade: Some(b234) },
a::Texto { fonte: "{suffix}", texto: t235, valor: Some(v235), verdade: Some(b235) },
a::Texto { fonte: "{tab.id}", texto: t236, valor: Some(v236), verdade: Some(b236) },
a::Texto { fonte: "{tab.label}", texto: t237, valor: Some(v237), verdade: Some(b237) },
a::Texto { fonte: "{tab_active_class}", texto: t238, valor: Some(v238), verdade: Some(b238) },
a::Texto { fonte: "{tab_class}", texto: t239, valor: Some(v239), verdade: Some(b239) },
a::Texto { fonte: "{tab_padding|7 14}", texto: t240, valor: Some(v240), verdade: Some(b240) },
a::Texto { fonte: "{text_size|12}", texto: t241, valor: Some(v241), verdade: Some(b241) },
a::Texto { fonte: "{text}", texto: t242, valor: Some(v242), verdade: Some(b242) },
a::Texto { fonte: "{title_class}", texto: t243, valor: Some(v243), verdade: Some(b243) },
a::Texto { fonte: "{title_size|13}", texto: t244, valor: Some(v244), verdade: Some(b244) },
a::Texto { fonte: "{title_size|16}", texto: t245, valor: Some(v245), verdade: Some(b245) },
a::Texto { fonte: "{titles}", texto: t246, valor: Some(v246), verdade: Some(b246) },
a::Texto { fonte: "{title}", texto: t247, valor: Some(v247), verdade: Some(b247) },
a::Texto { fonte: "{title}{slot_actions|}", texto: t248, valor: None, verdade: None },
a::Texto { fonte: "{title}{subtitle}", texto: t249, valor: None, verdade: None },
a::Texto { fonte: "{tooltip_delay}", texto: t250, valor: Some(v250), verdade: Some(b250) },
a::Texto { fonte: "{tooltip|}", texto: t251, valor: Some(v251), verdade: Some(b251) },
a::Texto { fonte: "{tooltip}", texto: t252, valor: Some(v252), verdade: Some(b252) },
a::Texto { fonte: "{valid}", texto: t253, valor: Some(v253), verdade: Some(b253) },
a::Texto { fonte: "{value}", texto: t254, valor: Some(v254), verdade: Some(b254) },
a::Texto { fonte: "{variant|info}", texto: t255, valor: Some(v255), verdade: Some(b255) },
a::Texto { fonte: "{variant|primary}", texto: t256, valor: Some(v256), verdade: Some(b256) },
a::Texto { fonte: "{virtualize|0}", texto: t257, valor: Some(v257), verdade: Some(b257) },
a::Texto { fonte: "{width|72}", texto: t258, valor: Some(v258), verdade: Some(b258) },
a::Texto { fonte: "{width|fill}", texto: t259, valor: Some(v259), verdade: Some(b259) },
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
];
