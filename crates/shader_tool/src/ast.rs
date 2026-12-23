// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/ast.hh, ast.cc (v5.3.1).

//! The abstract syntax tree: `NodeData` in one flat array (`ParserBase::ast_nodes`, in source order, linked by
//! index), `Node`, a view of one of them, and a typed view per kind of node (`VarDecl`, `FuncCall`, ...).
//!
//! A typed view is made with `VarDecl::from(node)` (or `.into()`); a node of another kind gives an invalid view,
//! and every accessor of an invalid view gives an invalid view again, so chains need no checks. Typed views deref
//! to `Node`; `*view` is the plain node, and `Other::from(*view)` goes from one kind to another.

use std::marker::PhantomData;
use std::ops::Deref;

use crate::lexit::TokenType;
use crate::token::Token;
use crate::token_stream::ParserBase;

macro_rules! node_types {
    ($($name:ident),* $(,)?) => {
        /// `ast::NodeType`.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum NodeType {
            #[default]
            $($name,)*
        }

        /// The name of a node type, as `print_ast` writes it.
        pub fn to_string(type_: NodeType) -> &'static str {
            match type_ {
                $(NodeType::$name => stringify!($name),)*
            }
        }
    };
}

node_types! {
    Invalid,
    TranslationUnit,
    Preprocessor,
    Namespace,
    NamespaceSeparator,
    ClassDecl,
    AccessSpecifier,
    EnumValue,
    Id,
    IdQualified,
    IdType,
    Const,
    Reference,
    AssignStmt,
    PipelineDecl,
    VarDecl,
    Declarator,
    StaticStmt,
    BitField,
    FuncDecl,
    FuncForwardDecl,
    FuncArgList,
    FuncArg,
    FuncParamList,
    FuncCall,
    TemplateDecl,
    TemplateArgList,
    TemplateArg,
    TemplateParamList,
    TemplateSpec,
    TemplateInst,
    TemplateExplicit,
    LocalScope,
    ArrayDecl,
    Subscript,
    AttrList,
    Attr,
    Expr,
    ContinueStmt,
    BreakStmt,
    ReturnStmt,
    UsingStmt,
    LocalStmt,
    LocalVar,
    SwitchStmt,
    SwitchCase,
    ForLoop,
    WhileLoop,
    DoWhileLoop,
    Condition,
    IfStmt,
    ElseIfStmt,
    ElseStmt,
    InitializerList,
    DesignatedInitializer,
    Initializer,
    StringConst,
    ExprSub,
    NumConst,
    Op,
    OpDeref,
    Constructor,
    StructuredBinding,
}

pub type TokenID = i32;
pub type NodeID = i32;

pub type Nodes = Vec<NodeData>;

/// Immutable AST node data.
/// Contains indices of its neighbor and the token range it covers.
///
/// A node cannot overlap with its neighbors.
/// All nodes are stored in source order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NodeData {
    pub type_: NodeType,

    // Boundary tokens.
    pub front: TokenID,
    pub back: TokenID,

    pub parent: NodeID,
    // Neighbors.
    pub prev: NodeID,
    pub next: NodeID,
    // Children.
    pub child_first: NodeID,
    pub child_last: NodeID,
}

impl Default for NodeData {
    fn default() -> Self {
        NodeData {
            type_: NodeType::Invalid,
            front: -1,
            back: -1,
            parent: -1,
            prev: -1,
            next: -1,
            child_first: -1,
            child_last: -1,
        }
    }
}

fn node_mut(nodes: &mut Nodes, id: NodeID) -> Option<&mut NodeData> {
    usize::try_from(id).ok().and_then(|id| nodes.get_mut(id))
}

impl NodeData {
    /// Links the new node `id` as the last child of `parent_id` (if not -1). The caller then pushes it to `nodes`
    /// at index `id`.
    pub fn new(nodes: &mut Nodes, id: NodeID, parent_id: NodeID, tok: Token<'_>, type_: NodeType) -> Self {
        let mut node = NodeData { type_, front: tok.index, back: tok.index, parent: parent_id, ..Default::default() };
        if let Some(parent) = node_mut(nodes, parent_id) {
            node.prev = parent.child_last;
            if parent.child_first == -1 {
                parent.child_first = id;
            }
            parent.child_last = id;
        }
        if let Some(prev) = node_mut(nodes, node.prev) {
            prev.next = id;
        }
        node
    }

    pub fn location(&self, parser: &ParserBase) -> String {
        let front = parser.get(self.front);
        format!("{}:{}:{}", front.filename(), front.line_number(), front.char_number() + 1)
    }
}

/// Type-less, read-only interface to a AST node data.
/// Can represent an invalid node.
///
/// Serves as a basis for typed node interfaces.
///
/// `Node::default()` is an invalid node of no parser. The invalid nodes the accessors give keep their parser (the
/// original forgets it in places, and would then read a null pointer in `front`).
#[derive(Clone, Copy)]
pub struct Node<'a> {
    pub p: Option<&'a ParserBase>,
    pub id: NodeID,
}

impl Default for Node<'_> {
    fn default() -> Self {
        Node { p: None, id: -1 }
    }
}

thread_local! {
    /// What the tokens of `Node::default()` belong to: a parser without tokens.
    static NO_PARSER: &'static ParserBase = Box::leak(Box::default());
}

