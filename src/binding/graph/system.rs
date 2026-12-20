use anyhow::anyhow;
use bevy::{
    ecs::{
        change_detection::Tick,
        system::{ReadOnlySystem, RunSystemError, System, SystemIn},
    },
    prelude::World,
};
use std::ops::{Deref, DerefMut};

/// Lifecycle bookkeeping for systems executed outside Bevy's schedule executor.
/// The initialized last_run is a sentinel, not evidence of an ancient execution.
pub(super) struct GraphSystem<S: System + ?Sized> {
    system: Box<S>,
    initial_tick: Option<Tick>,
}

impl<S: System + ?Sized> GraphSystem<S> {
    pub fn new(system: Box<S>) -> Self {
        Self {
            system,
            initial_tick: None,
        }
    }

    pub fn initialize(&mut self, world: &mut World) {
        self.system.initialize(world);
        self.initial_tick = Some(self.system.get_last_run());
    }

    pub fn check_change_tick(&mut self, now: Tick) {
        if self.initial_tick == Some(self.system.get_last_run()) {
            // Preserve Bevy's first-run semantics, including delayed starts.
            // Adapters may skip their inner system when inputs are missing:
            // keep treating it as unrun until its actual last_run advances.
            let initial = Tick::new(now.get().wrapping_sub(Tick::MAX.get()));
            self.system.set_last_run(initial);
            self.initial_tick = Some(initial);
        } else {
            self.initial_tick = None;
            clamp_last_run(self.system.as_mut(), now);
        }
    }

}

// Graph systems return `anyhow::Result`. Since Bevy 0.17 running a system also
// validates its parameters and reports that separately, so these flatten the
// two layers back into one result.
impl<T, S: System<Out = anyhow::Result<T>> + ?Sized> GraphSystem<S> {
    /// Runs the system; unavailable parameters come back as an error.
    pub fn run(&mut self, input: SystemIn<'_, S>, world: &mut World) -> anyhow::Result<T> {
        self.system.run(input, world).map_err(run_error)?
    }
}

impl<T, S: ReadOnlySystem<Out = anyhow::Result<T>> + ?Sized> GraphSystem<S> {
    /// Runs the read-only system; unavailable parameters come back as an error.
    pub fn run_readonly(&mut self, input: SystemIn<'_, S>, world: &World) -> anyhow::Result<T> {
        self.system.run_readonly(input, world).map_err(run_error)?
    }
}

/// Keeps a system's last_run from becoming too old to compare against.
///
/// Bevy only hands `CheckChangeTicks` to its own storage and observers now, so
/// systems kept outside a schedule clamp it the same way `Tick::check_tick` does.
pub(super) fn clamp_last_run<S: System + ?Sized>(system: &mut S, now: Tick) {
    let age = now.get().wrapping_sub(system.get_last_run().get());
    if age > Tick::MAX.get() {
        let clamped = Tick::new(now.get().wrapping_sub(Tick::MAX.get()));
        system.set_last_run(clamped);
        // Same warning Bevy logs from its own age check.
        tracing::warn!(
            "System '{}' has not run for {} ticks. \
            Changes older than {} ticks will not be detected.",
            system.name(),
            Tick::MAX.get(),
            Tick::MAX.get() - 1,
        );
    }
}

/// `RunSystemError` is not a std error, so it can't go through `?` into anyhow.
pub(super) fn run_error(error: RunSystemError) -> anyhow::Error {
    anyhow!("{error}")
}

impl<S: System + ?Sized> Deref for GraphSystem<S> {
    type Target = S;
    fn deref(&self) -> &S {
        &self.system
    }
}
impl<S: System + ?Sized> DerefMut for GraphSystem<S> {
    fn deref_mut(&mut self) -> &mut S {
        &mut self.system
    }
}
