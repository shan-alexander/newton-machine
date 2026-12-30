//! Proc-macros for `newton-machine`.
//!
//! **Depend on `newton-machine` with `features = ["macros"]`.** Do not
//! `cargo add` this crate. The public guide is
//! [`newton_machine::macros`](https://docs.rs/newton-machine/latest/newton_machine/macros/index.html).

use proc_macro::TokenStream;

mod into_node;
mod machine;
mod topology;

/// Parent tree on a **node-id** enum.
///
/// Exactly one variant is `#[topology(root)]`. Every other variant is
/// `#[topology(parent = OtherVariant)]`. Cycle or unknown parent → compile error.
///
/// Each variant specifies `root` or `parent` only once. Repeating either one,
/// whether in the same attribute or in separate attributes, is a compile error
/// on the repeated setting.
///
/// ```ignore
/// #[derive(Clone, Copy, PartialEq, Eq, Topology)]
/// enum Node {
///     #[topology(root)]
///     Root,
///     #[topology(parent = Root)]
///     Off,
///     #[topology(parent = Root)]
///     On,
/// }
/// ```
#[proc_macro_derive(Topology, attributes(topology))]
pub fn derive_topology(input: TokenStream) -> TokenStream {
    topology::expand(input)
}

/// Map chart enum variants to a topology node enum **by name**.
///
/// The attribute takes any path to the node enum: `Node` or `ids::Node`.
/// Write `#[into_node(…)]` only once; a repeated attribute is a compile error
/// on that repeated attribute.
///
/// ```ignore
/// #[derive(IntoNode)]
/// #[into_node(Node)]
/// enum Chart {
///     Off,
///     On { n: u8 },
/// }
/// // Chart::Off.node() == Node::Off
/// // Chart::On { .. }.node() == Node::On
/// ```
#[proc_macro_derive(IntoNode, attributes(into_node))]
pub fn derive_into_node(input: TokenStream) -> TokenStream {
    into_node::expand(input)
}

/// Fill [`newton_machine::Machine`] from an inherent `impl` that already
/// contains `init`, `update`, and `view`.
///
/// Associated types come from the attribute. `in_state` / `configuration`
/// walk ancestors via `IntoNode` + `Topology`. Unless `no_topology` is set,
/// `Topology` is forwarded from `node_id` (derive `Topology` on that enum).
///
/// ```ignore
/// #[machine(
///     model = u32,
///     msg = Msg,
///     cmd = Cmd<u8>,
///     view = bool,
///     node_id = Node,
/// )]
/// impl Chart {
///     fn init(_: ()) -> Boot<Self> { /* ... */ }
///     fn update(&mut self, model: &mut u32, hist: &mut (), msg: Msg) -> Cmd<u8> { /* ... */ }
///     fn view(&self, model: &u32) -> bool { /* ... */ }
/// }
/// ```
///
/// Defaults: `flags = ()`, `history = ()`.
///
/// Each key may appear only once. A repeated key is a compile error on the
/// repeated key.
///
/// The optional `Machine` methods `try_update`, `subscriptions`, `project`,
/// `in_state` and `configuration` go into the `Machine` impl when the block
/// contains them, so they need the trait's signatures. A written `in_state` or
/// `configuration` replaces the generated one. Any other method stays an
/// inherent method on the chart type.
#[proc_macro_attribute]
pub fn machine(attr: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand(attr, item)
}