impl<'a> Node<'a> {
    pub fn new(p: &'a ParserBase, id: NodeID) -> Self {
        Node { p: Some(p), id }
    }

    /// Another node of the same parser.
    fn with_id(&self, id: NodeID) -> Self {
        Node { p: self.p, id }
    }

    /// The parser this node belongs to; one without tokens for `Node::default()`.
    pub fn parser(&self) -> &'a ParserBase {
        self.p.unwrap_or_else(|| NO_PARSER.with(|p| *p))
    }

    pub fn data(&self) -> Option<&'a NodeData> {
        usize::try_from(self.id).ok().and_then(|id| self.p?.ast_nodes.get(id))
    }

    pub fn type_(&self) -> NodeType {
        self.data().map_or(NodeType::Invalid, |data| data.type_)
    }

    /// First boundary token.
    pub fn front(&self) -> Token<'a> {
        let p = self.parser();
        self.data().map_or(Token::invalid(p), |data| p.get(data.front))
    }

    /// Last boundary token.
    pub fn back(&self) -> Token<'a> {
        let p = self.parser();
        self.data().map_or(Token::invalid(p), |data| p.get(data.back))
    }

    // --- The neighbor node, or an invalid node if it doesn't exists. ---

    pub fn prev(&self) -> Self {
        self.with_id(self.data().map_or(-1, |data| data.prev))
    }

    pub fn next(&self) -> Self {
        self.with_id(self.data().map_or(-1, |data| data.next))
    }

    pub fn parent(&self) -> Self {
        self.with_id(self.data().map_or(-1, |data| data.parent))
    }

    pub fn child_first(&self) -> Self {
        self.with_id(self.data().map_or(-1, |data| data.child_first))
    }

    pub fn child_last(&self) -> Self {
        self.with_id(self.data().map_or(-1, |data| data.child_last))
    }

    // NOT PORTED: Node::children(), declared in the original but defined nowhere.

    // --- The first neighbor node of type, or an invalid node if it doesn't exists. ---

    /// `prev(type)`.
    pub fn prev_of(&self, type_: NodeType) -> Self {
        let mut node = self.prev();
        while node.is_valid() && node.type_() != type_ {
            node = node.prev();
        }
        node
    }

    /// `next(type)`.
    pub fn next_of(&self, type_: NodeType) -> Self {
        let mut node = self.next();
        while node.is_valid() && node.type_() != type_ {
            node = node.next();
        }
        node
    }

    /// `parent(type)`.
    pub fn parent_of(&self, type_: NodeType) -> Self {
        let mut node = self.parent();
        while node.is_valid() && node.type_() != type_ {
            node = node.parent();
        }
        node
    }

    /// `child_first(type)`.
    pub fn child_first_of(&self, type_: NodeType) -> Self {
        let node = self.child_first();
        if node.type_() == type_ { node } else { node.next_of(type_) }
    }

    /// `child_last(type)`.
    pub fn child_last_of(&self, type_: NodeType) -> Self {
        let node = self.child_last();
        if node.type_() == type_ { node } else { node.prev_of(type_) }
    }

    pub fn child_count(&self) -> i32 {
        self.children_range().count() as i32
    }

    /// True without children. (On an invalid node the original reads outside of its array; true here.)
    pub fn is_empty(&self) -> bool {
        self.child_first().id == -1
    }

    /// As in the original, also true without any child.
    pub fn has_single_child(&self) -> bool {
        self.child_first().id == self.child_last().id
    }

    pub fn is_valid(&self) -> bool {
        self.id != -1
    }

    pub fn str(&self) -> &'a str {
        if self.is_valid() { self.parser().substr(self.front(), self.back(), false) } else { "" }
    }

    /// Same as str but with trailing white-spaces.
    pub fn str_full(&self) -> &'a str {
        if self.is_valid() { self.parser().substr(self.front(), self.back(), true) } else { "" }
    }

    // --- Traversal. ---

    /// Every child, in source order.
    pub fn children_range(&self) -> ChildIterator<'a> {
        ChildIterator { current: self.child_first() }
    }

    /// The children of one type: `for attr in list.children_of_type::<Attr>()`.
    pub fn children_of_type<T: TypedNode<'a>>(&self) -> TypedChildIterator<'a, T> {
        TypedChildIterator { current: self.child_first_of(T::NODE_ENUM_VAL), type_: PhantomData }
    }

    /// The nodes of one type anywhere below this one, in source order.
    ///
    /// Kept from the original: below a node without children this doesn't stop at once where the node has a
    /// neighbor (or a parent with one) after it. It then goes over every node from the first of the file on.
    pub fn descendants_of_type<T: TypedNode<'a>>(&self) -> RecursiveTypedIterator<'a, T> {
        let end_node = self.find_recursion_end();
        let current = self.child_first().first_node_of_type(T::NODE_ENUM_VAL, end_node);
        RecursiveTypedIterator { current, end_node, type_: PhantomData }
    }

    /// This node or the first one after it in the array of that type, `end` where there is none before `end`.
    fn first_node_of_type(self, type_: NodeType, end: Node<'a>) -> Self {
        let node_count = self.p.map_or(0, |p| p.ast_nodes.len()) as i64;
        let mut node = self;
        while node.id != end.id && node.type_() != type_ {
            // Never past the array, whatever `end` is.
            if i64::from(node.id) >= node_count {
                return end;
            }
            node = node.with_id(node.id + 1);
        }
        node
    }

    fn next_node_of_type(self, type_: NodeType, end: Node<'a>) -> Self {
        self.with_id(self.id + 1).first_node_of_type(type_, end)
    }

    fn find_recursion_end(&self) -> Self {
        // Try using next first.
        if self.next().is_valid() {
            return self.next();
        }
        // Try using parent next.
        let mut node = *self;
        while node.is_valid() {
            node = node.parent();
            if node.next().is_valid() {
                return node.next();
            }
        }
        // Using children in last resort.
        let mut node = *self;
        while node.is_valid() {
            node = node.child_last();
            if !node.child_last().is_valid() {
                // No children. Deepest latest node.
                return node.with_id(node.id + 1);
            }
        }
        // Nothing to iterate on.
        *self
    }

    /// Print AST dump to the standard output.
    pub fn print_ast(&self) {
        print!("{}", self.ast_to_string());
    }

    /// The text `print_ast` prints.
    pub fn ast_to_string(&self) -> String {
        let mut out = String::new();
        if self.is_valid() && self.with_id(0).parent().id == -1 {
            self.write_ast(&mut out, &mut Vec::new());
        }
        out
    }

    /// `is_last` tells for each level above, and for this node, whether it is the last of its siblings.
    fn write_ast(&self, out: &mut String, is_last: &mut Vec<bool>) {
        let Some(data) = self.data() else {
            return;
        };

        // Create indentation based on tree depth.
        let loc = data.location(self.parser());
        *out += &loc;
        *out += &" ".repeat(55_usize.saturating_sub(loc.len()));

        if let Some((last, ancestors)) = is_last.split_last() {
            // Print the tree branch lines based on depth and ancestor sibling status.
            for ancestor_is_last in ancestors {
                // Leave space below the last sibling, else draw a vertical line.
                *out += if *ancestor_is_last { "  " } else { "│ " };
            }
            // Print the branch for the current node.
            *out += if *last { "└─" } else { "├─" };
        }

        // Print the current node.
        *out += "o ";
        *out += to_string(data.type_);
        if display_type(data.type_) {
            *out += " ";
            *out += self.front().str();
        }
        *out += "\n";

        // Traverse all children of this node.
        for child in self.children_range() {
            is_last.push(!child.next().is_valid());
            child.write_ast(out, is_last);
            is_last.pop();
        }
    }
}

