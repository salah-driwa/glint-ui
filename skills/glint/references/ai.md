# `glint::components::ai`

## API

### ChatRole

```rust
ChatRole::{User, Assistant, System}
```

### ChatBubble

One message. The user's sits to the right, the assistant's to the left.

```rust
pub fn new(id: impl Into<ElementId>, role: ChatRole) -> Self
pub fn avatar(mut self, avatar: impl IntoElement) -> Self
pub fn image(mut self, source: impl Into<ImageSource>) -> Self
pub fn reaction(mut self, label: impl Into<SharedString>, count: usize, mine: bool) -> Self
pub fn on_react(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn text(mut self, text: impl Into<SharedString>) -> Self
pub fn name(mut self, name: impl Into<SharedString>) -> Self
pub fn time(mut self, time: impl Into<SharedString>) -> Self
pub fn copyable(mut self) -> Self
```

### MessageList

A scrolling column of messages that stays with the newest one, also while it grows, until the reader scrolls up. A button then takes them back.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn handle(mut self, handle: &ScrollHandle) -> Self
```

### PromptInput

The box a prompt is typed into. Enter sends, Shift+Enter starts a new line. Children are placed in the toolbar, left of the send button.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn busy(mut self, busy: bool) -> Self
pub fn attachments(mut self, names: impl IntoIterator<Item = SharedString>) -> Self
pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn on_stop(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_attach(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_remove_attachment(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### SuggestionChips

Follow-up prompts to click, arriving one after another.

```rust
pub fn new( id: impl Into<ElementId>, suggestions: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### ThinkingIndicator

Shown while nothing has been answered yet: hopping dots and a label with light running through it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
```

### StreamingText

Text that writes itself out. Text appended later carries on from where it was.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn speed(mut self, speed: f32) -> Self
```

### ReasoningPanel

The model's reasoning, folded away once it has finished.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn running(mut self, running: bool) -> Self
pub fn seconds(mut self, seconds: u32) -> Self
```

### ToolStatus

```rust
ToolStatus::{Pending, Running, Done, Failed}
```

### ToolCallCard

A tool the agent ran; click to see what went in and came out.

```rust
pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self
pub fn summary(mut self, summary: impl Into<SharedString>) -> Self
pub fn status(mut self, status: ToolStatus) -> Self
pub fn input(mut self, input: impl Into<SharedString>) -> Self
pub fn output(mut self, output: impl Into<SharedString>) -> Self
```

### PlanSteps

A numbered plan with a line joining the steps.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn step(mut self, title: impl Into<SharedString>, status: ToolStatus) -> Self
pub fn detail(mut self, detail: impl Into<SharedString>) -> Self
```

### Source

A page an answer was taken from.

```rust
pub fn new( title: impl Into<SharedString>, url: impl Into<SharedString>, snippet: impl Into<SharedString>, ) -> Self
pub fn domain(&self) -> SharedString
```

### SourcesList

"3 sources", opening into a row of cards.

```rust
pub fn new(id: impl Into<ElementId>, sources: impl IntoIterator<Item = Source>) -> Self
```

### InlineCitation

A small number inside a sentence that shows its source on hover. Put it in a wrapping row with the words around it.

```rust
pub fn new(id: impl Into<ElementId>, number: usize, source: Source) -> Self
```

### ModelOption

One choice in a [`ModelSelector`].

```rust
pub fn new( name: impl Into<SharedString>, description: impl Into<SharedString>, icon: impl Into<SharedString>, ) -> Self
```

### ModelSelector

A compact dropdown of models. The chosen one is marked with a tint.

```rust
pub fn new(id: impl Into<ElementId>, options: impl IntoIterator<Item = ModelOption>) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### TermLine

One line of a [`Terminal`].

```rust
TermLine::{Command, Output, Success, Error}
```

### Terminal

A terminal window, optionally typing itself out.

```rust
pub fn new(id: impl Into<ElementId>, lines: impl IntoIterator<Item = TermLine>) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn typing(mut self, typing: bool) -> Self
pub fn height(mut self, height: f32) -> Self
```

### TestStatus

```rust
TestStatus::{Passed, Failed, Skipped}
```

### TestCase

One test and how it went.

```rust
pub fn new(name: impl Into<SharedString>, status: TestStatus, millis: u32) -> Self
pub fn message(mut self, message: impl Into<SharedString>) -> Self
```

### TestResults

A test run: totals, a proportion bar and one row per test.

```rust
pub fn new(id: impl Into<ElementId>, cases: impl IntoIterator<Item = TestCase>) -> Self
```

### VoicePhase

```rust
VoicePhase::{Listening, Thinking, Done, Problem}
```

### VoicePill

The dark capsule shown while someone talks, after BoardLocal: it changes size with what it has to say.

```rust
pub fn new(id: impl Into<ElementId>, phase: VoicePhase) -> Self
pub fn level(mut self, level: f32) -> Self
pub fn words(mut self, words: impl Into<SharedString>) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### ChatBubble

```rust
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
```

### MessageList

```rust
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
```

### PromptInput

```rust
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
```

### SuggestionChips

```rust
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
```

### ThinkingIndicator

```rust
fn thinking(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_8()
        .child(ThinkingIndicator::new("plain"))
        .child(ThinkingIndicator::new("searching").label("Searching the codebase"))
        .into_any_element()
}
```

### StreamingText

```rust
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
```

### ReasoningPanel

```rust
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
```

### ToolCallCard

```rust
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
```

### PlanSteps

```rust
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
```

### SourcesList

```rust
fn sources(_: &mut Window, _: &mut App) -> AnyElement {
    SourcesList::new("sources", some_sources()).into_any_element()
}
```

### InlineCitation

```rust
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
```

### ModelSelector

```rust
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
```

### Terminal

```rust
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
```

### TestResults

```rust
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
```

### VoicePill

```rust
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
```

### Attachment

```rust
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
```

### Marker

```rust
fn markers(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .w_full()
        .child(Marker::new("Ana joined the conversation").icon("user"))
        .child(Marker::new("Today").kind(MarkerKind::Separator))
        .child(Marker::new("Unread messages").kind(MarkerKind::Separator).tone(Tone::Accent))
        .child(Marker::new("Messages are end-to-end encrypted").icon("lock").kind(MarkerKind::Bordered))
        .into_any_element()
}
```

### Questionnaire

```rust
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
```

### Markdown

```rust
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
```

### Chat reactions

```rust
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
```
