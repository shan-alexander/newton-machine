//! Macro XOR chart: Topology + IntoNode + #[machine] + perform!
//!
//! The handwritten twin is the toggle in benches/apply.rs. Same kinematics.

use newton_machine::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Topology)]
enum Node {
    #[topology(root)]
    Root,
    #[topology(parent = Root)]
    Off,
    #[topology(parent = Root)]
    On,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoNode)]
#[into_node(Node)]
enum Chart {
    Off,
    On,
}

#[derive(Clone, Copy, Debug)]
enum Msg {
    Toggle,
}

impl Transitional for Chart {
    type Ctx = u32;
    type Hist = ();
    type Cmd = Cmd<u8>;

    fn enter(&mut self, node: Node, ctx: &mut u32, _: &mut ()) -> Cmd<u8> {
        if node == Node::On {
            *ctx += 1;
            Cmd::single(1)
        } else {
            Cmd::none()
        }
    }
}

#[machine(
    model = u32,
    msg = Msg,
    cmd = Cmd<u8>,
    view = bool,
    node_id = Node
)]
impl Chart {
    fn init(_: ()) -> Boot<Self> {
        Boot::new(Chart::Off, 0, (), Cmd::none())
    }

    fn update(&mut self, model: &mut u32, hist: &mut (), msg: Msg) -> Cmd<u8> {
        match (*self, msg) {
            (Chart::Off, Msg::Toggle) => newton_machine::perform!(self, Chart::On, model, hist),
            (Chart::On, Msg::Toggle) => newton_machine::perform!(self, Chart::Off, model, hist),
        }
    }

    fn view(&self, _: &u32) -> bool {
        matches!(self, Chart::On)
    }
}

#[test]
fn toggle_and_in_state() {
    let (mut rt, _) = Runtime::<Chart>::boot(());
    assert!(rt.in_state(Node::Off));
    assert!(rt.in_state(Node::Root));
    assert!(!rt.in_state(Node::On));
    assert!(!rt.view());

    let cmd = rt.apply(Msg::Toggle);
    assert_eq!(cmd.len(), 1);
    assert!(rt.in_state(Node::On));
    assert!(rt.in_state(Node::Root));
    assert!(!rt.in_state(Node::Off));
    assert_eq!(*rt.model(), 1);
    assert!(rt.view());

    let _ = rt.apply(Msg::Toggle);
    assert!(rt.in_state(Node::Off));
    assert!(!rt.view());
}

#[test]
fn configuration_lists_leaf_then_root() {
    let (rt, _) = Runtime::<Chart>::boot(());
    let mut out = [Node::Root; 4];
    let n = rt.configuration(&mut out);
    assert_eq!(&out[..n], &[Node::Off, Node::Root]);
}

/// Optional `Machine` methods written inside the `#[machine]` block.
mod optional_methods {
    use super::{Node, Topology};
    use newton_machine::prelude::*;
    use newton_machine::rtc::{rtc_n, unwrap_storm, Inbox};

    #[derive(Clone, Copy, Debug, PartialEq, Eq, IntoNode)]
    #[into_node(Node)]
    enum Pump {
        Off,
        On,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Msg {
        Start,
        /// Always queues itself again: a storm.
        Spin,
        Clock,
    }

    #[machine(model = (), msg = Msg, cmd = Cmd<u8>, view = bool, node_id = Node)]
    impl Pump {
        fn init(_: ()) -> Boot<Self> {
            Boot::new(Pump::Off, (), (), Cmd::none())
        }

        fn update(&mut self, model: &mut (), hist: &mut (), msg: Msg) -> Cmd<u8> {
            unwrap_storm(self.try_update(model, hist, msg))
        }

        fn try_update(&mut self, _: &mut (), _: &mut (), msg: Msg) -> Result<Cmd<u8>, Storm> {
            rtc_n::<_, _, _, 4>(msg, |m, inbox: &mut Inbox<Msg, 4>| {
                match m {
                    Msg::Start => *self = Pump::On,
                    Msg::Spin => inbox.push(Msg::Spin),
                    Msg::Clock => {}
                }
                Cmd::none()
            })
        }

        fn view(&self, _: &()) -> bool {
            self.is_on()
        }