/// Whether `print_ast` writes the first token after the name of the type.
fn display_type(type_: NodeType) -> bool {
    matches!(
        type_,
        NodeType::OpDeref
            | NodeType::AccessSpecifier
            | NodeType::ClassDecl
            | NodeType::Const
            | NodeType::Reference
            | NodeType::Id
            | NodeType::IdQualified
            | NodeType::Attr
            | NodeType::StringConst
            | NodeType::NumConst
            | NodeType::Op
    )
}

/// `node == NodeType::Expr`.
impl PartialEq<NodeType> for Node<'_> {
    fn eq(&self, other: &NodeType) -> bool {
        self.type_() == *other
    }
}

/// The text of the node.
impl std::fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.str())
    }
}

impl std::fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {:?} {:?}", self.id, self.type_(), self.str())
    }
}

/// `Node::ChildRange` and `ChildIterator`.
#[derive(Clone, Copy, Debug)]
pub struct ChildIterator<'a> {
    current: Node<'a>,
}

impl<'a> Iterator for ChildIterator<'a> {
    type Item = Node<'a>;

    fn next(&mut self) -> Option<Node<'a>> {
        let node = self.current;
        if !node.is_valid() {
            return None;
        }
        self.current = node.next();
        Some(node)
    }
}

/// `Node::TypedChildRange` and `TypedChildIterator`.
#[derive(Clone, Copy, Debug)]
pub struct TypedChildIterator<'a, T> {
    current: Node<'a>,
    type_: PhantomData<T>,
}

impl<'a, T: TypedNode<'a>> Iterator for TypedChildIterator<'a, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        let node = self.current;
        if !node.is_valid() {
            return None;
        }
        self.current = node.next_of(T::NODE_ENUM_VAL);
        Some(T::from(node))
    }
}

/// `Node::RecursiveTypedRange` and `RecursiveTypedIterator`.
#[derive(Clone, Copy, Debug)]
pub struct RecursiveTypedIterator<'a, T> {
    current: Node<'a>,
    end_node: Node<'a>,
    type_: PhantomData<T>,
}

impl<'a, T: TypedNode<'a>> Iterator for RecursiveTypedIterator<'a, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        let node = self.current;
        if node.id == self.end_node.id {
            return None;
        }
        self.current = node.next_node_of_type(T::NODE_ENUM_VAL, self.end_node);
        Some(T::from(node))
    }
}

/// What every typed view of a node has: its node type, and the way from and to `Node`.
pub trait TypedNode<'a>: Copy + Default + From<Node<'a>> + Into<Node<'a>> + Deref<Target = Node<'a>> {
    /// `NodeEnumVal`.
    const NODE_ENUM_VAL: NodeType;
}

