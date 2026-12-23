// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/diagnostic.hh (v5.3.1).

//! The messages of the newer compiler, and the handler its steps report them to.
//!
//! The steps that inherit from `NodeErrorHandler` in the original hold one as a field here:
//! `self.errors.error(node, Diag::UnknownFunction, &[&name])`. The first report wins; the notes standing at that moment
//! (`let _note = self.errors.note(...)`, until it is dropped) are added below it, the newest first.

use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;

use crate::ast;
use crate::token::Token;
use crate::utils::ErrorHandler;

/// The original's small stand-in for `std::format`.
pub mod mini_fmt {
    use std::fmt::Display;

    /// Replaces `{}` by the next argument and `{N}` by the N'th. A `{}` without an argument left gives nothing; any
    /// other brace stays as it is.
    pub fn format(fmt: &str, args: &[&dyn Display]) -> String {
        let str_args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let mut result = String::with_capacity(fmt.len() + 16 * args.len());

        let mut auto_args = str_args.iter();
        let mut rest = fmt;

        while let Some(c) = rest.chars().next() {
            // Case 1: Sequential placeholder "{}"
            if let Some(after) = rest.strip_prefix("{}") {
                if let Some(arg) = auto_args.next() {
                    result += arg;
                }
                rest = after;
                continue;
            }
            // Case 2: Positional placeholder "{N}"
            if let Some((num_str, after)) = rest.strip_prefix('{').and_then(|inner| inner.split_once('}'))
                && num_str.bytes().all(|digit| digit.is_ascii_digit())
                && let Some(arg) = num_str.parse::<usize>().ok().and_then(|idx| str_args.get(idx))
            {
                result += arg;
                rest = after;
                continue;
            }

            result.push(c);
            rest = rest.strip_prefix(c).unwrap_or("");
        }

        result
    }
}

