use glint::components::workbench::{Attachment, Marker, MarkerKind, Questionnaire, Upload};
use glint::{
    components::{
        ai::*,
        button::{Button, ButtonVariant, Size},
    },
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("ChatBubble", "User, assistant and system messages", chat_bubble),
        demo("MessageList", "Stays at the newest message", message_list),
        demo(
            "PromptInput",
            "Enter sends, Shift+Enter breaks the line",
            prompt_input,
        ),
        demo(
            "SuggestionChips",
            "Follow-ups that arrive one by one",
            suggestion_chips,
        ),
        demo(
            "ThinkingIndicator",
            "Hopping dots and a shimmering label",
            thinking,
        ),
        demo("StreamingText", "An answer writing itself", streaming),
        demo("ReasoningPanel", "Folds away when finished", reasoning),
        demo("ToolCallCard", "What the agent ran; click to open", tool_calls),
        demo("PlanSteps", "Progress through a plan", plan),
        demo("SourcesList", "Where the answer came from", sources),
        demo("InlineCitation", "Hover a number to see its source", citation),
        demo("ModelSelector", "A compact model dropdown", model_selector),
        demo("Terminal", "Typed output with replay and copy", terminal),
        demo("TestResults", "A test run; open a failure", test_results),
        demo("VoicePill", "The voice capsule from BoardLocal", voice_pill),
        demo("Attachment", "Files with upload, failure and remove", attachments),
        demo("Marker", "Quiet rows between messages", markers),
        demo("Questionnaire", "One question at a time", questionnaire),
        demo(
            "Markdown",
            "Rich answers, code with a copy button, streaming in",
            markdown,
        ),
        demo("Chat reactions", "Your own avatar and reactions", reactions),
    ]
}

fn chat_bubble(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(ChatBubble::new("system", ChatRole::System).text("Conversation started"))
        .child(
            ChatBubble::new("user", ChatRole::User)
                .text("How do I animate a knob in GPUI?")
                .time("09:41"),
        )
        .child(
            ChatBubble::new("assistant", ChatRole::Assistant)
                .name("Assistant")
                .time("09:41")
                .text("Give the element a spring and move its left edge to the new target.")
                .copyable(),
        )
        .into_any_element()
}

fn message_list(window: &mut Window, cx: &mut App) -> AnyElement {
    let count = keyed("count", window, cx, || 3usize);
    let shown = *count.read(cx);
    let mut list = MessageList::new("list").h(px(240.0));
    for i in 0..shown {
        let role = if i % 2 == 0 {
            ChatRole::User
        } else {
            ChatRole::Assistant
        };
        list = list.child(ChatBubble::new(("message", i), role).text(format!("Message number {}", i + 1)));
    }
    column()
        .child(list)
        .child(
            Button::new("add")
                .label("Add a message")
                .icon("sparkles")
                .size(Size::Sm)
                .variant(ButtonVariant::Secondary)
                .on_click(move |_, _, cx| update(&count, cx, |c| *c += 1)),
        )
        .into_any_element()
}

fn prompt_input(window: &mut Window, cx: &mut App) -> AnyElement {
    let sent = keyed("sent", window, cx, SharedString::default);
    let busy = keyed("busy", window, cx, || false);
    let files = keyed("files", window, cx, || vec![SharedString::from("drawing.step")]);
    let (last, is_busy, names) = (sent.read(cx).clone(), *busy.read(cx), files.read(cx).clone());
    let (submit_busy, stop_busy) = (busy.clone(), busy.clone());
    let (add, remove) = (files.clone(), files.clone());
    column()
        .child(
            PromptInput::new("prompt")
                .busy(is_busy)
                .attachments(names)
                .on_attach(move |_, cx| {
                    update(&add, cx, |f| {
                        let name = format!("file-{}.pdf", f.len() + 1);
                        f.push(name.into());
                    })
                })
                .on_remove_attachment(move |ix, _, cx| {
                    let ix = *ix;
                    update(&remove, cx, |f| {
                        if ix < f.len() {
                            f.remove(ix);
                        }
                    })
                })
                .on_submit(move |text, _, cx| {
                    let text = text.clone();
                    update(&sent, cx, |s| *s = text);
                    update(&submit_busy, cx, |b| *b = true);
                })
                .on_stop(move |_, cx| update(&stop_busy, cx, |b| *b = false))
                .child(ModelSelector::new("in-prompt", models())),
        )
        .when(!last.is_empty(), |d| d.child(label(format!("Sent: {last}"), cx)))
        .into_any_element()
}