/// All typed nodes convert to each other and to the type-less `Node`.
/// Converting a `Node` into a typed node of the wrong type will create an invalid node.
macro_rules! node_common {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {
        $(
            $(#[$doc])*
            #[derive(Clone, Copy, Default, Debug)]
            pub struct $name<'a>(Node<'a>);

            impl<'a> From<Node<'a>> for $name<'a> {
                fn from(node: Node<'a>) -> Self {
                    $name(if node.type_() == NodeType::$name { node } else { node.with_id(-1) })
                }
            }

            impl<'a> From<$name<'a>> for Node<'a> {
                fn from(node: $name<'a>) -> Self {
                    node.0
                }
            }

            impl<'a> Deref for $name<'a> {
                type Target = Node<'a>;
                fn deref(&self) -> &Node<'a> {
                    &self.0
                }
            }

            impl<'a> TypedNode<'a> for $name<'a> {
                const NODE_ENUM_VAL: NodeType = NodeType::$name;
            }
        )*
    };
}

node_common! {
    Preprocessor,
    NumConst,
    Id,
    IdQualified,
    TemplateParamList,
    OpDeref,
    StaticStmt,
    AccessSpecifier,
    TemplateExplicit,
    TemplateSpec,
    TemplateInst,
    TemplateArg,
    TemplateArgList,
    TemplateDecl,
    Const,
    Reference,
    Expr,
    ExprSub,
    UsingStmt,
    LocalVar,
    ReturnStmt,
    IdType,
    Subscript,
    ArrayDecl,
    Initializer,
    InitializerList,
    Constructor,
    Attr,
    AttrList,
    LocalStmt,
    AssignStmt,
    DesignatedInitializer,
    StructuredBinding,
    BitField,
    Declarator,
    VarDecl,
    FuncArg,
    FuncArgList,
    FuncParamList,
    FuncForwardDecl,
    FuncDecl,
    FuncCall,
    PipelineDecl,
    EnumValue,
    LocalScope,
    Condition,
    IfStmt,
    ElseIfStmt,
    ElseStmt,
    ForLoop,
    WhileLoop,
    DoWhileLoop,
    SwitchStmt,
    SwitchCase,
    /// Enum, Struct, Class, Union.
    ClassDecl,
    Namespace,
}

// `TokenRange` of the original is an alias of `Token` nothing uses.

impl<'a> Id<'a> {
    /// Return the next Id in an IdQualified.
    pub fn next_id(&self) -> Id<'a> {
        let mut next_node = self.next();
        if next_node.type_() == NodeType::TemplateParamList {
            next_node = next_node.next();
        }
        if next_node.type_() == NodeType::NamespaceSeparator {
            next_node.next().into()
        } else {
            self.with_id(-1).into()
        }
    }

    pub fn is_namespace(&self) -> bool {
        self.next_id().is_valid()
    }

    pub fn template_params(&self) -> TemplateParamList<'a> {
        self.next().into()
    }
}

impl<'a> IdQualified<'a> {
    pub fn has_namespace(&self) -> bool {
        self.child_first_of(NodeType::NamespaceSeparator).is_valid()
    }

    pub fn is_global(&self) -> bool {
        self.child_first().type_() == NodeType::NamespaceSeparator
    }

    pub fn name(&self) -> Id<'a> {
        self.child_last_of(NodeType::Id).into()
    }

    pub fn namespace_start(&self) -> Id<'a> {
        self.child_first_of(NodeType::Id).into()
    }

    pub fn template_params(&self) -> TemplateParamList<'a> {
        self.child_last_of(NodeType::TemplateParamList).into()
    }
}

impl<'a> TemplateSpec<'a> {
    pub fn parameters(&self) -> TemplateParamList<'a> {
        let node = self.child_last();
        match node.type_() {
            NodeType::ClassDecl => ClassDecl::from(node).identifier().template_params(),
            NodeType::FuncDecl => FuncDecl::from(node).identifier().template_params(),
            _ => {
                debug_assert!(false, "template specialization of neither a class nor a function");
                self.with_id(-1).into()
            }
        }
    }

    pub fn is_function(&self) -> bool {
        self.child_last().type_() == NodeType::FuncDecl
    }

    pub fn is_class(&self) -> bool {
        self.child_last().type_() == NodeType::ClassDecl
    }

    pub fn decl(&self) -> Node<'a> {
        self.child_last()
    }
}

impl<'a> TemplateInst<'a> {
    pub fn parameters(&self) -> TemplateParamList<'a> {
        let node = self.child_last();
        match node.type_() {
            NodeType::ClassDecl => ClassDecl::from(node).identifier().template_params(),
            NodeType::FuncForwardDecl => FuncForwardDecl::from(node).identifier().template_params(),
            _ => {
                debug_assert!(false, "template instantiation of neither a class nor a function");
                self.with_id(-1).into()
            }
        }
    }

    pub fn is_function(&self) -> bool {
        self.child_last().type_() == NodeType::FuncForwardDecl
    }

    pub fn is_class(&self) -> bool {
        self.child_last().type_() == NodeType::ClassDecl
    }

    pub fn decl(&self) -> Node<'a> {
        self.child_last()
    }
}

impl<'a> TemplateArg<'a> {
    pub fn type_(&self) -> IdQualified<'a> {
        self.child_first().into()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_last().into()
    }
}

impl<'a> TemplateDecl<'a> {
    pub fn arguments(&self) -> TemplateArgList<'a> {
        self.child_first().into()
    }

    pub fn is_function(&self) -> bool {
        self.child_last().type_() == NodeType::FuncDecl
    }

    pub fn is_class(&self) -> bool {
        self.child_last().type_() == NodeType::ClassDecl
    }

    pub fn decl(&self) -> Node<'a> {
        self.child_last()
    }
}