/// Every diagnostic, by the name the original gives it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Diag {
    CompilerErrorADLOnTypesNotAllowed,
    CompilerErrorMemberFuncNoClass,
    CompilerErrorChildScopeNotFound,

    AnonymousUnionNotSupportedAtNamespaceScope,

    ArrayMultidimensionalImplicitSize,
    ArrayMultidimensionalNotSupported,
    ArrayNeedsSizeOrInitializer,
    ArraySizeMustBeGreaterThanZero,
    ArraySizeNotConstantExpression,
    ArrayTypeOperand,

    AttributeOnlyEntryPointsCanUseIn,
    AttributeOnlyEntryPointsCanUseOut,
    AttributeNotAllowedInComp,

    AutoTypeMultipleExpressions,
    AutoTypeNestedInitializer,
    AutoTypeCannotBeDeduced,

    BitFieldNotIntegral,
    BitFieldSizeNegative,
    BitFieldSizeTooLarge,
    BitFieldSizeNull,
    BitFieldNotSingleDeclarator,

    CapacityArrayDimensionMismatch,
    CapacityArrayImplicitSize,

    ConditionAttributeDeclaredHere,
    ConditionAttributeMultiple,
    ConditionAttributeNotChecked,
    ConditionAttributeNotOnResource,
    ConditionAttributeUnsupported,

    CompilationConstantRedefinition,
    CompilationConstantPreviousDecl,

    ConstexprDivisionByZero,
    ConstexprGlobalNonStatic,
    ConstexprIfConditionNotConstexpr,
    ConstexprMemberNonStatic,
    ConstexprShiftNegative,
    ConstexprShiftTooLarge,
    ConstexprVarMustBeInitializedByConstantExpr,
    ConstexprVarMustBeInitializedByCorrectType,
    ConstexprVarMustBeValidType,
    ConstexprVarMustNotBeArray,

    ResourceTableDeclarationAlreadyOfType,

    EmptyClassNotSupportedInBuffer,
    EntryPointVoidReturn,

    ExpectedArrayMemberInitializer,
    ExpectedColon,
    ExpectedEntryPointResourceAttribute,
    ExpectedImageFormat,
    ExpectedNParametersForAttribute,
    ExpectedOneTypename,
    ExpectedParenthesis,
    ExpectedRangeParametersForAttribute,
    ExpectedScalarInitializer,

    ExpectedResourceDefinitionOfType,
    ExpectedResourceOfEitherType,
    ExpectedResourceOfType,
    ExpectedResourceTableInitializer,

    ExpectedComputeShaderEntryPoint,
    ExpectedFragmentShaderEntryPoint,
    ExpectedVertexShaderEntryPoint,

    ExprCannotContainFunctionCalls,
    ExprNotIntegralConstant,

    FieldDesignatorNotFound,
    FieldDesignatorOutOfOrder,

    FunctionCallNotAllowedInReferenceDefinition,

    ImplicitPadding12BytesArrayElement,
    ImplicitPaddingArrayElementStd140,
    ImplicitPaddingAtEndOfStruct,
    ImplicitPaddingBeforeMember,

    InitializerListRequiresExplicitType,

    InvalidBinaryOperands,
    InvalidExprTypeChecker,
    InvalidExprTypeCodegen,
    InvalidInlinedFunctionLocation,
    InvalidNumberLiteral,
    InvalidResourceTypeForResourceTableClass,
    InvalidSubscript,
    InvalidUnaryArgumentType,

    MissingParameterForCall,

    OperatorCalledIsNotFunction,
    OperatorTokenInvalid,
    OperatorInvalidTernary,
    OperatorBitfieldInvalid,

    OverloadAmbiguous,
    OverloadNotFound,

    NonConstVariableInExpr,

    NoteDeclarationUnionRequested,
    NoteInDeclarationOfVariable,
    NoteInInliningOf,
    NoteInStorageBufferDeclaration,
    NoteInUniformBufferDeclaration,
    NoteInstantiationClassTemplateRequested,
    NoteInstantiationFuncTemplateRequested,
    NotePreviousDefinition,

    ParserTrailingInput,

    InliningRecursive,

    Redefinition,
    RedefinitionOfEntryPointFunction,
    RedefinitionTemplate,

    ReferenceCannotBindNonConstSubscript,
    ReferenceCannotBindSideEffect,
    ReferenceCannotBindTemporary,
    ReferenceMixedVarDecl,
    ReferenceTypeMismatch,
    ReferenceVariableRequiresInitializer,

    ResourceAttributesOnlyOnEntryPointArgs,
    ResourceTableConstructorNotAllowed,
    ResourceTableMustBeReference,
    ResourcesNotAllowedInAnonymousStruct,
    ResourceOutOfClassDeclaration,

    ReturnOutsideFunction,

    StaticBranchConstexprIfNotAllowed,
    StaticBranchMissingPrevious,
    StaticBranchRequiredByPrevious,
    StaticDataMemberNotAllowed,

    StructuredBindingNotEnoughNames,
    StructuredBindingTooManyNames,

    SubscriptNotInt,

    TemplateInvalidArg,
    TemplateMissingArgument,
    TemplateMissingExplicitArguments,
    TemplateMissingParentClassInstantiation,
    TemplateMissingInstantiation,
    TemplateMissingDefinition,
    TemplateMissingParameters,
    TemplateMissingParametersForType,
    TemplateParameterCountMismatch,
    TemplateParameterNotConstexpr,

    TypeNotAllowedInStorageBuffer,
    TypeNotAllowedInUniformAndStorageBuffer,
    TypeNotAllowedInUniformBufferImplicitPadding,

    TypeNotConvertibleToBool,

    UnionArrayUnsupported,

    UnknownAttribute,
    UnknownClassInstantiation,
    UnknownFunction,
    UnknownIdentifier,
    UnknownMember,
    UnknownTypeName,
    UnknownTypeNameWithArg,
    UnknownVariable,

    UnrolledLoopCommaOperator,
    UnrolledLoopInvalidExpression,
    UnrolledLoopMissingAssignment,
    UnrolledLoopMissingInit,
    UnrolledLoopMultipleVariables,
    UnrolledLoopMustAssignToVar,
    UnrolledLoopNonIntVar,
    UnrolledLoopNotConstexpr,
    UnrolledLoopTooManyIterations,

    UnsupportedSymbolInExpr,

    UsingNamespaceNotSupported,
}

