//! Machine d'états du cadre. Aucun appel Windows.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Locked,
    Unlocked,
    Moving,
    Minimized,
    Menu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    Client,
    Square,
    Menu,
    Notes,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    ShortClick,
    DragBegan,
    DragEnded,
    OpenMenu,
    CloseMenu,
    Front(Front),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fx {
    FocusSquare,
    ReleaseFocus,
    IgnoreClicks(bool),
    Topmost(bool),
    Minimize,
    Restore,
    HideSquare,
    ShowMenu,
    CloseMenu,
    PlaceOnce,
}

#[derive(Debug)]
pub struct Machine {
    pub phase: Phase,
    pub user_moved: bool,
    pub placed: bool,
}

impl Machine {
    pub fn new() -> Self {
        Self {
            phase: Phase::Locked,
            user_moved: false,
            placed: false,
        }
    }

    pub fn on(&mut self, event: Event) -> Vec<Fx> {
        if self.phase == Phase::Menu && event != Event::CloseMenu {
            return Vec::new();
        }
        if self.phase == Phase::Moving && event != Event::DragEnded {
            return Vec::new();
        }

        match (self.phase, event) {
            (Phase::Locked, Event::ShortClick) => {
                self.phase = Phase::Unlocked;
                vec![
                    Fx::FocusSquare,
                    Fx::IgnoreClicks(false),
                    Fx::Topmost(false),
                ]
            }
            (Phase::Unlocked, Event::ShortClick) => {
                self.phase = Phase::Locked;
                vec![
                    Fx::ReleaseFocus,
                    Fx::IgnoreClicks(true),
                    Fx::Topmost(true),
                ]
            }
            (Phase::Unlocked, Event::DragBegan) => {
                self.phase = Phase::Moving;
                self.user_moved = true;
                vec![Fx::IgnoreClicks(false)]
            }
            (Phase::Moving, Event::DragEnded) => {
                self.phase = Phase::Unlocked;
                vec![Fx::IgnoreClicks(false), Fx::Topmost(false)]
            }
            (Phase::Locked | Phase::Unlocked, Event::OpenMenu) => {
                self.phase = Phase::Menu;
                vec![Fx::HideSquare, Fx::ShowMenu]
            }
            (Phase::Menu, Event::CloseMenu) => {
                self.phase = Phase::Unlocked;
                vec![
                    Fx::CloseMenu,
                    Fx::FocusSquare,
                    Fx::IgnoreClicks(false),
                    Fx::Topmost(false),
                ]
            }
            (_, Event::Front(front)) => self.on_front(front),
            _ => Vec::new(),
        }
    }

    fn on_front(&mut self, front: Front) -> Vec<Fx> {
        match (self.phase, front) {
            (Phase::Minimized, Front::Client) => {
                self.phase = Phase::Locked;
                self.restore(true)
            }
            (Phase::Minimized, Front::Square) => {
                self.phase = Phase::Unlocked;
                vec![
                    Fx::FocusSquare,
                    Fx::IgnoreClicks(false),
                    Fx::Topmost(true),
                ]
            }
            (Phase::Locked, Front::Other) => {
                self.phase = Phase::Minimized;
                vec![Fx::Topmost(false), Fx::Minimize]
            }
            (Phase::Locked, Front::Square) => Vec::new(),
            (Phase::Locked, Front::Client) => {
                let place = self.want_place();
                if place {
                    self.placed = true;
                }
                let mut fx = vec![Fx::Topmost(true)];
                if place {
                    fx.push(Fx::PlaceOnce);
                }
                fx
            }
            (Phase::Unlocked, Front::Client) => {
                self.phase = Phase::Locked;
                vec![Fx::IgnoreClicks(true), Fx::Topmost(true)]
            }
            (Phase::Unlocked, Front::Other) => {
                self.phase = Phase::Minimized;
                vec![Fx::Topmost(false), Fx::Minimize]
            }
            _ => Vec::new(),
        }
    }

    fn restore(&mut self, from_client: bool) -> Vec<Fx> {
        let place = from_client && self.want_place();
        if place {
            self.placed = true;
        }
        let mut fx = vec![Fx::Restore, Fx::IgnoreClicks(true), Fx::Topmost(true)];
        if place {
            fx.push(Fx::PlaceOnce);
        }
        fx
    }

