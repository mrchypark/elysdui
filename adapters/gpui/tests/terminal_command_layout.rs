use std::time::Duration;

use ely_gpui_component::{
    init_for_tests,
    terminal::{CommandBlock, CommandState},
};
use gpui::{
    AppContext as _, Context, IntoElement, Modifiers, ParentElement, Pixels, Render, Styled,
    TestAppContext, Window, div, px, size,
};

struct CommandHost {
    width: Pixels,
}

impl Render for CommandHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(self.width).child(CommandBlock::new(
            "terminal-command-layout",
            "~/Caller/workspace",
            "cargo run --example gallery --features terminal-preview",
            "error[E0308]: mismatched types\n  --> src/main.rs:66:21\n   |\n66 |     let count: u32 = tints.len();\n   |                ---   ^^^^^^^^^^^ expected `u32`, found `usize`",
            CommandState::Done {
                code: 0,
                took: Duration::from_secs(3),
            },
        ))
    }
}

#[gpui::test]
fn command_header_wraps_without_hiding_copy_actions(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for width in [390., 820.] {
        for rem in [16., 16. * 53. / 17.] {
            let (_, cx) = cx.add_window_view(move |window, _| {
                window.set_rem_size(px(rem));
                CommandHost { width: px(width) }
            });
            cx.simulate_resize(size(px(width), px(844.)));
            cx.run_until_parked();

            let block = cx
                .debug_bounds("terminal-command-block")
                .expect("command block");
            let details = cx
                .debug_bounds("terminal-command-details")
                .expect("command and metadata");
            let controls = cx
                .debug_bounds("terminal-command-controls")
                .expect("command controls");
            let command = cx
                .debug_bounds("terminal-command-command")
                .expect("command text");
            let metadata = cx
                .debug_bounds("terminal-command-metadata")
                .expect("command metadata");
            let output = cx
                .debug_bounds("terminal-command-output")
                .expect("command output");
            assert!(
                details.right() <= controls.left() || details.bottom() <= controls.top(),
                "details and controls must occupy separate horizontal or vertical space"
            );
            for text in [command, metadata] {
                assert!(
                    text.right() <= controls.left() || text.bottom() <= controls.top(),
                    "text and controls must not overlap"
                );
                assert!(
                    text.left() >= block.left()
                        && text.right() <= block.right()
                        && text.top() >= block.top()
                        && text.bottom() <= block.bottom(),
                    "text remains inside the command block"
                );
            }
            assert!(
                controls.right() <= block.right() && controls.bottom() <= block.bottom(),
                "controls remain inside the command block"
            );
            assert!(
                output.left() >= block.left()
                    && output.right() <= block.right()
                    && output.top() >= block.top()
                    && output.bottom() <= block.bottom(),
                "diagnostic output remains inside the command block"
            );

            let copy = cx
                .debug_bounds("terminal-command-copy-command")
                .expect("copy command control");
            cx.simulate_click(copy.center(), Modifiers::none());
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            assert_eq!(
                copied.as_deref(),
                Some("cargo run --example gallery --features terminal-preview"),
                "copy command action remains available"
            );
            let copy_output = cx
                .debug_bounds("terminal-command-copy-output")
                .expect("copy output control");
            cx.simulate_click(copy_output.center(), Modifiers::none());
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            assert_eq!(
                copied.as_deref(),
                Some(
                    "error[E0308]: mismatched types\n  --> src/main.rs:66:21\n   |\n66 |     let count: u32 = tints.len();\n   |                ---   ^^^^^^^^^^^ expected `u32`, found `usize`"
                ),
                "copy output preserves the caller diagnostic"
            );
        }
    }
}