/// The message of a diagnostic, with `{}` and `{N}` where the arguments go.
pub fn diagnostic_message_get(diag: Diag) -> &'static str {
    match diag {
        Diag::AnonymousUnionNotSupportedAtNamespaceScope => {
            "Anonymous unions at namespace or global scope are not supported"
        }
        Diag::ArrayMultidimensionalImplicitSize => "Multi-dimensional arrays cannot have implicit size",
        Diag::ArrayMultidimensionalNotSupported => "Multi-dimensional arrays are not supported",
        Diag::ArrayNeedsSizeOrInitializer => {
            "Definition of variable with array type needs an explicit size or an initializer"
        }
        Diag::ArraySizeMustBeGreaterThanZero => "Array size must be greater than zero",
        Diag::ArraySizeNotConstantExpression => "Array size is not a constant expression",
        Diag::ArrayTypeOperand => "Invalid operand of array type",
        Diag::AttributeNotAllowedInComp => "'{}' attribute is only allowed in vertex and fragment shaders",
        Diag::AttributeOnlyEntryPointsCanUseIn => "Only entry points can use 'in' attribute",
        Diag::AttributeOnlyEntryPointsCanUseOut => "Only entry points can use 'out' attribute",
        Diag::AutoTypeCannotBeDeduced => "Cannot deduce actual type for variable '{}' with type 'auto'",
        Diag::BitFieldNotIntegral => "Bit-field has non-integral type '{}'",
        Diag::BitFieldSizeNegative => "Width of bit-field ({} bits) is negative",
        Diag::BitFieldSizeTooLarge => "Width of bit-field ({} bits) exceeds the width of its type",
        Diag::BitFieldSizeNull => "Width of bit-field is zero",
        Diag::BitFieldNotSingleDeclarator => "Bitfields must have single declarator",
        Diag::AutoTypeMultipleExpressions => {
            "Initializer for variable '{}' with type 'auto' contains multiple expressions"
        }
        Diag::AutoTypeNestedInitializer => {
            "Cannot deduce type for variable '{}' with type 'auto' from nested initializer list"
        }
        Diag::CapacityArrayDimensionMismatch => "Runtime capacity can only be specified for one dimensional array",
        Diag::CapacityArrayImplicitSize => "Runtime capacity requires the array to be sized to its maximum size",
        Diag::CompilerErrorADLOnTypesNotAllowed => "Cannot use ADL on types",
        Diag::CompilerErrorMemberFuncNoClass => "Compiler error: member function has no class",
        Diag::CompilerErrorChildScopeNotFound => "Compiler error: non-existing child scope",
        Diag::ConstexprDivisionByZero => "Division by zero during constexpr evaluation",
        Diag::ConstexprGlobalNonStatic => {
            "Non-static global variable cannot be constexpr; did you intend to make it static?"
        }
        Diag::ConstexprIfConditionNotConstexpr => "Constexpr if condition is not a constant expression",
        Diag::ConstexprMemberNonStatic => {
            "Non-static data member cannot be constexpr; did you intend to make it static?"
        }
        Diag::ConstexprShiftNegative => "Negative shift count {}",
        Diag::ConstexprShiftTooLarge => "Shift count {} >= width of type 32",
        Diag::ConstexprVarMustBeInitializedByConstantExpr => {
            "Constexpr variable '{}' must be initialized by a constant expression"
        }
        Diag::ConstexprVarMustBeInitializedByCorrectType => {
            "Constexpr variable '{}' must be initialized by a constant expression of type '{}' but got '{}'"
        }
        Diag::ConstexprVarMustBeValidType => {
            "Constexpr variable must be scalar or vector of type 'int', 'uint', 'bool' or 'float'"
        }
        Diag::ConstexprVarMustNotBeArray => "Array variables cannot be constexpr",
        Diag::EmptyClassNotSupportedInBuffer => "Empty classes are not supported in storage or uniform buffers",
        Diag::EntryPointVoidReturn => "Entry point functions must return 'void'",
        Diag::ExpectedArrayMemberInitializer => "Expected array member initializer but got designated initializer",
        Diag::ExpectedColon => "Expected colon ':'",
        Diag::ExpectedComputeShaderEntryPoint => "Expected compute shader entry point function",
        Diag::ExpectedEntryPointResourceAttribute => "Expected entry point resource attribute but got '{}'",
        Diag::ExpectedFragmentShaderEntryPoint => "Expected fragment shader entry point function",
        Diag::ExpectedImageFormat => "Expected image format",
        Diag::ExpectedNParametersForAttribute => "Expected {} parameter(s) for attribute '{}'",
        Diag::ExpectedOneTypename => "Expecting one typename",
        Diag::ExpectedParenthesis => "Expected closing parenthesis",
        Diag::ExpectedRangeParametersForAttribute => "Expected between 1 and {} parameter(s) for attribute '{}'",
        Diag::ExpectedResourceDefinitionOfType => "Expected resource definition of type '{}' but got '{}'",
        Diag::ExpectedResourceOfEitherType => "Expected resource of type '{}' or '{}' but got '{}'",
        Diag::ExpectedResourceOfType => "Expected resource of type '{}' but got '{}'",
        Diag::ExpectedResourceTableInitializer => "Expected resource table initializer",
        Diag::ExpectedScalarInitializer => "Excess elements in scalar initializer",
        Diag::ExpectedVertexShaderEntryPoint => "Expected vertex shader entry point function",
        Diag::ExprCannotContainFunctionCalls => "{} cannot contain function calls",
        Diag::ExprNotIntegralConstant => "Expression is not an integral constant expression",
        Diag::FieldDesignatorNotFound => "Field designator '{}' does not refer to any field in type '{}'",
        Diag::FieldDesignatorOutOfOrder => "Field designator '{}' needs to be specified in declaration order",
        Diag::FunctionCallNotAllowedInReferenceDefinition => "Function calls are not allowed in reference definition",
        Diag::ImplicitPadding12BytesArrayElement => {
            "Implicit padding of 4 bytes per array element, do not use 12 bytes types in arrays"
        }
        Diag::ImplicitPaddingArrayElementStd140 => {
            "Implicit padding of {} bytes per array element, use a 16 bytes type or use a storage buffer"
        }
        Diag::ImplicitPaddingAtEndOfStruct => "Implicit {} bytes padding at the end of '{}', add manual padding",
        Diag::ImplicitPaddingBeforeMember => "Implicit {} bytes padding before '{}', add manual padding",
        Diag::InitializerListRequiresExplicitType => "Initializer list requires explicit type",
        Diag::InliningRecursive => "Cannot inline recursive call",
        Diag::InvalidBinaryOperands => "Invalid operands to binary expression ('{}' {} '{}')",
        Diag::InvalidExprTypeCodegen => "Invalid expression in codegen",
        Diag::InvalidExprTypeChecker => "Invalid expression in type checker",
        Diag::InvalidInlinedFunctionLocation => "Cannot inline function call inside a compound expression",
        Diag::InvalidNumberLiteral => "Unsupported literal",
        Diag::InvalidResourceTypeForResourceTableClass => "Invalid resource of type '{}' for resource table class",
        Diag::InvalidSubscript => "Subscripted value is not an array, pointer, or vector",
        Diag::InvalidUnaryArgumentType => "Invalid argument type '{0}' to unary expression ({0}'{1}')",
        Diag::MissingParameterForCall => "Missing parameter for call to '{}'",
        Diag::ConditionAttributeDeclaredHere => "Condition declared here",
        Diag::ConditionAttributeMultiple => "Only one condition attribute is allowed",
        Diag::ConditionAttributeNotChecked => "Access to conditional resource '{}' is not guarded by any static check",
        Diag::ConditionAttributeNotOnResource => "Condition attribute is only allowed on resources declaration",
        Diag::ConditionAttributeUnsupported => "Condition attribute is not compatible with resource type '{}'",
        Diag::CompilationConstantRedefinition => "Redefinition of compilation constant '{}'",
        Diag::CompilationConstantPreviousDecl => "Previous definition is here",
        Diag::NonConstVariableInExpr => "Read of non-const variable is not allowed in a {}",
        Diag::NoteDeclarationUnionRequested => "In declaration of union '{}' requested here",
        Diag::NoteInDeclarationOfVariable => "In declaration of '{}' of type '{}'",
        Diag::NoteInInliningOf => "In inlining of function '{}' requested here",
        Diag::NoteInStorageBufferDeclaration => "In this storage buffer declaration",
        Diag::NoteInUniformBufferDeclaration => "In this uniform buffer declaration",
        Diag::NoteInstantiationClassTemplateRequested => {
            "In instantiation of class template specialization '{}' requested here"
        }
        Diag::NoteInstantiationFuncTemplateRequested => {
            "In instantiation of function template specialization '{}' requested here"
        }
        Diag::NotePreviousDefinition => "Previous definition of '{}' is here",
        Diag::OperatorCalledIsNotFunction => "Called object type '{}' is not a function",
        Diag::OperatorInvalidTernary => "Incompatible operand types ('{}' and '{}')",
        Diag::OperatorBitfieldInvalid => "Increment and decrement operators are not supported on bitfield",
        Diag::OperatorTokenInvalid => "Invalid operator token '{}'",
        Diag::OverloadAmbiguous => "Call to '{}' is ambiguous for parameters '{}' with candidates: {}",
        Diag::OverloadNotFound => "No matching function for call to '{}' for parameters {} with candidates: {}",
        Diag::ParserTrailingInput => "Trailing input",
        Diag::Redefinition => "Redefinition of '{}'",
        Diag::RedefinitionOfEntryPointFunction => "Redefinition of entry point function '{}'",
        Diag::RedefinitionTemplate => "Redefinition of template '{}'",
        Diag::ReferenceCannotBindNonConstSubscript => {
            "Reference cannot bind to expression of non-const subscript index"
        }
        Diag::ReferenceCannotBindSideEffect => "Reference cannot bind to an expression with side effects",
        Diag::ReferenceCannotBindTemporary => "Reference cannot bind to a temporary",
        Diag::ReferenceMixedVarDecl => "Variable declaration must declare either no reference or only reference",
        Diag::ReferenceTypeMismatch => "Reference to type '{}' cannot bind to a value of unrelated type '{}'",
        Diag::ReferenceVariableRequiresInitializer => "Declaration of reference variable '{}' requires an initializer",
        Diag::ResourceAttributesOnlyOnEntryPointArgs => {
            "Resource attributes are only supported on entry point arguments"
        }
        Diag::ResourceOutOfClassDeclaration => "Out of class resource declaration",
        Diag::ResourceTableConstructorNotAllowed => {
            "Calling resource table constructor '{0}' is not allowed; use 'resource_table_get({0})' instead"
        }
        Diag::ResourceTableDeclarationAlreadyOfType => "Declaration is already of type '{}'",
        Diag::ResourceTableMustBeReference => "Resource table must be declared as reference",
        Diag::ResourcesNotAllowedInAnonymousStruct => "Resources cannot be declared in an anonymous struct",
        Diag::ReturnOutsideFunction => "Return statement outside of a function",
        Diag::StaticBranchConstexprIfNotAllowed => "'if' statement cannot be 'constexpr' inside a static branch",
        Diag::StaticBranchMissingPrevious => {
            "Statement cannot be tagged as 'static_branch' because previous statement also isn't"
        }
        Diag::StaticBranchRequiredByPrevious => {
            "Statement must be tagged as 'static_branch' because previous statement is"
        }
        Diag::StaticDataMemberNotAllowed => "Static data member '{}' not allowed in {} {}",
        Diag::StructuredBindingNotEnoughNames => "Not enough names in structure binding",
        Diag::StructuredBindingTooManyNames => "Too many names in structure binding",
        Diag::SubscriptNotInt => "Array subscript is not an integer",
        Diag::TemplateInvalidArg => "Invalid argument for template parameter '{}'",
        Diag::TemplateMissingArgument => "Missing argument for template parameter '{}'",
        Diag::TemplateMissingDefinition => "Missing template definition",
        Diag::TemplateMissingExplicitArguments => "Missing explicit template arguments",
        Diag::TemplateMissingInstantiation => "Missing explicit instantiation of template '{}'",
        Diag::TemplateMissingParameters => "Missing template parameters",
        Diag::TemplateMissingParametersForType => "Missing template parameters for '{}'",
        Diag::TemplateMissingParentClassInstantiation => {
            "Missing instantiation of parent class for instantiation of '{}'"
        }
        Diag::TemplateParameterCountMismatch => "Template parameter count must match declaration argument count",
        Diag::TemplateParameterNotConstexpr => "Non-type template argument is not a constant expression",
        Diag::TypeNotAllowedInStorageBuffer => "Type '{}' is not allowed in storage buffer{}",
        Diag::TypeNotAllowedInUniformAndStorageBuffer => "Type '{}' is not allowed in uniform and storage buffer{}",
        Diag::TypeNotAllowedInUniformBufferImplicitPadding => {
            "Type '{}' is not allowed in uniform buffer because it contains implicit padding"
        }
        Diag::TypeNotConvertibleToBool => "Value of type '{}' is not contextually convertible to 'bool'",
        Diag::UnionArrayUnsupported => "Unsupported array at union base scope; wrap it inside a named struct",
        Diag::UnknownAttribute => "Unknown attribute '{}'",
        Diag::UnknownClassInstantiation => "Compiler error: Can't find class symbol",
        Diag::UnknownFunction => "Unknown function name '{}'",
        Diag::UnknownIdentifier => "Use of undeclared identifier '{}'",
        Diag::UnknownMember => "Unknown member '{}'",
        Diag::UnknownTypeName => "Unknown type name",
        Diag::UnknownTypeNameWithArg => "Unknown type name '{}'",
        Diag::UnknownVariable => "Unknown variable '{}'",
        Diag::UnrolledLoopCommaOperator => "Comma operator is not allowed in unrolled loop statement",
        Diag::UnrolledLoopInvalidExpression => {
            "Expected '++{0}', '--{0}', '{0}++', '{0}--' or '{0} = expr', '{0} += expr', \
             '{0} -= expr', '{0} /= expr', '{0} *= expr' for unrolled loop expression"
        }
        Diag::UnrolledLoopMissingAssignment => {
            "Loop variable needs to be assigned a value (using assignment) for unrolled loops"
        }
        Diag::UnrolledLoopMissingInit => "Init statement needs to define the loop variable for unrolled loops",
        Diag::UnrolledLoopMultipleVariables => "Multiple variables declared in unrolled loop",
        Diag::UnrolledLoopMustAssignToVar => "Unrolled loop expression must assign to '{}'",
        Diag::UnrolledLoopNonIntVar => "Loop variable needs to be an integer type for unrolled loops",
        Diag::UnrolledLoopNotConstexpr => "Non-constant expression in unrolled loop control",
        Diag::UnrolledLoopTooManyIterations => "Loop unrolling generates too many iterations (over 64)",
        Diag::UnsupportedSymbolInExpr => "Unsupported symbol '{}' inside {}",
        Diag::UsingNamespaceNotSupported => "Using namespace statements are not supported",
    }
}