        fn subscriptions(&self, _: &()) -> Sub<Msg> {
            if self.is_on() {
                Sub::single(Msg::Clock)
            } else {
                Sub::none()
            }
        }

        // `pub` was accepted here while this was an ordinary method.
        pub fn project(&self) -> Bits {
            Bits::bit(u32::from(self.is_on()))
        }

        fn configuration(&self, out: &mut [Node]) -> usize {
            match out.first_mut() {
                Some(slot) => {
                    *slot = self.node();
                    1
                }
                None => 0,
            }
        }

        fn is_on(&self) -> bool {
            matches!(self, Pump::On)
        }
    }

    #[test]
    fn runtime_sees_the_authors_methods() {
        let (mut rt, _) = Runtime::<Pump>::boot(());
        assert_eq!(rt.project(), Bits::bit(0));
        assert!(rt.subscriptions().is_none());

        let _ = rt.apply(Msg::Start);
        assert_eq!(rt.project(), Bits::bit(1));
        assert_eq!(rt.subscriptions(), Sub::single(Msg::Clock));

        // The author's `configuration` (leaf only) replaces the ancestor walk.
        let mut out = [Node::Root; 4];
        assert_eq!(rt.configuration(&mut out), 1);
        assert_eq!(out[0], Node::On);
        // `in_state` was not written, so it is still generated.
        assert!(rt.in_state(Node::Root));
        assert_eq!(<Pump as Topology>::parent(Node::On), Some(Node::Root));
    }

    #[test]
    fn try_apply_returns_the_storm() {
        let (mut rt, _) = Runtime::<Pump>::boot(());
        let err = rt.try_apply(Msg::Spin).unwrap_err();
        assert_eq!(err.cap, 4);
    }
}

/// The node enum lives in another module and is never imported by name.
mod qualified_node {
    use newton_machine::prelude::*;

    mod ids {
        use newton_machine::Topology;

        #[derive(Clone, Copy, Debug, PartialEq, Eq, Topology)]
        pub enum Node {
            #[topology(root)]
            #[allow(dead_code)]
            Root,
            #[topology(parent = Root)]
            Off,
            #[topology(parent = Root)]
            On,
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, IntoNode)]
    #[into_node(ids::Node)]
    enum Chart {
        Off,
        On { level: u8 },
    }

    #[test]
    fn into_node_uses_the_whole_path() {
        assert_eq!(Chart::Off.node(), ids::Node::Off);
        assert_eq!(Chart::On { level: 3 }.node(), ids::Node::On);
    }
}

/// The block is an inherent impl, so its methods may carry a visibility.
/// Moved into the trait impl unchanged, a visible method failed with E0449.
mod visible_methods {
    use super::{Node, Topology};
    use newton_machine::prelude::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, IntoNode)]
    #[into_node(Node)]
    enum Chart {
        Off,
        On,
    }

    #[derive(Clone, Copy, Debug)]
    enum Msg {
        Toggle,
    }

    #[machine(model = (), msg = Msg, cmd = Cmd<u8>, view = bool, node_id = Node)]
    impl Chart {
        pub fn init(_: ()) -> Boot<Self> {
            Boot::new(Chart::Off, (), (), Cmd::none())
        }

        pub(crate) fn update(&mut self, _: &mut (), _: &mut (), msg: Msg) -> Cmd<u8> {
            match (*self, msg) {
                (Chart::Off, Msg::Toggle) => *self = Chart::On,
                (Chart::On, Msg::Toggle) => *self = Chart::Off,
            }
            Cmd::none()
        }

        pub fn view(&self, _: &()) -> bool {
            matches!(self, Chart::On)
        }

        // An extra inherent method keeps its visibility.
        pub fn is_on(&self) -> bool {
            matches!(self, Chart::On)
        }
    }

    #[test]
    fn visible_init_update_view_reach_the_trait_impl() {
        let (mut rt, _) = Runtime::<Chart>::boot(());
        assert!(rt.in_state(Node::Off));
        let _ = rt.apply(Msg::Toggle);
        assert!(rt.in_state(Node::On));
        assert!(rt.view());
        assert!(rt.machine().is_on());
        assert_eq!(<Chart as Topology>::parent(Node::On), Some(Node::Root));
    }
}