impl<'a> ExprSub<'a> {
    pub fn expr(&self) -> Expr<'a> {
        self.child_first().into()
    }
}

impl<'a> UsingStmt<'a> {
    pub fn is_namespace(&self) -> bool {
        self.front().next() == TokenType::Namespace
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first().into()
    }

    pub fn aliased(&self) -> IdQualified<'a> {
        self.child_last().into()
    }
}

impl<'a> LocalVar<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first().into()
    }
}

impl<'a> ReturnStmt<'a> {
    pub fn expression(&self) -> Expr<'a> {
        self.child_last().into()
    }
}

impl<'a> IdType<'a> {
    pub fn is_const(&self) -> bool {
        self.constant().is_valid()
    }

    pub fn is_constexpr(&self) -> bool {
        self.is_const() && self.constant().front() == TokenType::Constexpr
    }

    pub fn is_static(&self) -> bool {
        self.child_first_of(NodeType::StaticStmt).is_valid()
    }

    pub fn constant(&self) -> Const<'a> {
        self.child_first_of(NodeType::Const).into()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first_of(NodeType::IdQualified).into()
    }

    pub fn reference(&self) -> Reference<'a> {
        self.child_first_of(NodeType::Reference).into()
    }
}

impl<'a> Subscript<'a> {
    pub fn expr(&self) -> Expr<'a> {
        self.child_first().into()
    }
}

impl<'a> ArrayDecl<'a> {
    /// Return 0 if invalid.
    pub fn dimensions(&self) -> i32 {
        if self.is_valid() { self.child_count() } else { 0 }
    }

    pub fn sub(&self) -> Subscript<'a> {
        self.child_first().into()
    }
}

impl<'a> Constructor<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first().into()
    }

    pub fn initializer_list(&self) -> InitializerList<'a> {
        self.child_last().into()
    }
}

impl<'a> Attr<'a> {
    pub fn identifier(&self) -> Id<'a> {
        self.child_first().into()
    }

    pub fn parameters(&self) -> FuncParamList<'a> {
        self.child_first().next().into()
    }
}

impl<'a> AttrList<'a> {
    pub fn contains_attr(&self, attr_name: &str) -> bool {
        self.children_of_type::<Attr>().any(|attr| attr.identifier().str() == attr_name)
    }
}

impl<'a> LocalStmt<'a> {
    pub fn attributes(&self) -> AttrList<'a> {
        self.child_first().into()
    }

    pub fn expr(&self) -> Expr<'a> {
        self.child_last().into()
    }
}

impl<'a> AssignStmt<'a> {
    pub fn initializer_list(&self) -> InitializerList<'a> {
        self.child_first().into()
    }

    pub fn expr(&self) -> Expr<'a> {
        self.child_first().into()
    }
}

impl<'a> DesignatedInitializer<'a> {
    pub fn identifier(&self) -> Id<'a> {
        self.child_first().into()
    }

    pub fn assign(&self) -> AssignStmt<'a> {
        self.child_last().into()
    }
}

impl<'a> StructuredBinding<'a> {
    /// Unique identified used to name the temporary variable.
    pub fn tmp_id(&self) -> String {
        format!("_{}", self.front().index - self.parent().front().index)
    }

    pub fn assign(&self) -> AssignStmt<'a> {
        self.child_last().into()
    }
}

impl<'a> BitField<'a> {
    pub fn expr(&self) -> Expr<'a> {
        self.child_first().into()
    }
}

impl<'a> Declarator<'a> {
    pub fn is_reference(&self) -> bool {
        self.reference().is_valid()
    }

    pub fn is_array(&self) -> bool {
        self.array().is_valid()
    }

    pub fn type_(&self) -> IdType<'a> {
        self.prev_of(NodeType::IdType).into()
    }

    pub fn reference(&self) -> Reference<'a> {
        self.child_first().into()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first_of(NodeType::IdQualified).into()
    }

    pub fn array(&self) -> ArrayDecl<'a> {
        self.child_last_of(NodeType::ArrayDecl).into()
    }

    pub fn bitfield(&self) -> BitField<'a> {
        self.child_last_of(NodeType::BitField).into()
    }

    pub fn initializer_list(&self) -> InitializerList<'a> {
        self.child_last().into()
    }

    pub fn initial_value(&self) -> AssignStmt<'a> {
        self.child_last().into()
    }
}

impl<'a> VarDecl<'a> {
    pub fn is_const(&self) -> bool {
        self.type_().is_const()
    }

    pub fn attributes(&self) -> AttrList<'a> {
        self.child_first().into()
    }

    pub fn type_(&self) -> IdType<'a> {
        self.child_first_of(NodeType::IdType).into()
    }

    /// Return true if the first declarator is a reference.
    pub fn is_reference(&self) -> bool {
        Declarator::from(self.child_first_of(NodeType::Declarator)).is_reference()
    }

    pub fn has_single_declarator(&self) -> bool {
        let d_first = self.child_first_of(NodeType::Declarator);
        let d_last = self.child_last_of(NodeType::Declarator);
        d_first.is_valid() && d_first.id == d_last.id
    }
}