/// A diagnostic on its way to a `NodeErrorHandler`, as a value: what `Result` and `ResultPair` carry.
pub trait DiagException<'a> {
    fn report_to(&self, handler: &NodeErrorHandler<'a>);
}

/// A diagnostic about a node, not reported yet.
#[derive(Clone, Debug)]
pub struct AstNodeException<'a> {
    pub node: ast::Node<'a>,
    pub diag: Diag,
    pub param1: String,
    pub param2: String,
    pub param3: String,
}

impl<'a> AstNodeException<'a> {
    /// `params`: up to three, the ones left out are empty.
    pub fn new(node: impl Into<ast::Node<'a>>, diag: Diag, params: &[&str]) -> Self {
        let [param1, param2, param3] = three_params(params);
        AstNodeException { node: node.into(), diag, param1, param2, param3 }
    }
}

impl<'a> DiagException<'a> for AstNodeException<'a> {
    fn report_to(&self, handler: &NodeErrorHandler<'a>) {
        handler.error(self.node, self.diag, &[&self.param1, &self.param2, &self.param3]);
    }
}

/// A diagnostic about a token, not reported yet.
#[derive(Clone, Debug)]
pub struct TokenException<'a> {
    pub tok: Token<'a>,
    pub diag: Diag,
    pub param1: String,
    pub param2: String,
    pub param3: String,
}

