//! Keeps a closed thing on screen until its exit animation has played.

use std::time::Duration;

use gpui::{App, ElementId, Window};

use crate::state::keyed;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Entering,
    Exiting,
}

impl Phase {
    /// Turn animation progress `t` (0 to 1) into visibility (0 hidden, 1 shown).
    pub fn visibility(self, t: f32) -> f32 {
        match self {
            Phase::Entering => t,
            Phase::Exiting => 1.0 - t,
        }
    }

    /// For animation ids, so entering and exiting each start from the beginning.
    pub fn key(self) -> &'static str {
        match self {
            Phase::Entering => "in",
            Phase::Exiting => "out",
        }
    }
}

struct PresenceState {
    open: bool,
    mounted: bool,
    /// Counts closes, so a stale timer cannot unmount a reopened element.
    generation: u64,
}

/// `None` when there is nothing to draw, else which way it is moving.
pub fn presence(
    id: impl Into<ElementId>,
    open: bool,
    exit: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Option<Phase> {
    let state = keyed(id, window, cx, || PresenceState {
        open: false,
        mounted: false,
        generation: 0,
    });
    let (was_open, mounted) = {
        let s = state.read(cx);
        (s.open, s.mounted)
    };

    if open && !was_open {
        state.update(cx, |s, _| {
            s.open = true;
            s.mounted = true;
            s.generation += 1;
        });
    } else if !open && was_open {
        let generation = state.update(cx, |s, _| {
            s.open = false;
            s.generation += 1;
            s.generation
        });
        let weak = state.downgrade();
        window
            .spawn(cx, async move |cx| {
                cx.background_executor().timer(exit).await;
                cx.update(|_, cx| {
                    weak.update(cx, |s, cx| {
                        if s.generation == generation {
                            s.mounted = false;
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .ok();
            })
            .detach();
    }

    if open {
        Some(Phase::Entering)
    } else if mounted || was_open {
        Some(Phase::Exiting)
    } else {
        None
    }
}
