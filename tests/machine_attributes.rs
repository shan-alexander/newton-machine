//! Attributes on a `#[machine]` impl block apply to every generated impl.
#![cfg(feature = "macros")]

#[deny(deprecated, non_snake_case)]
mod lints {
    use newton_machine::prelude::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Topology)]
    enum Node {
        #[topology(root)]
        Root,
    }

    #[deprecated]
    fn old() {}

    struct Chart;
    struct Manual;

    impl IntoNode for Chart {
        type Node = Node;
        fn node(&self) -> Node {
            Node::Root
        }
    }

    #[machine(model = (), msg = (), cmd = Cmd<u8>, view = bool, node_id = Node)]
    #[cfg_attr(all(), allow(deprecated))]
    #[doc(hidden)]
    impl Chart {
        fn init(_: ()) -> Boot<Self> {
            old();
            Boot::new(Chart, (), (), Cmd::none())
        }

        fn update(&mut self, _: &mut (), _: &mut (), _: ()) -> Cmd<u8> {
            Cmd::none()
        }

        fn view(&self, _: &()) -> bool {
            true
        }

        fn helper(&self) -> u8 {
            old();
            1
        }
    }

    impl IntoNode for Manual {
        type Node = Node;
        fn node(&self) -> Node {
            Node::Root
        }
    }

    impl Topology for Manual {
        type Node = Node;
        fn parent(_: Node) -> Option<Node> {
            None
        }
    }

    #[machine(
        model = (),
        msg = (),
        cmd = Cmd<u8>,
        view = bool,
        node_id = Node,
        no_topology
    )]
    impl Manual {
        #![allow(non_snake_case)]

        fn init(_: ()) -> Boot<Self> {
            let InnerValue = ();
            Boot::new(Manual, InnerValue, (), Cmd::none())
        }

        fn update(&mut self, _: &mut (), _: &mut (), _: ()) -> Cmd<u8> {
            Cmd::none()
        }

        fn view(&self, _: &()) -> bool {
            true
        }

        fn helper(&self) -> u8 {
            let mut HelperValue = 1;
            HelperValue += 1;
            HelperValue
        }
    }

    #[allow(deprecated)]
    mod legacy {
        use super::*;

        #[deprecated]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Topology)]
        pub enum OldNode {
            #[topology(root)]
            Root,
        }
    }

    struct Legacy;

    #[allow(deprecated)]
    impl IntoNode for Legacy {
        type Node = legacy::OldNode;
        fn node(&self) -> legacy::OldNode {
            legacy::OldNode::Root
        }
    }

    // The node type is also used by the generated Topology impl.
    #[machine(
        model = (),
        msg = (),
        cmd = Cmd<u8>,
        view = bool,
        node_id = legacy::OldNode
    )]
    #[allow(deprecated)]
    impl Legacy {
        fn init(_: ()) -> Boot<Self> {
            Boot::new(Legacy, (), (), Cmd::none())
        }

        fn update(&mut self, _: &mut (), _: &mut (), _: ()) -> Cmd<u8> {
            Cmd::none()
        }

        fn view(&self, _: &()) -> bool {
            true
        }
    }

    #[test]
    fn lint_attributes_apply_to_generated_impls() {
        assert_eq!(<Chart as Machine>::init(()).machine.helper(), 1);
        assert_eq!(<Chart as Topology>::parent(Node::Root), None);
        assert!(<Legacy as Machine>::init(()).machine.view(&()));
        assert_eq!(<Manual as Machine>::init(()).machine.helper(), 2);
    }
}