impl<'a> TokenException<'a> {
    /// `params`: up to three, the ones left out are empty.
    pub fn new(tok: Token<'a>, diag: Diag, params: &[&str]) -> Self {
        let [param1, param2, param3] = three_params(params);
        TokenException { tok, diag, param1, param2, param3 }
    }
}

impl<'a> DiagException<'a> for TokenException<'a> {
    fn report_to(&self, handler: &NodeErrorHandler<'a>) {
        handler.error(self.tok, self.diag, &[&self.param1, &self.param2, &self.param3]);
    }
}

fn three_params(params: &[&str]) -> [String; 3] {
    debug_assert!(params.len() <= 3);
    std::array::from_fn(|i| params.get(i).map_or(String::new(), |param| param.to_string()))
}

/// Where a diagnostic may point: a token, a node (its first token) or a typed node.
pub trait DiagPlace<'a> {
    fn diag_token(&self) -> Token<'a>;
}

impl<'a> DiagPlace<'a> for Token<'a> {
    fn diag_token(&self) -> Token<'a> {
        *self
    }
}

impl<'a> DiagPlace<'a> for ast::Node<'a> {
    fn diag_token(&self) -> Token<'a> {
        self.front()
    }
}

impl<'a, T: ast::TypedNode<'a>> DiagPlace<'a> for T {
    fn diag_token(&self) -> Token<'a> {
        let node: ast::Node<'a> = (*self).into();
        node.front()
    }
}

