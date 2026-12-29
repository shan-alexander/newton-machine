//! Conditional versions of `#[machine]` methods are preserved for rustc to select.
#![cfg(feature = "macros")]

use newton_machine::prelude::*;
use newton_machine::Sub;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Topology)]
enum Node {
    #[topology(root)]
    Root,
}

#[derive(IntoNode)]
#[into_node(Node)]
enum Chart {
    Root,
}

#[machine(model = u8, msg = u8, cmd = Cmd<u8>, view = u8, node_id = Node)]
impl Chart {
    #[cfg(feature = "serde")]
    pub fn init(_: ()) -> Boot<Self> {
        Boot::new(Chart::Root, 2, (), Cmd::none())
    }

    #[cfg(not(feature = "serde"))]
    pub fn init(_: ()) -> Boot<Self> {
        Boot::new(Chart::Root, 1, (), Cmd::none())
    }

    #[cfg(not(feature = "serde"))]
    fn update(&mut self, model: &mut u8, _: &mut (), msg: u8) -> Cmd<u8> {
        *model += msg;
        Cmd::single(1)
    }

    #[cfg(feature = "serde")]
    fn update(&mut self, model: &mut u8, _: &mut (), msg: u8) -> Cmd<u8> {
        *model += msg;
        Cmd::single(2)
    }

    #[cfg(test)]
    fn view(&self, model: &u8) -> u8 {
        model + 10
    }

    #[cfg(not(test))]
    fn view(&self, model: &u8) -> u8 {
        *model
    }

    #[cfg(not(feature = "serde"))]
    fn subscriptions(&self, _: &u8) -> Sub<u8> {
        Sub::single(1)
    }

    #[cfg(feature = "serde")]
    fn subscriptions(&self, _: &u8) -> Sub<u8> {
        Sub::single(2)
    }
}

#[test]
fn conditional_machine_methods_follow_their_cfg() {
    let (mut rt, _) = Runtime::<Chart>::boot(());
    let expected = if cfg!(feature = "serde") { 2 } else { 1 };
    assert_eq!(*rt.model(), expected);
    assert_eq!(rt.view(), expected + 10);
    assert_eq!(rt.subscriptions(), Sub::single(expected));
    assert_eq!(rt.apply(3), Cmd::single(expected));
    assert_eq!(*rt.model(), expected + 3);
}