    fn want_place(&self) -> bool {
        !self.user_moved && !self.placed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_click_unlocks_then_locks() {
        let mut machine = Machine::new();
        let fx = machine.on(Event::ShortClick);
        assert_eq!(machine.phase, Phase::Unlocked);
        assert!(fx.contains(&Fx::FocusSquare));

        let fx = machine.on(Event::ShortClick);
        assert_eq!(machine.phase, Phase::Locked);
        assert!(fx.contains(&Fx::ReleaseFocus));
    }

    #[test]
    fn drag_from_locked_does_nothing() {
        let mut machine = Machine::new();
        assert!(machine.on(Event::DragBegan).is_empty());
        assert_eq!(machine.phase, Phase::Locked);
        assert!(!machine.user_moved);
    }

    #[test]
    fn drag_ends_unlocked_and_marks_user_move() {
        let mut machine = Machine::new();
        machine.on(Event::ShortClick);
        machine.on(Event::DragBegan);
        assert_eq!(machine.phase, Phase::Moving);
        assert!(machine.user_moved);
        machine.on(Event::DragEnded);
        assert_eq!(machine.phase, Phase::Unlocked);
    }

    #[test]
    fn other_window_minimizes_when_locked() {
        let mut machine = Machine::new();
        let fx = machine.on(Event::Front(Front::Other));
        assert_eq!(machine.phase, Phase::Minimized);
        assert!(fx.contains(&Fx::Minimize));
    }

    #[test]
    fn return_to_client_restores_locked_and_places_once() {
        let mut machine = Machine::new();
        machine.on(Event::Front(Front::Other));
        let fx = machine.on(Event::Front(Front::Client));
        assert_eq!(machine.phase, Phase::Locked);
        assert!(fx.contains(&Fx::Restore));
        assert!(fx.contains(&Fx::PlaceOnce));
        assert!(machine.placed);

        let _fx = machine.on(Event::Front(Front::Other));
        assert_eq!(machine.phase, Phase::Minimized);
        let fx = machine.on(Event::Front(Front::Client));
        assert!(!fx.contains(&Fx::PlaceOnce));
    }

    #[test]
    fn user_move_skips_auto_place() {
        let mut machine = Machine::new();
        machine.on(Event::ShortClick);
        machine.on(Event::DragBegan);
        machine.on(Event::DragEnded);
        let fx = machine.on(Event::Front(Front::Client));
        assert_eq!(machine.phase, Phase::Locked);
        assert!(!fx.contains(&Fx::PlaceOnce));
    }

    #[test]
    fn blur_to_client_locks_without_minimize() {
        let mut machine = Machine::new();
        machine.on(Event::ShortClick);
        let fx = machine.on(Event::Front(Front::Client));
        assert_eq!(machine.phase, Phase::Locked);
        assert!(!fx.contains(&Fx::Minimize));
        assert!(fx.iter().any(|effect| matches!(effect, Fx::Topmost(true))));
    }

    #[test]
    fn blur_to_other_minimizes() {
        let mut machine = Machine::new();
        machine.on(Event::ShortClick);
        let fx = machine.on(Event::Front(Front::Other));
        assert_eq!(machine.phase, Phase::Minimized);
        assert!(fx.contains(&Fx::Minimize));
    }

    #[test]
    fn alt_tab_onto_square_unlocks() {
        let mut machine = Machine::new();
        machine.on(Event::Front(Front::Other));
        let fx = machine.on(Event::Front(Front::Square));
        assert_eq!(machine.phase, Phase::Unlocked);
        assert!(fx.contains(&Fx::FocusSquare));
        assert!(fx.iter().any(|effect| matches!(effect, Fx::Topmost(true))));
    }

    #[test]
    fn locked_foreground_stays_locked_and_topmost() {
        let mut machine = Machine::new();
        let fx = machine.on(Event::Front(Front::Square));
        assert_eq!(machine.phase, Phase::Locked);
        assert!(fx.is_empty());
    }

    #[test]
    fn menu_ignores_foreground_until_explicit_return() {
        let mut machine = Machine::new();
        machine.on(Event::ShortClick);
        let fx = machine.on(Event::OpenMenu);
        assert_eq!(machine.phase, Phase::Menu);
        assert!(fx.contains(&Fx::HideSquare));
        assert!(machine.on(Event::Front(Front::Client)).is_empty());
        assert!(machine.on(Event::Front(Front::Other)).is_empty());
        assert_eq!(machine.phase, Phase::Menu);

        let fx = machine.on(Event::CloseMenu);
        assert_eq!(machine.phase, Phase::Unlocked);
        assert!(fx.contains(&Fx::FocusSquare));
        assert!(fx.contains(&Fx::CloseMenu));
    }

    #[test]
    fn open_menu_from_locked() {
        let mut machine = Machine::new();
        let fx = machine.on(Event::OpenMenu);
        assert_eq!(machine.phase, Phase::Menu);
        assert!(fx.contains(&Fx::HideSquare));
        assert!(fx.contains(&Fx::ShowMenu));
    }

    #[test]
    fn notes_does_not_hide_or_unlock() {
        let mut locked = Machine::new();
        assert!(locked.on(Event::Front(Front::Notes)).is_empty());
        assert_eq!(locked.phase, Phase::Locked);

        let mut open = Machine::new();
        open.on(Event::ShortClick);
        assert!(open.on(Event::Front(Front::Notes)).is_empty());
        assert_eq!(open.phase, Phase::Unlocked);
    }
}