impl<'a> FuncArg<'a> {
    pub fn attributes(&self) -> AttrList<'a> {
        self.child_first().into()
    }

    pub fn type_(&self) -> IdType<'a> {
        self.child_first_of(NodeType::IdType).into()
    }

    pub fn declarator(&self) -> Declarator<'a> {
        self.child_first_of(NodeType::Declarator).into()
    }

    pub fn is_reference(&self) -> bool {
        self.declarator().is_reference()
    }

    pub fn is_const(&self) -> bool {
        self.type_().is_const()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.declarator().identifier()
    }

    pub fn array(&self) -> ArrayDecl<'a> {
        self.declarator().array()
    }

    pub fn initializer_list(&self) -> InitializerList<'a> {
        self.declarator().initializer_list()
    }

    pub fn initial_value(&self) -> AssignStmt<'a> {
        self.declarator().initial_value()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Splat1<'a> {
    pub arg1: Expr<'a>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Splat2<'a> {
    pub arg1: Expr<'a>,
    pub arg2: Expr<'a>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Splat3<'a> {
    pub arg1: Expr<'a>,
    pub arg2: Expr<'a>,
    pub arg3: Expr<'a>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Splat4<'a> {
    pub arg1: Expr<'a>,
    pub arg2: Expr<'a>,
    pub arg3: Expr<'a>,
    pub arg4: Expr<'a>,
}

impl<'a> FuncParamList<'a> {
    /// Nothing between the parentheses (this one hides `Node::is_empty`).
    pub fn is_empty(&self) -> bool {
        self.back().index - self.front().index == 1
    }

    pub fn splat_1(&self) -> Splat1<'a> {
        Splat1 { arg1: self.child_first().into() }
    }

    pub fn splat_2(&self) -> Splat2<'a> {
        let node = self.child_first();
        Splat2 { arg1: node.into(), arg2: node.next().into() }
    }

    pub fn splat_3(&self) -> Splat3<'a> {
        let node1 = self.child_first();
        let node2 = node1.next();
        let node3 = node2.next();
        Splat3 { arg1: node1.into(), arg2: node2.into(), arg3: node3.into() }
    }

    pub fn splat_4(&self) -> Splat4<'a> {
        let node1 = self.child_first();
        let node2 = node1.next();
        let node3 = node2.next();
        let node4 = node3.next();
        Splat4 { arg1: node1.into(), arg2: node2.into(), arg3: node3.into(), arg4: node4.into() }
    }
}

impl<'a> FuncForwardDecl<'a> {
    pub fn is_method(&self) -> bool {
        self.parent_of(NodeType::ClassDecl).is_valid()
    }

    pub fn is_static(&self) -> bool {
        self.child_first_of(NodeType::StaticStmt).is_valid()
    }

    pub fn is_const(&self) -> bool {
        self.child_last_of(NodeType::Const).is_valid()
    }

    pub fn attributes(&self) -> AttrList<'a> {
        self.child_first().into()
    }

    pub fn return_type(&self) -> IdType<'a> {
        self.child_first_of(NodeType::IdType).into()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.return_type().next().into()
    }

    pub fn arguments(&self) -> FuncArgList<'a> {
        self.child_first_of(NodeType::FuncArgList).into()
    }

    // NOT PORTED: FuncForwardDecl::parent_class(), declared in the original but defined nowhere.
}

impl<'a> FuncDecl<'a> {
    pub fn is_method(&self) -> bool {
        self.parent_of(NodeType::ClassDecl).is_valid()
    }

    pub fn is_static(&self) -> bool {
        self.child_first_of(NodeType::StaticStmt).is_valid()
    }

    pub fn is_const(&self) -> bool {
        self.child_last_of(NodeType::Const).is_valid()
    }

    pub fn is_template(&self) -> bool {
        TemplateDecl::from(self.parent()).is_valid()
    }

    pub fn attributes(&self) -> AttrList<'a> {
        self.child_first().into()
    }

    pub fn return_type(&self) -> IdType<'a> {
        self.child_first_of(NodeType::IdType).into()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.return_type().next().into()
    }

    pub fn arguments(&self) -> FuncArgList<'a> {
        self.child_first_of(NodeType::FuncArgList).into()
    }

    /// Associated class if this function is a class method.
    pub fn parent_class(&self) -> ClassDecl<'a> {
        if self.is_template() { self.parent().parent().parent().into() } else { self.parent().parent().into() }
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_last_of(NodeType::LocalScope).into()
    }
}

impl<'a> FuncCall<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first().into()
    }

    pub fn parameters(&self) -> FuncParamList<'a> {
        self.child_last().into()
    }
}

impl<'a> PipelineDecl<'a> {
    pub fn type_(&self) -> IdQualified<'a> {
        self.child_first().into()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.type_().next().into()
    }

    pub fn parameters(&self) -> FuncParamList<'a> {
        self.child_last().into()
    }
}

impl<'a> EnumValue<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first().into()
    }

    pub fn value(&self) -> AssignStmt<'a> {
        self.child_last().into()
    }
}

impl<'a> Condition<'a> {
    pub fn attributes(&self) -> AttrList<'a> {
        self.next().into()
    }
}

impl<'a> IfStmt<'a> {
    pub fn condition(&self) -> Condition<'a> {
        self.child_first().into()
    }

    pub fn attributes(&self) -> AttrList<'a> {
        self.child_last_of(NodeType::AttrList).into()
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }
}

impl<'a> ElseIfStmt<'a> {
    pub fn condition(&self) -> Condition<'a> {
        self.child_first().into()
    }

    pub fn attributes(&self) -> AttrList<'a> {
        self.child_last_of(NodeType::AttrList).into()
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }
}

