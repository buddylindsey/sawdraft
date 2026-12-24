#![cfg(feature = "gui")]
#[path = "support/quit.rs"]
#[allow(unused_imports)]
mod support;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use support::*;

#[test]
fn replacement_clock_starts_its_own_period_after_slow_initialization() {
    if isolated("replacement_clock_starts_its_own_period_after_slow_initialization") {
        return;
    }
    for direct in [false, true] {
        let dir = Scratch::new();
        let path = dir.file("primary.json");
        fixture(&path);
        let mut ui = Ui::new(&path, direct);
        // Deterministically model startup crossing a tick before dependency injection.
        ui.editor()
            .set_autosave_clock(Box::new(|| Duration::from_secs(30)));
        ui.settle();
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        ui.editor().set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let gate = Gate::install(&mut ui);
        ui.type_width("42");
        ui.enter();
        clock.store(999, Ordering::SeqCst);
        ui.settle();
        assert_eq!(
            gate.count(),
            0,
            "replacement keeps the full one-second period"
        );
        clock.store(1000, Ordering::SeqCst);
        let accepted = gate.started(&mut ui);
        assert_eq!(
            accepted.cabinet("base").unwrap().2.width,
            sawdraft::measure::Length::whole(42)
        );
        gate.finish(Ok(()));
        ui.until("replacement clock write must complete", |s, _| {
            !s.editor().session.dirty
        });
        assert_eq!(
            sawdraft::persistence::load_project(&path).unwrap(),
            accepted
        );
    }
}

#[test]
fn replacement_clock_preserves_held_write_and_actionable_failure() {
    if isolated("replacement_clock_preserves_held_write_and_actionable_failure") {
        return;
    }
    let dir = Scratch::new();
    let path = dir.file("primary.json");
    fixture(&path);
    let mut ui = Ui::new(&path, false);
    let gate = Gate::install(&mut ui);
    ui.type_width("42");
    ui.close();
    let accepted = gate.started(&mut ui);
    ui.editor()
        .set_autosave_clock(Box::new(|| Duration::from_secs(20)));
    ui.settle();
    ui.stays();
    assert_eq!(gate.count(), 1);
    owned(&path);
    gate.finish(Err("injected storage failure".into()));
    ui.until("failure remains actionable", |s, _| {
        s.editor().widget_rects.contains_key("autosave.retry")
    });
    ui.editor().set_autosave_clock(Box::new(|| Duration::ZERO));
    ui.editor()
        .set_autosave_clock(Box::new(|| Duration::from_secs(40)));
    ui.settle();
    ui.stays();
    assert_eq!(gate.count(), 1, "clock replacement cannot implicitly retry");
    assert_eq!(ui.editor().session.project(), &accepted);
    ui.click("autosave.retry");
    assert_eq!(gate.started(&mut ui), accepted);
    gate.finish(Ok(()));
    ui.exited_once();
    assert_eq!(
        sawdraft::persistence::load_project(&path).unwrap(),
        accepted
    );
}