type NoteStack<'a> = Rc<RefCell<Vec<(Token<'a>, String)>>>;

/// Reports go through `&self`. A clone reports to the same handler and shares the notes.
#[derive(Clone, Debug)]
pub struct NodeErrorHandler<'a> {
    pub err_handler: &'a ErrorHandler,
    /// Stack of notes to add to the error.
    note_stack: NoteStack<'a>,
}

impl<'a> NodeErrorHandler<'a> {
    pub fn new(handler: &'a ErrorHandler) -> Self {
        NodeErrorHandler { err_handler: handler, note_stack: NoteStack::default() }
    }

    /// `error(Token, msg)` and `error(Node, msg)`: a text of the caller's own.
    pub fn error_msg(&self, place: impl DiagPlace<'a>, msg: &str) {
        if self.err_handler.has_error() {
            return;
        }
        let mut errors = vec![(place.diag_token(), msg.to_string())];
        errors.extend(self.note_stack.borrow().iter().rev().cloned());
        self.err_handler.report_all(&errors);
    }

    /// `error(optional<AstNodeException>)` and `error(optional<TokenException>)`: pipe error if existing.
    pub fn error_opt<E: DiagException<'a>>(&self, err: &Option<E>) {
        if let Some(err) = err {
            err.report_to(self);
        }
    }

    /// `error(Token, Diag, args...)` and `error(Node, Diag, args...)`.
    pub fn error(&self, place: impl DiagPlace<'a>, code: Diag, args: &[&dyn Display]) {
        // Before the text is made: only the first report counts.
        if self.err_handler.has_error() {
            return;
        }
        self.error_msg(place, &mini_fmt::format(diagnostic_message_get(code), args));
    }

    /// `note(...)` and the macro `NOTE`: a line added to the errors reported while the value lives. Bind it to a
    /// name (`let _note = `; plain `_` would drop it at once).
    pub fn note(&self, place: impl DiagPlace<'a>, code: Diag, args: &[&dyn Display]) -> ScopedNote<'a> {
        ScopedNote::new(place.diag_token(), mini_fmt::format(diagnostic_message_get(code), args), &self.note_stack)
    }
}