impl<'a> ElseStmt<'a> {
    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }
}

impl<'a> ForLoop<'a> {
    pub fn condition(&self) -> Condition<'a> {
        self.child_first().into()
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }
}

impl<'a> WhileLoop<'a> {
    pub fn condition(&self) -> Condition<'a> {
        self.child_first().into()
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }
}

impl<'a> DoWhileLoop<'a> {
    pub fn condition(&self) -> Condition<'a> {
        self.child_last().into()
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_first().into()
    }
}

impl<'a> SwitchStmt<'a> {
    pub fn condition(&self) -> Condition<'a> {
        self.child_first().into()
    }
}

impl<'a> SwitchCase<'a> {
    pub fn is_default_case(&self) -> bool {
        self.child_first().type_() == NodeType::LocalScope
    }

    /// Either NumConst or IdQualified.
    pub fn value(&self) -> Node<'a> {
        self.child_first()
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }
}

impl<'a> ClassDecl<'a> {
    pub fn is_enum(&self) -> bool {
        self.front() == TokenType::Enum
    }

    pub fn is_enum_class(&self) -> bool {
        self.front().next() == TokenType::Class
    }

    pub fn is_union(&self) -> bool {
        self.front() == TokenType::Union
    }

    pub fn is_anonymous(&self) -> bool {
        !self.identifier().is_valid()
    }

    /// The name; invalid for an anonymous class, also where a parent class or type follows (`enum : int`).
    pub fn identifier(&self) -> IdQualified<'a> {
        let node = self.child_first_of(NodeType::IdQualified);
        if node.front().prev() == TokenType::Colon { self.with_id(-1).into() } else { node.into() }
    }

    pub fn attributes(&self) -> AttrList<'a> {
        self.child_first().into()
    }

    pub fn parent_class(&self) -> IdQualified<'a> {
        let node = self.body().prev();
        if node.front().prev() == TokenType::Colon { node.into() } else { self.with_id(-1).into() }
    }

    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }
}