fn suggestion_chips(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("picked", window, cx, SharedString::default);
    let last = picked.read(cx).clone();
    column()
        .child(
            SuggestionChips::new(
                "chips",
                ["Explain this", "Make it shorter", "Add a test", "Show an example"],
            )
            .on_select(move |text, _, cx| {
                let text = text.clone();
                update(&picked, cx, |p| *p = text);
            }),
        )
        .when(!last.is_empty(), |d| {
            d.child(label(format!("Picked: {last}"), cx))
        })
        .into_any_element()
}

fn thinking(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_8()
        .child(ThinkingIndicator::new("plain"))
        .child(ThinkingIndicator::new("searching").label("Searching the codebase"))
        .into_any_element()
}

fn streaming(window: &mut Window, cx: &mut App) -> AnyElement {
    let run = keyed("run", window, cx, || 0usize);
    let n = *run.read(cx);
    column()
        .child(StreamingText::new(
            ("stream", n),
            "A spring keeps its velocity when the target moves, so quick repeated clicks \
             stay smooth instead of restarting from zero each time.",
        ))
        .child(
            Button::new("again")
                .label("Play again")
                .icon("rotate-ccw")
                .size(Size::Sm)
                .variant(ButtonVariant::Secondary)
                .on_click(move |_, _, cx| update(&run, cx, |r| *r += 1)),
        )
        .into_any_element()
}

fn reasoning(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            ReasoningPanel::new(
                "done",
                "The question is about animation. A tween restarts on every change, a spring \
                 does not, so a spring is the better answer here.",
            )
            .seconds(4),
        )
        .child(
            ReasoningPanel::new("running", "Comparing the two ways of animating the knob...").running(true),
        )
        .into_any_element()
}

fn tool_calls(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            ToolCallCard::new("read", "read_file")
                .summary("src/motion.rs")
                .status(ToolStatus::Done)
                .input("{ \"path\": \"src/motion.rs\" }")
                .output("162 lines"),
        )
        .child(
            ToolCallCard::new("search", "search")
                .summary("with_spring")
                .status(ToolStatus::Running)
                .input("{ \"query\": \"with_spring\" }"),
        )
        .child(
            ToolCallCard::new("write", "write_file")
                .summary("src/knob.rs")
                .status(ToolStatus::Failed)
                .output("Permission denied"),
        )
        .into_any_element()
}

fn plan(window: &mut Window, cx: &mut App) -> AnyElement {
    let at = keyed("at", window, cx, || 1usize);
    let now = *at.read(cx);
    let mut steps = PlanSteps::new("plan");
    for (ix, title) in ["Read the code", "Write the component", "Add a demo", "Review"]
        .into_iter()
        .enumerate()
    {
        let status = match ix.cmp(&now) {
            std::cmp::Ordering::Less => ToolStatus::Done,
            std::cmp::Ordering::Equal => ToolStatus::Running,
            std::cmp::Ordering::Greater => ToolStatus::Pending,
        };
        steps = steps.step(title, status);
        if ix == 1 {
            steps = steps.detail("crates/glint/src/components");
        }
    }
    column()
        .child(steps)
        .child(
            Button::new("next")
                .label("Next step")
                .size(Size::Sm)
                .variant(ButtonVariant::Secondary)
                .on_click(move |_, _, cx| update(&at, cx, |a| *a = (*a + 1) % 5)),
        )
        .into_any_element()
}

fn some_sources() -> Vec<Source> {
    vec![
        Source::new(
            "GPUI documentation",
            "https://www.gpui.rs/",
            "A fast, GPU accelerated UI framework for Rust.",
        ),
        Source::new(
            "Spring animations",
            "https://en.wikipedia.org/wiki/Damping",
            "How a damped spring settles on its target.",
        ),
        Source::new(
            "The Rust book",
            "https://doc.rust-lang.org/book/",
            "Closures, traits and ownership.",
        ),
    ]
}

