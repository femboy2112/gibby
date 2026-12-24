//! G2 experiment. No live window, IPC, renderer or input path.
//! The host owns both slots and stamps queued work before a switch or resize.
use super::{Lease, Slot};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Geometry {
    width: u32,
    height: u32,
    scale_milli: u32,
}

const ODD: Geometry = Geometry {
    width: 2003,
    height: 1127,
    scale_milli: 1250,
};

#[derive(Clone, PartialEq, Eq)]
struct View {
    origin: usize,
    lease: Lease,
    generation: u64,
    geometry: Geometry,
}

struct Window {
    origins: [Slot; 2],
    selected: Option<View>,
    generation: u64,
}

impl Window {
    fn new() -> Self {
        Self {
            origins: ["left", "right"].map(|id| Slot::new(id).unwrap()),
            selected: None,
            generation: 0,
        }
    }

    fn attach(&mut self, index: usize) -> Lease {
        let slot = &mut self.origins[index];
        let lease = slot.offer().unwrap();
        assert!(slot.activate(&lease));
        lease
    }

    // Only trusted host transitions call this. Every mapping change creates
    // a fresh generation, even when the same dimensions recur.
    fn show(&mut self, origin: usize, lease: &Lease, geometry: Geometry) -> Option<View> {
        if !self.origins.get(origin)?.accepts_frame(lease) {
            return None;
        }
        self.selected = None;
        if geometry.width == 0 || geometry.height == 0 || geometry.scale_milli == 0 {
            return None;
        }
        self.generation = self.generation.checked_add(1)?;
        let view = View {
            origin,
            lease: lease.clone(),
            generation: self.generation,
            geometry,
        };
        self.selected = Some(view.clone());
        Some(view)
    }

    fn visible(&self, queued: &View) -> bool {
        self.selected.as_ref() == Some(queued)
            && self.origins[queued.origin].accepts_frame(&queued.lease)
    }

    fn pointer(&self, queued: &View, x: u32, y: u32) -> bool {
        self.visible(queued) && x < queued.geometry.width && y < queued.geometry.height
    }

    fn return_to_terminal(&mut self) {
        self.selected = None;
    }

    fn disconnect(&mut self, origin: usize, lease: &Lease) -> bool {
        if !self
            .origins
            .get_mut(origin)
            .is_some_and(|slot| slot.finish(lease))
        {
            return false;
        }
        if self.selected.as_ref().is_some_and(|v| v.origin == origin) {
            self.selected = None;
        }
        true
    }
}

#[test]
fn two_live_origins_cannot_both_drive_the_window() {
    let mut w = Window::new();
    let a = w.attach(0);
    let b = w.attach(1);
    // Negative control. A per-slot gate alone admits both frames.
    assert!(w.origins[0].accepts_frame(&a) && w.origins[1].accepts_frame(&b));
    let left = w.show(0, &a, ODD).unwrap();
    assert!(w.show(0, &b, ODD).is_none());
    assert!(w.visible(&left));
    let right = w.show(1, &b, ODD).unwrap();
    assert!(w.visible(&right) && !w.visible(&left));
    assert!(!w.pointer(&left, 0, 0));
    // A -> B -> A revives neither old mapping. A is still attached.
    let again = w.show(0, &a, ODD).unwrap();
    assert!(w.visible(&again) && !w.visible(&left) && !w.visible(&right));
    assert!(w.disconnect(1, &b));
    assert!(w.visible(&again));
    assert!(w.disconnect(0, &a));
    assert!(w.selected.is_none() && !w.visible(&again));
    let fresh = w.attach(0);
    assert!(w.show(0, &a, ODD).is_none());
    let current = w.show(0, &fresh, ODD).unwrap();
    assert!(!w.disconnect(0, &a));
    assert!(w.visible(&current) && !w.visible(&again));
    // Asynchronous invalidation before the window handles its own close event.
    w.origins[0].restore();
    assert!(!w.visible(&current));
}

#[test]
fn terminal_return_hides_without_revoking() {
    let mut w = Window::new();
    let a = w.attach(0);
    let old = w.show(0, &a, ODD).unwrap();
    assert!(!w.disconnect(usize::MAX, &a));
    assert!(w.show(usize::MAX, &a, ODD).is_none());
    assert!(w.visible(&old));
    w.return_to_terminal();
    assert!(!w.visible(&old) && !w.pointer(&old, 0, 0));
    assert!(w.origins[0].accepts_frame(&a));
    let again = w.show(0, &a, ODD).unwrap();
    assert!(w.visible(&again) && !w.visible(&old));
}

#[test]
fn geometry_round_trip_invalidates_queued_work() {
    let mut w = Window::new();
    let a = w.attach(0);
    let first = w.show(0, &a, ODD).unwrap();
    assert!(w.pointer(&first, 2002, 1126));
    assert!(!w.pointer(&first, 2003, 0) && !w.pointer(&first, 0, 1127));
    let dpi = w
        .show(
            0,
            &a,
            Geometry {
                scale_milli: 1500,
                ..ODD
            },
        )
        .unwrap();
    assert!(!w.pointer(&first, 1, 1) && w.pointer(&dpi, 1, 1));
    let small = w.show(0, &a, Geometry { width: 321, ..ODD }).unwrap();
    assert!(!w.visible(&dpi) && !w.pointer(&small, 321, 0));
    let last = w.show(0, &a, ODD).unwrap();
    assert!(w.visible(&last) && !w.visible(&first) && !w.visible(&small));
    assert!(w.show(0, &a, Geometry { width: 0, ..ODD }).is_none());
    assert!(w.selected.is_none() && !w.visible(&last));
}

#[test]
fn same_labels_and_generation_do_not_authorize_another_window() {
    let mut first = Window::new();
    let mut second = Window::new();
    let a = first.attach(0);
    let b = second.attach(0);
    let local = second.show(0, &b, ODD).unwrap();
    let foreign = first.show(0, &a, ODD).unwrap();
    assert!(!second.visible(&foreign));
    assert!(second.show(0, &a, ODD).is_none());
    assert!(second.visible(&local));
}

#[test]
fn exhausted_mapping_generation_fails_closed() {
    let mut w = Window::new();
    let a = w.attach(0);
    w.generation = u64::MAX - 1;
    let last = w.show(0, &a, ODD).unwrap();
    assert!(w.show(0, &a, ODD).is_none());
    assert!(w.selected.is_none() && !w.visible(&last));
    assert!(w.show(0, &a, ODD).is_none());
}
