//! Native pointer gestures keep the complete selection through Restore.
use super::join_tests::{answer, call, draw, opened, root, shell};
use crate::list::bench::real_cx;
use gpui::{point, px, Modifiers, VisualTestContext};

#[test]
fn trash_ctrl_click_restores_both_marked_rows() {
    let mut cx = real_cx();
    let window = root(&mut cx);
    opened(&mut cx, window);
    let centre = call(&mut cx, window, "trashRowCentre", &["1"]);
    let coords: Vec<f32> = centre
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    let mut visual = VisualTestContext::from_window(window.into(), &cx);
    visual.simulate_click(
        point(px(coords[0]), px(coords[1])),
        Modifiers {
            control: true,
            ..Modifiers::none()
        },
    );
    shell(&mut cx, window, |shell, _, cx| {
        let pane = shell.trash.as_ref().unwrap().pane.clone();
        assert_eq!(pane.read(cx).view().selected_count(), 2);
        pane.update(cx, |pane, cx| {
            pane.right_click(Some(1), coords[0], coords[1], cx);
            pane.menu_action(Some("restoreTrashSelection"), cx);
        });
        let view = pane.read(cx).view();
        assert_eq!(view.pending_op, "restore");
        assert_eq!(view.selection.uris(), ["trash:///alpha", "trash:///beta"]);
    });
}

#[test]
fn trash_shift_click_requests_a_range_and_restore_keeps_its_token() {
    let mut cx = real_cx();
    let window = root(&mut cx);
    opened(&mut cx, window);
    let centre = call(&mut cx, window, "trashRowCentre", &["1"]);
    let coords: Vec<f32> = centre
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    let mut visual = VisualTestContext::from_window(window.into(), &cx);
    visual.simulate_click(
        point(px(coords[0]), px(coords[1])),
        Modifiers {
            shift: true,
            ..Modifiers::none()
        },
    );
    shell(&mut cx, window, |shell, _, cx| {
        assert_eq!(
            shell
                .trash
                .as_ref()
                .unwrap()
                .pane
                .read(cx)
                .view()
                .pending_op,
            "select"
        );
    });
    answer(
        &mut cx,
        window,
        "select",
        r#", "selectionToken":91,"selectionCount":2"#,
    );
    answer(
        &mut cx,
        window,
        "window",
        r#", "total":2,"start":0,"selectionToken":91,"selectionCount":2,"rows":[{"uri":"trash:///alpha","original":"/private/alpha.txt","identity":"alpha-identity","bulkSelected":true},{"uri":"trash:///beta","original":"/private/beta.txt","identity":"beta-identity","bulkSelected":true}]"#,
    );
    draw(&mut cx, window);
    shell(&mut cx, window, |shell, _, cx| {
        shell.trash.as_ref().unwrap().pane.update(cx, |pane, cx| {
            assert_eq!(pane.view().selected_count(), 2);
            pane.right_click(Some(1), coords[0], coords[1], cx);
            pane.menu_action(Some("restoreTrashSelection"), cx);
            assert_eq!(pane.view().selection.token, 91);
            assert_eq!(pane.view().pending_op, "restore");
        });
    });
}