fn sources(_: &mut Window, _: &mut App) -> AnyElement {
    SourcesList::new("sources", some_sources()).into_any_element()
}

fn citation(_: &mut Window, _: &mut App) -> AnyElement {
    let mut found = some_sources().into_iter();
    let mut sentence = div().flex().flex_wrap().items_center().gap_1().pt(px(100.0));
    for (ix, part) in [
        "GPUI draws on the graphics card",
        "and a damped spring gives movement its feel",
    ]
    .into_iter()
    .enumerate()
    {
        for word in part.split(' ') {
            sentence = sentence.child(word);
        }
        if let Some(source) = found.next() {
            sentence = sentence.child(InlineCitation::new(("cite", ix), ix + 1, source));
        }
    }
    sentence.into_any_element()
}

fn models() -> Vec<ModelOption> {
    vec![
        ModelOption::new("Fast", "Short, quick answers", "zap"),
        ModelOption::new("Balanced", "Good for most work", "sparkles"),
        ModelOption::new("Deep", "Thinks longer", "brain"),
    ]
}

fn model_selector(window: &mut Window, cx: &mut App) -> AnyElement {
    let model = keyed("model", window, cx, || 1usize);
    let current = *model.read(cx);
    row()
        .child(
            ModelSelector::new("models", models())
                .selected(current)
                .on_change(move |ix, _, cx| {
                    let ix = *ix;
                    update(&model, cx, |m| *m = ix);
                }),
        )
        .into_any_element()
}

fn terminal(_: &mut Window, _: &mut App) -> AnyElement {
    Terminal::new(
        "terminal",
        [
            TermLine::Command("cargo test".into()),
            TermLine::Output("   Compiling glint v0.1.0".into()),
            TermLine::Output("    Running unittests src/lib.rs".into()),
            TermLine::Success("test result: ok. 12 passed; 0 failed".into()),
            TermLine::Command("git push".into()),
            TermLine::Error("error: failed to push some refs".into()),
        ],
    )
    .title("glint-ui")
    .typing(true)
    .height(170.0)
    .into_any_element()
}

fn test_results(_: &mut Window, _: &mut App) -> AnyElement {
    TestResults::new(
        "results",
        [
            TestCase::new("motion::lerp", TestStatus::Passed, 2),
            TestCase::new("motion::stagger", TestStatus::Passed, 3),
            TestCase::new("theme::series_wraps", TestStatus::Failed, 14)
                .message("assertion failed: left == right\n  left: 7\n right: 8"),
            TestCase::new("overlay::flips", TestStatus::Skipped, 0),
            TestCase::new("presence::unmounts", TestStatus::Passed, 221),
        ],
    )
    .into_any_element()
}

fn voice_pill(window: &mut Window, cx: &mut App) -> AnyElement {
    let at = keyed("phase", window, cx, || 0usize);
    let now = *at.read(cx);
    let phase = match now {
        0 | 1 => VoicePhase::Listening,
        2 => VoicePhase::Thinking,
        3 => VoicePhase::Done {
            said: "add a card for the invoice".into(),
            did: "Card added".into(),
        },
        _ => VoicePhase::Problem("No microphone found".into()),
    };
    let mut pill = VoicePill::new("pill", phase).level(0.6);
    if now == 1 {
        pill = pill.words("add a card for the invoice");
    }
    column()
        .items_center()
        .child(div().flex().items_center().h(px(70.0)).child(pill))
        .child(
            Button::new("change")
                .label("Next state")
                .icon("mic")
                .size(Size::Sm)
                .variant(ButtonVariant::Secondary)
                .on_click(move |_, _, cx| update(&at, cx, |a| *a = (*a + 1) % 5)),
        )
        .into_any_element()
}