/// `NodeErrorHandler::ScopedNote`. It shares the stack instead of borrowing the handler, so the step that holds the
/// note stays free to change itself.
#[must_use = "the note is taken back when this value is dropped"]
#[derive(Debug)]
pub struct ScopedNote<'a> {
    note_stack: NoteStack<'a>,
}

impl<'a> ScopedNote<'a> {
    fn new(tok: Token<'a>, msg: String, note_stack: &NoteStack<'a>) -> Self {
        note_stack.borrow_mut().push((tok, msg));
        ScopedNote { note_stack: Rc::clone(note_stack) }
    }
}

impl Drop for ScopedNote<'_> {
    fn drop(&mut self) {
        self.note_stack.borrow_mut().pop();
    }
}

/// `bsl::Result`: a value and, maybe, what went wrong. Unlike `std::result::Result` it has a value in both cases.
/// The original's default for the second type is `AstNodeException`: see `NodeResult`.
#[derive(Clone, Copy, Debug)]
pub struct Result<T, ExceptionT> {
    pub value: T,
    pub err: Option<ExceptionT>,
}

/// `Result<T>` of the original.
pub type NodeResult<'a, T> = Result<T, AstNodeException<'a>>;

impl<T: Default, ExceptionT> Default for Result<T, ExceptionT> {
    fn default() -> Self {
        Result { value: T::default(), err: None }
    }
}

/// A value without an error.
impl<T, ExceptionT> From<T> for Result<T, ExceptionT> {
    fn from(value: T) -> Self {
        Result { value, err: None }
    }
}

impl<T, ExceptionT> Result<T, ExceptionT> {
    /// `unwrap(NodeErrorHandler *)`: the value; the error, if there is one, is reported.
    pub fn unwrap<'a>(self, handler: &NodeErrorHandler<'a>) -> T
    where
        ExceptionT: DiagException<'a>,
    {
        handler.error_opt(&self.err);
        self.value
    }

    /// `unwrap(optional<AstNodeException> &)`: transfer error if not yet set.
    pub fn unwrap_into(self, other_err: &mut Option<ExceptionT>) -> T {
        if other_err.is_none() {
            *other_err = self.err;
        }
        self.value
    }
}

/// `bsl::ResultPair`.
#[derive(Clone, Copy, Debug)]
pub struct ResultPair<T, U, ExceptionT> {
    pub first: T,
    pub second: U,
    pub err: Option<ExceptionT>,
}

/// `ResultPair<T, U>` of the original.
pub type NodeResultPair<'a, T, U> = ResultPair<T, U, AstNodeException<'a>>;