impl<'a> Namespace<'a> {
    pub fn body(&self) -> LocalScope<'a> {
        self.child_last().into()
    }

    pub fn identifier(&self) -> IdQualified<'a> {
        self.child_first().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_stream::tests::parser_from;

    /// One node of the tree to build: type, first and last token, children.
    struct Tree(NodeType, i32, i32, Vec<Tree>);

    /// Adds nodes in source order, linked by `NodeData::new`, as the parser does.
    fn build(parser: &ParserBase, nodes: &mut Nodes, parent: NodeID, tree: &Tree) {
        let id = nodes.len() as NodeID;
        let node = NodeData::new(nodes, id, parent, parser.get(tree.1), tree.0);
        nodes.push(node);
        nodes[id as usize].back = tree.2;
        for child in &tree.3 {
            build(parser, nodes, id, child);
        }
    }

    fn parser_with(text: &str, tree: &Tree) -> ParserBase {
        let mut parser = parser_from(text);
        let mut nodes = Nodes::new();
        build(&parser, &mut nodes, -1, tree);
        // The trailing node of `parse_bsl`.
        nodes.push(NodeData::default());
        parser.ast_nodes = nodes;
        parser
    }

    fn id_qualified(tok: i32) -> Tree {
        Tree(NodeType::IdQualified, tok, tok, vec![Tree(NodeType::Id, tok, tok, vec![])])
    }

    /// `struct A : B { int a = 1; };` then `f(x);`.
    fn sample() -> ParserBase {
        use NodeType::*;
        let var = Tree(
            VarDecl,
            5,
            9,
            vec![
                Tree(IdType, 5, 5, vec![id_qualified(5)]),
                Tree(
                    Declarator,
                    6,
                    8,
                    vec![
                        id_qualified(6),
                        Tree(AssignStmt, 7, 8, vec![Tree(Expr, 8, 8, vec![Tree(NumConst, 8, 8, vec![])])]),
                    ],
                ),
            ],
        );
        let class = Tree(ClassDecl, 0, 10, vec![id_qualified(1), id_qualified(3), Tree(LocalScope, 4, 10, vec![var])]);
        let call = Tree(
            FuncCall,
            12,
            15,
            vec![id_qualified(12), Tree(FuncParamList, 13, 15, vec![Tree(Expr, 14, 14, vec![id_qualified(14)])])],
        );
        parser_with("struct A : B {\n  int a = 1;\n};\nf(x);\n", &Tree(LocalScope, 0, 16, vec![class, call]))
    }

    #[test]
    fn links() {
        let parser = sample();
        let root = Node::new(&parser, 0);
        assert!(root == NodeType::LocalScope);
        assert!(parser.root().is_valid());
        assert_eq!(root.child_count(), 2);
        assert!(!root.has_single_child());
        assert_eq!(root.child_last().prev().id, root.child_first().id);
        assert_eq!(root.child_first().next().id, root.child_last().id);
        assert!(!root.child_last().next().is_valid());
        assert!(!root.parent().is_valid() && !root.next().is_valid());
        assert_eq!(root.child_last().str(), "f(x)");
        // Nodes come in source order.
        assert!(
            parser
                .ast_nodes
                .windows(2)
                .all(|pair| pair[1].type_ == NodeType::Invalid || pair[0].front <= pair[1].front)
        );
    }

    #[test]
    fn typed_views() {
        let parser = sample();
        let root = Node::new(&parser, 0);
        let class = ClassDecl::from(root.child_first());
        assert_eq!(class.identifier().str(), "A");
        assert_eq!(class.parent_class().str(), "B");
        assert!(!class.is_enum() && !class.is_union() && !class.is_enum_class() && !class.is_anonymous());
        assert!(!class.attributes().is_valid());

        let var = class.body().children_of_type::<VarDecl>().next().unwrap();
        assert_eq!(var.str(), "int a = 1;");
        assert_eq!(var.str_full(), "int a = 1;\n");
        assert_eq!(var.type_().identifier().name().str(), "int");
        assert!(!var.is_const() && !var.is_reference() && var.has_single_declarator());
        let declarator = Declarator::from(var.child_last());
        assert_eq!(declarator.type_().id, var.type_().id);
        assert_eq!(declarator.identifier().str(), "a");
        assert_eq!(declarator.initial_value().expr().str(), "1");
        assert!(!declarator.initializer_list().is_valid() && !declarator.is_array());
        assert_eq!(declarator.array().dimensions(), 0);
        assert_eq!(declarator.parent_of(NodeType::ClassDecl).id, class.id);

        let call = FuncCall::from(root.child_last_of(NodeType::FuncCall));
        assert_eq!(call.identifier().str(), "f");
        assert!(!call.parameters().is_empty());
        let args = call.parameters().splat_2();
        assert_eq!(args.arg1.str(), "x");
        assert!(!args.arg2.is_valid());

        // The wrong type gives an invalid view, and so does everything asked of it.
        let wrong = FuncCall::from(*class);
        assert!(!wrong.is_valid());
        assert_eq!(wrong.parameters().splat_4().arg4.str(), "");
        assert!(wrong.front().is_invalid());
        let none = Node::default();
        assert!(none.front().is_invalid() && none.next().type_() == NodeType::Invalid);
        assert_eq!(none.descendants_of_type::<Id>().count(), 0);
    }

    #[test]
    fn traversal() {
        let parser = sample();
        let root = Node::new(&parser, 0);
        let names = |node: Node| node.descendants_of_type::<Id>().map(|id| id.str().to_string()).collect::<Vec<_>>();
        assert_eq!(names(root), ["A", "B", "int", "a", "f", "x"]);
        // Stops at the next neighbor.
        assert_eq!(names(root.child_first()), ["A", "B", "int", "a"]);
        // The last node of the tree: through the deepest last child.
        assert_eq!(names(root.child_last()), ["f", "x"]);
        assert_eq!(root.children_of_type::<FuncCall>().count(), 1);
        assert_eq!(
            root.children_range().map(|n| n.type_()).collect::<Vec<_>>(),
            [NodeType::ClassDecl, NodeType::FuncCall]
        );
    }

    #[test]
    fn qualified_names() {
        use NodeType::*;
        // `a::b<c>`
        let tree = Tree(
            IdQualified,
            0,
            6,
            vec![
                Tree(Id, 0, 0, vec![]),
                Tree(NamespaceSeparator, 1, 2, vec![]),
                Tree(Id, 3, 3, vec![]),
                Tree(TemplateParamList, 4, 6, vec![]),
            ],
        );
        let parser = parser_with("a::b<c>", &tree);
        let name = super::IdQualified::from(Node::new(&parser, 0));
        assert!(name.has_namespace() && !name.is_global());
        assert_eq!((name.namespace_start().str(), name.name().str()), ("a", "b"));
        assert_eq!(name.template_params().str(), "<c>");
        assert!(name.namespace_start().is_namespace());
        assert_eq!(name.namespace_start().next_id().id, name.name().id);
        assert!(!name.name().is_namespace());
        assert_eq!(name.name().template_params().str(), "<c>");
    }

    #[test]
    fn print() {
        let parser = sample();
        let dump = Node::new(&parser, 0).ast_to_string();
        let line = |loc: &str, rest: &str| format!("{loc:<55}{rest}\n");
        let expected = [
            line(":1:1", "o LocalScope"),
            line(":1:1", "├─o ClassDecl struct"),
            line(":1:8", "│ ├─o IdQualified A"),
            line(":1:8", "│ │ └─o Id A"),
            line(":1:12", "│ ├─o IdQualified B"),
            line(":1:12", "│ │ └─o Id B"),
            line(":1:14", "│ └─o LocalScope"),
            line(":2:3", "│   └─o VarDecl"),
            line(":2:3", "│     ├─o IdType"),
            line(":2:3", "│     │ └─o IdQualified int"),
            line(":2:3", "│     │   └─o Id int"),
            line(":2:7", "│     └─o Declarator"),
            line(":2:7", "│       ├─o IdQualified a"),
            line(":2:7", "│       │ └─o Id a"),
            line(":2:9", "│       └─o AssignStmt"),
            line(":2:11", "│         └─o Expr"),
            line(":2:11", "│           └─o NumConst 1"),
            line(":4:1", "└─o FuncCall"),
            line(":4:1", "  ├─o IdQualified f"),
            line(":4:1", "  │ └─o Id f"),
            line(":4:2", "  └─o FuncParamList"),
            line(":4:3", "    └─o Expr"),
            line(":4:3", "      └─o IdQualified x"),
            line(":4:3", "        └─o Id x"),
        ];
        assert_eq!(dump, expected.concat());
    }
}