fn attachments(window: &mut Window, cx: &mut App) -> AnyElement {
    let gone = keyed("gone", window, cx, Vec::<usize>::new);
    let retried = keyed("retried", window, cx, || false);
    let files = [
        ("brief.pdf", "PDF · 1.2 MB", "file-text", Upload::Done),
        ("render.png", "Image · 4.8 MB", "image", Upload::Sending(0.62)),
        ("scan.zip", "ZIP · 31 MB", "file", Upload::Failed("Larger than 20 MB".into())),
    ];
    let mut list = column();
    for (ix, (name, meta, icon, state)) in files.into_iter().enumerate() {
        if gone.read(cx).contains(&ix) {
            continue;
        }
        let (gone, retried_now) = (gone.clone(), retried.clone());
        let state = match state {
            Upload::Failed(_) if *retried.read(cx) => Upload::Sending(0.1),
            other => other,
        };
        list = list.child(
            Attachment::new(("file", ix), name)
                .meta(meta)
                .icon(icon)
                .state(state)
                .on_retry(move |_, cx| update(&retried_now, cx, |r| *r = true))
                .on_remove(move |_, cx| update(&gone, cx, |g| g.push(ix))),
        );
    }
    list.into_any_element()
}

fn markers(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .w_full()
        .child(Marker::new("Ana joined the conversation").icon("user"))
        .child(Marker::new("Today").kind(MarkerKind::Separator))
        .child(Marker::new("Unread messages").kind(MarkerKind::Separator).tone(Tone::Accent))
        .child(Marker::new("Messages are end-to-end encrypted").icon("lock").kind(MarkerKind::Bordered))
        .into_any_element()
}

fn questionnaire(window: &mut Window, cx: &mut App) -> AnyElement {
    let sent = keyed("sent", window, cx, || false);
    let finished = *sent.read(cx);
    column()
        .w(px(360.0))
        .child(
            Questionnaire::new("plan")
                .question("What are you building?", ["A desktop tool", "A dashboard", "A game launcher"])
                .question("Which theme should it use?", ["Dark", "Light", "Follow the system"])
                .question("How much motion?", ["Lively", "Subtle", "None"])
                .on_finish(move |_, _, cx| update(&sent, cx, |s| *s = true)),
        )
        .when(finished, |d| d.child(label("Answers sent", cx)))
        .into_any_element()
}

const ANSWER: &str = "### Springs\n\nGive the element a **spring** and move its `left` edge.\n\n\
- It overshoots a little\n- It can be retargeted midway\n\n```rust\nel.with_spring(id, spring, |el, v| el.left(px(v)))\n```\n\n\
| Spring | Feel |\n|---|---|\n| SNAPPY | quick |\n| GENTLE | soft |\n";

fn markdown(window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = keyed("shown", window, cx, || ANSWER.len());
    let at = *shown.read(cx);
    if at < ANSWER.len() {
        let shown = shown.clone();
        window.on_next_frame(move |_, cx| {
            update(&shown, cx, |s| *s = (*s + 3).min(ANSWER.len()))
        });
    }
    column()
        .w(px(440.0))
        .child(
            glint::components::text::Markdown::new("answer", &ANSWER[..at])
                .streaming(at < ANSWER.len()),
        )
        .child(
            Button::new("replay")
                .label("Stream it again")
                .size(Size::Sm)
                .variant(ButtonVariant::Secondary)
                .on_click(move |_, _, cx| update(&shown, cx, |s| *s = 0)),
        )
        .into_any_element()
}

fn reactions(window: &mut Window, cx: &mut App) -> AnyElement {
    let mine = keyed("mine", window, cx, || [false, false]);
    let chosen = *mine.read(cx);
    ChatBubble::new("reacted", ChatRole::Assistant)
        .avatar(
            div()
                .size(px(28.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(cx.theme().accent)
                .text_color(cx.theme().accent_fg)
                .child("G"),
        )
        .text("Done. The build passes.")
        .reaction("\u{1F44D}", 2 + chosen[0] as usize, chosen[0])
        .reaction("\u{1F389}", 1 + chosen[1] as usize, chosen[1])
        .on_react(move |ix, _, cx| {
            let ix = *ix;
            update(&mine, cx, |m| m[ix] = !m[ix]);
        })
        .into_any_element()
}