impl<T, U, ExceptionT> ResultPair<T, U, ExceptionT> {
    /// `unwrap(NodeErrorHandler *)`: the values; the error, if there is one, is reported.
    pub fn unwrap<'a>(self, handler: &NodeErrorHandler<'a>) -> (T, U)
    where
        ExceptionT: DiagException<'a>,
    {
        handler.error_opt(&self.err);
        (self.first, self.second)
    }

    /// `unwrap(optional<AstNodeException> &)`: transfer error if not yet set.
    pub fn unwrap_into(self, other_err: &mut Option<ExceptionT>) -> (T, U) {
        if other_err.is_none() {
            *other_err = self.err;
        }
        (self.first, self.second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_stream::tests::parser_from;

    #[test]
    fn format() {
        assert_eq!(mini_fmt::format("a {} b {}", &[&1, &"x"]), "a 1 b x");
        assert_eq!(mini_fmt::format("{0} {1} {0}", &[&"p", &"q"]), "p q p");
        // Without an argument: `{}` gives nothing, `{N}` stays.
        assert_eq!(mini_fmt::format("[{}] [{2}]", &[]), "[] [{2}]");
        assert_eq!(mini_fmt::format("{a} { {", &[&"p"]), "{a} { {");
        // A brace before the number's own: the first one is text.
        assert_eq!(mini_fmt::format("{ {0}", &[&"p"]), "{ p");
        assert_eq!(
            mini_fmt::format(diagnostic_message_get(Diag::InvalidUnaryArgumentType), &[&"float", &"~"]),
            "Invalid argument type 'float' to unary expression (float'~')"
        );
        assert_eq!(
            mini_fmt::format(diagnostic_message_get(Diag::UnrolledLoopInvalidExpression), &[&"i"]),
            "Expected '++i', '--i', 'i++', 'i--' or 'i = expr', 'i += expr', 'i -= expr', 'i /= expr', 'i *= expr' \
             for unrolled loop expression"
        );
    }

    #[test]
    fn notes_stand_below_the_error() {
        let parser = parser_from("int a;\nfoo bar;\n");
        let err_handler = ErrorHandler::new("file.bsl");
        let handler = NodeErrorHandler::new(&err_handler);
        let _outer = handler.note(parser.get(0), Diag::NoteInInliningOf, &[&"f"]);
        {
            let _gone = handler.note(parser.get(1), Diag::NoteInInliningOf, &[&"g"]);
        }
        let _inner = handler.note(parser.get(1), Diag::NotePreviousDefinition, &[&"a"]);
        handler.error(parser.get(3), Diag::UnknownTypeNameWithArg, &[&"foo"]);
        handler.error(parser.get(0), Diag::UnknownTypeName, &[]);
        let err = err_handler.error().unwrap();
        assert_eq!(err.message, "Unknown type name 'foo'");
        assert_eq!(
            err.full_report,
            "\nfile.bsl:2:1: Unknown type name 'foo'\nfoo bar;\n^~~\
             \nfile.bsl:1:5: Previous definition of 'a' is here\nint a;\n    ^\
             \nfile.bsl:1:1: In inlining of function 'f' requested here\nint a;\n^~~"
        );
    }

    #[test]
    fn results() {
        let parser = parser_from("int a;");
        let err_handler = ErrorHandler::new("");
        let handler = NodeErrorHandler::new(&err_handler);
        assert_eq!(NodeResult::from(3).unwrap(&handler), 3);
        assert!(!err_handler.has_error());

        let failed = |diag| Result { value: 4, err: Some(TokenException::new(parser.get(1), diag, &["a", "b"])) };
        let mut err = None;
        assert_eq!(failed(Diag::ReferenceTypeMismatch).unwrap_into(&mut err), 4);
        assert_eq!(failed(Diag::UnknownMember).unwrap_into(&mut err), 4);
        assert_eq!(err.as_ref().unwrap().diag, Diag::ReferenceTypeMismatch);
        handler.error_opt(&err);
        assert_eq!(
            err_handler.error().unwrap().message,
            "Reference to type 'a' cannot bind to a value of unrelated type 'b'"
        );
        err_handler.reset();
        let pair = ResultPair { first: 1, second: "x", err: failed(Diag::UnknownMember).err };
        assert_eq!(pair.unwrap(&handler), (1, "x"));
        assert_eq!(err_handler.error().unwrap().message, "Unknown member 'a'");
    }
}
