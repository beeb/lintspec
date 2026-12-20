//! A parser with [`slang_solidity`] as the backend
//!
//! This parser is now "legacy" as [`solar_parse`] is much faster.
use std::{
    collections::HashMap,
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use slang_solidity::{
    cst::{
        Cursor, NonterminalKind, Query, QueryMatch, TerminalKind, TextIndex as SlangTextIndex,
        TextRange as SlangTextRange,
    },
    parser::Parser,
};

use crate::{
    definitions::{
        Attributes, Definition, Identifier, Parent, Visibility, constructor::ConstructorDefinition,
        contract::ContractDefinition, enumeration::EnumDefinition, error::ErrorDefinition,
        event::EventDefinition, function::FunctionDefinition, interface::InterfaceDefinition,
        library::LibraryDefinition, modifier::ModifierDefinition, structure::StructDefinition,
        variable::VariableDeclaration,
    },
    error::{ErrorKind, Result},
    interner::INTERNER,
    natspec::{NatSpec, parse_comment},
    parser::DocumentId,
    prelude::OrPanic as _,
    textindex::{TextIndex, TextRange},
    utils::{detect_solidity_version, get_latest_supported_version},
};

use super::{Parse, ParsedDocument, complete_text_ranges};

/// A parser that uses [`slang_solidity`] to identify source items
#[derive(Debug, Clone, Default, bon::Builder)]
#[non_exhaustive]
pub struct SlangParser {
    #[builder(default)]
    pub skip_version_detection: bool,

    #[builder(skip)]
    documents: Arc<Mutex<HashMap<DocumentId, String>>>,
}

impl SlangParser {
    /// The `slang` queries for all source items
    #[must_use]
    pub fn queries() -> Vec<Query> {
        vec![
            ConstructorDefinition::query(),
            EnumDefinition::query(),
            ErrorDefinition::query(),
            EventDefinition::query(),
            FunctionDefinition::query(),
            ModifierDefinition::query(),
            StructDefinition::query(),
            VariableDeclaration::query(),
            ContractDefinition::query(),
            InterfaceDefinition::query(),
            LibraryDefinition::query(),
        ]
    }

    /// Find source item definitions from a root CST [`Cursor`]
    #[must_use]
    pub fn find_items(cursor: Cursor) -> Vec<Definition> {
        let mut out = Vec::new();
        for m in cursor.query(Self::queries()) {
            let def = match m.query_index() {
                0 => Some(
                    ConstructorDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner())),
                ),
                1 => Some(
                    EnumDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner())),
                ),
                2 => Some(
                    ErrorDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner())),
                ),
                3 => Some(
                    EventDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner())),
                ),
                4 => {
                    let def = FunctionDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner()));
                    if out.contains(&def) { None } else { Some(def) }
                }
                5 => {
                    let def = ModifierDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner()));
                    if out.contains(&def) { None } else { Some(def) }
                }
                6 => Some(
                    StructDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner())),
                ),
                7 => Some(
                    VariableDeclaration::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner())),
                ),
                8 => {
                    let def = ContractDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner()));
                    if out.contains(&def) { None } else { Some(def) }
                }
                9 => {
                    let def = InterfaceDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner()));
                    if out.contains(&def) { None } else { Some(def) }
                }
                10 => Some(
                    LibraryDefinition::extract(m)
                        .unwrap_or_else(|e| Definition::NatspecParsingError(e.into_inner())),
                ),
                _ => unreachable!(),
            };
            if let Some(def) = def {
                out.push(def);
            }
        }
        out
    }
}

impl Parse for SlangParser {
    fn parse_document(
        &mut self,
        input: impl io::Read,
        path: Option<impl AsRef<Path>>,
        keep_contents: bool,
    ) -> Result<ParsedDocument> {
        fn inner(
            this: &mut SlangParser,
            mut input: impl io::Read,
            path: Option<PathBuf>,
            keep_contents: bool,
        ) -> Result<ParsedDocument> {
            let path = path.unwrap_or(PathBuf::from("<stdin>"));
            let mut source = String::new();
            input
                .read_to_string(&mut source)
                .map_err(|err| ErrorKind::IOError {
                    path: PathBuf::new(),
                    err,
                })?;
            let solidity_version = if this.skip_version_detection {
                get_latest_supported_version()
            } else {
                detect_solidity_version(&source, &path)?
            };
            let parser = Parser::create(solidity_version).or_panic("parser should initialize");
            let output = parser.parse_file_contents(&source);
            if !output.is_valid() {
                let Some(error) = output.errors().first() else {
                    return Err(ErrorKind::UnknownError.into());
                };
                return Err(ErrorKind::ParsingError {
                    path,
                    loc: error.text_range().start.into(),
                    message: error.message(),
                }
                .into());
            }
            let document_id = DocumentId::new();
            let cursor = output.create_tree_cursor();
            let mut definitions = SlangParser::find_items(cursor);
            complete_text_ranges(&source, &mut definitions);
            if keep_contents {
                let mut documents = this
                    .documents
                    .lock()
                    .or_panic("mutex should not be poisoned");
                documents.insert(document_id, source);
            }
            Ok(ParsedDocument {
                definitions,
                id: document_id,
            })
        }
        inner(
            self,
            input,
            path.map(|p| p.as_ref().to_path_buf()),
            keep_contents,
        )
    }

    fn get_sources(self) -> Result<HashMap<DocumentId, String>> {
        Ok(Arc::try_unwrap(self.documents)
            .map_err(|_| ErrorKind::DanglingParserReferences)?
            .into_inner()
            .or_panic("mutex should not be poisoned"))
    }
}

/// A trait to extract definitions from a [`slang_solidity`] CST
pub trait Extract {
    /// Return a [`slang_solidity`] [`Query`] used to extract information about the source item
    fn query() -> Query;

    /// Extract information from the query matches
    fn extract(m: QueryMatch) -> Result<Definition>;
}

impl Extract for ConstructorDefinition {
    fn query() -> Query {
        Query::create(
            "@constructor [ConstructorDefinition
            parameters:[ParametersDeclaration
                @constructor_params parameters:[Parameters]
            ]
            @constructor_attr attributes:[ConstructorAttributes]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let constructor = capture(&m, "constructor")?;
        let params = capture(&m, "constructor_params")?;
        let attr = capture(&m, "constructor_attr")?;

        let span_start = find_definition_start(&constructor);
        let span_end = attr.text_range().end.into();
        let span = span_start..span_end;

        let params = extract_params(&params, NonterminalKind::Parameter);
        let natspec = extract_comment(&constructor.clone(), &[])?;
        let parent = extract_parent_name(constructor);

        Ok(ConstructorDefinition {
            parent,
            span,
            params,
            natspec,
        }
        .into())
    }
}

impl Extract for EnumDefinition {
    fn query() -> Query {
        Query::create(
            "@enum [EnumDefinition
            @enum_name name:[Identifier]
            @enum_members members:[EnumMembers]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let enumeration = capture(&m, "enum")?;
        let name = capture(&m, "enum_name")?;
        let members = capture(&m, "enum_members")?;

        let span = find_definition_start(&enumeration)..find_definition_end(&enumeration);
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let members = extract_enum_members(&members);
        let natspec = extract_comment(&enumeration.clone(), &[])?;
        let parent = extract_parent_name(enumeration);

        Ok(EnumDefinition {
            parent,
            name,
            span,
            members,
            natspec,
        }
        .into())
    }
}

impl Extract for ErrorDefinition {
    fn query() -> Query {
        Query::create(
            "@err [ErrorDefinition
            @err_name name:[Identifier]
            @err_params members:[ErrorParametersDeclaration]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let err = capture(&m, "err")?;
        let name = capture(&m, "err_name")?;
        let params = capture(&m, "err_params")?;

        let span = find_definition_start(&err)..find_definition_end(&err);
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let params = extract_identifiers(&params);
        let natspec = extract_comment(&err.clone(), &[])?;
        let parent = extract_parent_name(err);

        Ok(ErrorDefinition {
            parent,
            name,
            span,
            params,
            natspec,
        }
        .into())
    }
}

impl Extract for EventDefinition {
    fn query() -> Query {
        Query::create(
            "@event [EventDefinition
            @event_name name:[Identifier]
            @event_params parameters:[EventParametersDeclaration]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let event = capture(&m, "event")?;
        let name = capture(&m, "event_name")?;
        let params = capture(&m, "event_params")?;

        let span = find_definition_start(&event)..find_definition_end(&event);
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let params = extract_params(&params, NonterminalKind::EventParameter);
        let natspec = extract_comment(&event.clone(), &[])?;
        let parent = extract_parent_name(event);

        Ok(EventDefinition {
            parent,
            name,
            span,
            params,
            natspec,
        }
        .into())
    }
}

impl Extract for FunctionDefinition {
    fn query() -> Query {
        Query::create(
            "@function [FunctionDefinition
            @keyword function_keyword:[FunctionKeyword]
            @function_name name:[FunctionName]
            parameters:[ParametersDeclaration
                @function_params parameters:[Parameters]
            ]
            @function_attr attributes:[FunctionAttributes]
            returns:[ReturnsDeclaration
                @function_returns_declaration variables:[ParametersDeclaration
                    @function_returns parameters:[Parameters]
                ]
            ]?
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let func = capture(&m, "function")?;
        let name = capture(&m, "function_name")?;
        let params = capture(&m, "function_params")?;
        let attributes = capture(&m, "function_attr")?;
        let returns_declaration = capture_opt(&m, "function_returns_declaration")?;
        let returns = capture_opt(&m, "function_returns")?;

        let span_start = find_definition_start(&func);
        let span_end = returns_declaration
            .as_ref()
            .map_or_else(|| attributes.text_range().end.into(), find_definition_end);
        let span = span_start..span_end;
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let params = extract_params(&params, NonterminalKind::Parameter);
        let returns = returns.map_or_default(|r| extract_params(&r, NonterminalKind::Parameter));
        let natspec = extract_comment(&func.clone(), &returns)?;
        let parent = extract_parent_name(func);

        Ok(FunctionDefinition {
            parent,
            name,
            span,
            params,
            returns,
            natspec,
            attributes: extract_attributes(&attributes),
        }
        .into())
    }
}

impl Extract for ModifierDefinition {
    fn query() -> Query {
        Query::create(
            "@modifier [ModifierDefinition
            @modifier_name name:[Identifier]
            parameters:[ParametersDeclaration
                @modifier_params parameters:[Parameters]
            ]?
            @modifier_attr attributes:[ModifierAttributes]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let modifier = capture(&m, "modifier")?;
        let name = capture(&m, "modifier_name")?;
        let params = capture_opt(&m, "modifier_params")?;
        let attr = capture(&m, "modifier_attr")?;

        let span_start = find_definition_start(&modifier);
        let span_end = attr.text_range().end.into();
        let span = span_start..span_end;
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let params = params.map_or_default(|p| extract_params(&p, NonterminalKind::Parameter));

        let natspec = extract_comment(&modifier.clone(), &[])?;
        let parent = extract_parent_name(modifier);

        Ok(ModifierDefinition {
            parent,
            name,
            span,
            params,
            natspec,
            attributes: extract_attributes(&attr),
        }
        .into())
    }
}

impl Extract for StructDefinition {
    fn query() -> Query {
        Query::create(
            "@struct [StructDefinition
            @struct_name name:[Identifier]
            @struct_members members:[StructMembers]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let structure = capture(&m, "struct")?;
        let name = capture(&m, "struct_name")?;
        let members = capture(&m, "struct_members")?;

        let span = find_definition_start(&structure)..find_definition_end(&structure);
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let members = extract_struct_members(&members)?;
        let natspec = extract_comment(&structure.clone(), &[])?;
        let parent = extract_parent_name(structure);

        Ok(StructDefinition {
            parent,
            name,
            span,
            members,
            natspec,
        }
        .into())
    }
}

impl Extract for VariableDeclaration {
    fn query() -> Query {
        Query::create(
            "@variable [StateVariableDefinition
            @variable_attr attributes:[StateVariableAttributes]
            @variable_name name:[Identifier]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let variable = capture(&m, "variable")?;
        let attributes = capture(&m, "variable_attr")?;
        let name = capture(&m, "variable_name")?;

        let span = find_definition_start(&variable)..find_definition_end(&variable);
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let natspec = extract_comment(&variable.clone(), &[])?;
        let parent = extract_parent_name(variable);

        Ok(VariableDeclaration {
            parent,
            name,
            span,
            natspec,
            attributes: extract_attributes(&attributes),
        }
        .into())
    }
}

impl Extract for ContractDefinition {
    fn query() -> Query {
        Query::create(
            "@contract [ContractDefinition
            @contract_name name:[Identifier]
            @contract_spec inheritance:[InheritanceSpecifier]?
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let contract = capture(&m, "contract")?;
        let name = capture(&m, "contract_name")?;
        let spec = capture_opt(&m, "contract_spec")?;

        let span_start = find_definition_start(&contract);
        let span_end = spec
            .as_ref()
            .map_or_else(|| name.text_range().end.into(), find_definition_end);
        let span = span_start..span_end;
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let natspec = extract_comment(&contract.clone(), &[])?;

        Ok(ContractDefinition {
            name,
            span,
            natspec,
        }
        .into())
    }
}

impl Extract for InterfaceDefinition {
    fn query() -> Query {
        Query::create(
            "@iface [InterfaceDefinition
            @iface_name name:[Identifier]
            @iface_spec inheritance:[InheritanceSpecifier]?
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let iface = capture(&m, "iface")?;
        let name = capture(&m, "iface_name")?;
        let spec = capture_opt(&m, "iface_spec")?;

        let span_start = find_definition_start(&iface);
        let span_end = spec
            .as_ref()
            .map_or_else(|| name.text_range().end.into(), find_definition_end);
        let span = span_start..span_end;
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let natspec = extract_comment(&iface.clone(), &[])?;

        Ok(InterfaceDefinition {
            name,
            span,
            natspec,
        }
        .into())
    }
}

impl Extract for LibraryDefinition {
    fn query() -> Query {
        Query::create(
            "@library [LibraryDefinition
            @library_name name:[Identifier]
        ]",
        )
        .or_panic("query should compile")
    }

    fn extract(m: QueryMatch) -> Result<Definition> {
        let library = capture(&m, "library")?;
        let name = capture(&m, "library_name")?;

        let span = find_definition_start(&library)..name.text_range().end.into();
        let name = INTERNER.get_or_intern(name.node().unparse().trim());
        let natspec = extract_comment(&library.clone(), &[])?;

        Ok(LibraryDefinition {
            name,
            span,
            natspec,
        }
        .into())
    }
}

/// Retrieve and unwrap the first capture of a parser match, or return with an [`Error`](crate::error::Error)
pub fn capture(m: &QueryMatch, name: &str) -> Result<Cursor> {
    match m
        .capture(name)
        .map(|capture| capture.cursors().first().cloned())
    {
        Some(Some(res)) => Ok(res),
        _ => Err(ErrorKind::UnknownError.into()),
    }
}

/// Retrieve and unwrap the first capture of a parser match if one exists.
pub fn capture_opt(m: &QueryMatch, name: &str) -> Result<Option<Cursor>> {
    match m
        .capture(name)
        .map(|capture| capture.cursors().first().cloned())
    {
        Some(Some(res)) => Ok(Some(res)),
        Some(None) => Ok(None),
        _ => Err(ErrorKind::UnknownError.into()),
    }
}

/// Extract parameters from a function-like source item.
///
/// The node kind that holds the `Identifier` (`Parameter`, `EventParameter`) must be provided with `kind`.
#[must_use]
pub fn extract_params(cursor: &Cursor, kind: NonterminalKind) -> Vec<Identifier> {
    let mut cursor = cursor.spawn();
    let mut out = Vec::new();
    while cursor.go_to_next_nonterminal_with_kind(kind) {
        let mut sub_cursor = cursor.spawn();
        let mut found = false;
        while sub_cursor.go_to_next_terminal_with_kind(TerminalKind::Identifier) {
            if sub_cursor.label().to_string() != "name" {
                continue;
            }
            found = true;
            out.push(Identifier {
                name: Some(INTERNER.get_or_intern(sub_cursor.node().unparse().trim())),
                span: textrange(sub_cursor.text_range()),
            });
        }
        if !found {
            out.push(Identifier {
                name: None,
                span: find_definition_start(&cursor)..find_definition_end(&cursor),
            });
        }
    }
    out
}

/// Extract and parse the [`NatSpec`] comment information, if any
pub fn extract_comment(cursor: &Cursor, returns: &[Identifier]) -> Result<Option<NatSpec>> {
    let mut cursor = cursor.spawn();
    let mut items = Vec::new();
    while cursor.go_to_next() {
        if cursor.node().is_terminal_with_kinds(&[
            TerminalKind::MultiLineNatSpecComment,
            TerminalKind::SingleLineNatSpecComment,
        ]) {
            let comment = &cursor.node().unparse();
            let mut trimmed = comment.trim_start();
            if trimmed.starts_with("////") || trimmed.starts_with("/***") {
                // avoid a parsing error in those cases, we simply ignore those as if they were non-NatSpec comments
                continue;
            }
            let offset = cursor.text_range().start.utf8 + comment.len() - trimmed.len();
            let mut natspec = parse_comment(&mut trimmed)
                .map_err(|e| ErrorKind::NatspecParsingError {
                    parent: extract_parent_name(cursor.clone()),
                    span: textrange(cursor.text_range()),
                    message: e.to_string(),
                })?
                .populate_returns(returns);
            for item in &mut natspec.items {
                item.span.start.utf8 += offset;
                item.span.end.utf8 += offset;
            }
            items.push((
                cursor.node().kind().to_string(), // the node type to differentiate multiline from single line
                cursor.text_range().start.line, // the line number to remove unwanted single-line comments
                natspec,
            ));
        } else if cursor.node().is_terminal_with_kinds(&[
            TerminalKind::ContractKeyword,
            TerminalKind::InterfaceKeyword,
            TerminalKind::LibraryKeyword,
            TerminalKind::ConstructorKeyword,
            TerminalKind::EnumKeyword,
            TerminalKind::ErrorKeyword,
            TerminalKind::EventKeyword,
            TerminalKind::FunctionKeyword,
            TerminalKind::ModifierKeyword,
            TerminalKind::StructKeyword,
        ]) | cursor
            .node()
            .is_nonterminal_with_kind(NonterminalKind::StateVariableAttributes)
        {
            // anything after this node should be ignored, because we enter the item's body
            break;
        }
    }
    if let Some("MultiLineNatSpecComment") = items.last().map(|(kind, _, _)| kind.as_str())
        && let Some((_, _, natspec)) = items.pop()
    {
        // if the last comment is multiline, we ignore all previous comments
        return Ok(Some(natspec));
    }
    // the last comment is single-line
    // we need to take the comments (in reverse) up to an empty line or a multiline comment (exclusive)
    let mut res = Vec::new();
    let mut iter = items.into_iter().rev().peekable();
    while let Some((_, item_line, item)) = iter.next() {
        res.push(item);
        if let Some((next_kind, next_line, _)) = iter.peek()
            && (next_kind == "MultiLineNatSpecComment" || *next_line < item_line - 1)
        {
            // the next comments up should be ignored
            break;
        }
    }
    if res.is_empty() {
        return Ok(None);
    }
    Ok(Some(res.into_iter().rev().fold(
        NatSpec::default(),
        |mut acc, mut i| {
            acc.append(&mut i);
            acc
        },
    )))
}

/// Extract identifiers from a CST node, filtered by label equal to `name`
#[must_use]
pub fn extract_identifiers(cursor: &Cursor) -> Vec<Identifier> {
    let mut cursor = cursor.spawn();
    let mut out = Vec::new();
    while cursor.go_to_next_terminal_with_kind(TerminalKind::Identifier) {
        if cursor.label().to_string() != "name" {
            continue;
        }
        out.push(Identifier {
            name: Some(INTERNER.get_or_intern(cursor.node().unparse().trim())),
            span: textrange(cursor.text_range()),
        });
    }
    out
}

/// Extract the attributes (visibility and override) from a function-like item or state variable
#[must_use]
pub fn extract_attributes(cursor: &Cursor) -> Attributes {
    let mut cursor = cursor.spawn();
    let mut out = Attributes::default();
    while cursor.go_to_next_terminal_with_kinds(&[
        TerminalKind::ExternalKeyword,
        TerminalKind::InternalKeyword,
        TerminalKind::PrivateKeyword,
        TerminalKind::PublicKeyword,
        TerminalKind::OverrideKeyword,
    ]) {
        match cursor
            .node()
            .as_terminal()
            .or_panic("should be terminal kind")
            .kind
        {
            TerminalKind::ExternalKeyword => out.visibility = Visibility::External,
            TerminalKind::InternalKeyword => out.visibility = Visibility::Internal,
            TerminalKind::PrivateKeyword => out.visibility = Visibility::Private,
            TerminalKind::PublicKeyword => out.visibility = Visibility::Public,
            TerminalKind::OverrideKeyword => out.r#override = true,
            _ => unreachable!(),
        }
    }
    out
}

/// Find the parent's name (contract, interface, library), if any
#[must_use]
pub fn extract_parent_name(mut cursor: Cursor) -> Option<Parent> {
    while cursor.go_to_parent() {
        if let Some(parent) = cursor.node().as_nonterminal_with_kinds(&[
            NonterminalKind::ContractDefinition,
            NonterminalKind::InterfaceDefinition,
            NonterminalKind::LibraryDefinition,
        ]) {
            for child in &parent.children {
                if child.is_terminal_with_kind(TerminalKind::Identifier) {
                    let name = INTERNER
                        .get_or_intern(child.node.unparse().trim())
                        .resolve_with(&INTERNER);
                    return Some(match parent.kind {
                        NonterminalKind::ContractDefinition => Parent::Contract(name),
                        NonterminalKind::InterfaceDefinition => Parent::Interface(name),
                        NonterminalKind::LibraryDefinition => Parent::Library(name),
                        _ => unreachable!(),
                    });
                }
            }
        }
    }
    None
}

/// Extract the identifiers of each of an enum's variants
#[must_use]
pub fn extract_enum_members(cursor: &Cursor) -> Vec<Identifier> {
    let mut cursor = cursor.spawn();
    let mut out = Vec::new();
    while cursor.go_to_next_terminal_with_kind(TerminalKind::Identifier) {
        out.push(Identifier {
            name: Some(INTERNER.get_or_intern(cursor.node().unparse().trim())),
            span: textrange(cursor.text_range()),
        });
    }
    out
}

/// Extract the identifiers for each of a struct's members
pub fn extract_struct_members(cursor: &Cursor) -> Result<Vec<Identifier>> {
    let cursor = cursor.spawn();
    let mut out = Vec::new();
    let query = Query::create(
        "[StructMember
        @member_name name:[Identifier]
    ]",
    )
    .or_panic("query should compile");
    for m in cursor.query(vec![query]) {
        let member_name = capture(&m, "member_name")?;
        out.push(Identifier {
            name: Some(INTERNER.get_or_intern(member_name.node().unparse().trim())),
            span: textrange(member_name.text_range()),
        });
    }
    Ok(out)
}

/// Find the end index of a definition by ignoring the trailing trivia
#[must_use]
pub fn find_definition_end(cursor: &Cursor) -> TextIndex {
    let default = cursor.text_range().end.into();
    let mut cursor = cursor.spawn();
    if !cursor.go_to_last_child() {
        return default;
    }
    if !cursor.node().is_trivia() {
        return cursor.text_range().end.into();
    }
    while cursor.go_to_previous() {
        if cursor.node().is_trivia() {
            continue;
        }
        return cursor.text_range().end.into();
    }
    default
}

/// Find the start index of a definition by ignoring any leading whitespace trivia
#[must_use]
pub fn find_definition_start(cursor: &Cursor) -> TextIndex {
    let default = cursor.text_range().start.into();
    let mut cursor = cursor.spawn();
    while cursor.go_to_next() {
        if cursor.node().is_terminal_with_kinds(&[
            TerminalKind::Whitespace,
            TerminalKind::EndOfLine,
            TerminalKind::SingleLineComment,
            TerminalKind::MultiLineComment,
        ]) {
            continue;
        }
        // special case for state variables, since the doc-comment is inside of the type node for some reason
        if cursor.node().is_nonterminal_with_kinds(&[
            NonterminalKind::TypeName,
            NonterminalKind::ElementaryType,
            NonterminalKind::IdentifierPath, // Some state variables have an EndOfLine inside the type identifier
        ]) {
            continue;
        }
        if cursor.node().is_terminal_with_kinds(&[
            TerminalKind::SingleLineNatSpecComment,
            TerminalKind::MultiLineNatSpecComment,
        ]) {
            let comment = cursor.node().unparse();
            let comment = comment.trim_start();
            if comment.starts_with("////") || comment.starts_with("/***") {
                // those should not be considered valid doc-comments, they are normal comments
                continue;
            }
        }
        return cursor.text_range().start.into();
    }
    default
}

/// Convert from a slang `TextRange` to this crate's equivalent
#[must_use]
pub fn textrange(value: SlangTextRange) -> TextRange {
    value.start.into()..value.end.into()
}

impl From<SlangTextIndex> for TextIndex {
    fn from(value: SlangTextIndex) -> Self {
        Self {
            utf8: value.utf8,
            line: u32::try_from(value.line).or_panic("slang line number is too large for u32"),
            col_utf32: u32::try_from(value.column)
                .or_panic("slang column number is too large for u32"),
            // col_utf8 and col_utf16 are filled by the completion step
            col_utf8: 0,
            col_utf16: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, ops::Range};

    use similar_asserts::assert_eq;
    use slang_solidity::{cst::Cursor, parser::Parser};

    use crate::{
        interner::INTERNER,
        natspec::{NatSpecItem, NatSpecKind},
        utils::detect_solidity_version,
    };

    use super::*;

    fn parse_file(contents: &str) -> Cursor {
        let solidity_version = detect_solidity_version(contents, PathBuf::new()).unwrap();
        let parser = Parser::create(solidity_version).unwrap();
        let output = parser.parse_file_contents(contents);
        assert!(output.is_valid(), "{:?}", output.errors());
        output.create_tree_cursor()
    }

    macro_rules! impl_find_contract_item {
        ($fn_name:ident, $item_variant:path, $item_type:ty) => {
            fn $fn_name<'a>(name: &str, items: &'a [Definition]) -> &'a $item_type {
                items
                    .iter()
                    .find_map(|d| match d {
                        $item_variant(def) if def.name == INTERNER.get_or_intern(name) => Some(def),
                        _ => None,
                    })
                    .unwrap()
            }
        };
    }
    macro_rules! impl_find_item {
        ($fn_name:ident, $item_variant:path, $item_type:ty) => {
            fn $fn_name<'a>(
                name: &str,
                parent: Option<Parent>,
                items: &'a [Definition],
            ) -> &'a $item_type {
                items
                    .iter()
                    .find_map(|d| match d {
                        $item_variant(def)
                            if def.name == INTERNER.get_or_intern(name) && def.parent == parent =>
                        {
                            Some(def)
                        }
                        _ => None,
                    })
                    .unwrap()
            }
        };
    }

    impl_find_contract_item!(find_contract, Definition::Contract, ContractDefinition);
    impl_find_contract_item!(find_interface, Definition::Interface, InterfaceDefinition);
    impl_find_contract_item!(find_library, Definition::Library, LibraryDefinition);
    impl_find_item!(find_function, Definition::Function, FunctionDefinition);
    impl_find_item!(find_variable, Definition::Variable, VariableDeclaration);
    impl_find_item!(find_modifier, Definition::Modifier, ModifierDefinition);
    impl_find_item!(find_error, Definition::Error, ErrorDefinition);
    impl_find_item!(find_event, Definition::Event, EventDefinition);
    impl_find_item!(find_struct, Definition::Struct, StructDefinition);
    impl_find_item!(find_enum, Definition::Enumeration, EnumDefinition);

    macro_rules! adjust_offset_windows {
        ($byte_index:literal, $lines:literal) => {
            if cfg!(windows) {
                $byte_index + $lines
            } else {
                $byte_index
            }
        };
    }

    /// Make a range with only the utf-8 offsets
    fn utf8_range(range: Range<usize>) -> TextRange {
        TextIndex {
            utf8: range.start,
            ..Default::default()
        }..TextIndex {
            utf8: range.end,
            ..Default::default()
        }
    }

    #[test]
    fn test_parse_contract() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_contract("ParserTest", &items);
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Notice,
                comment: "A contract with correct natspec".to_string(),
                span: utf8_range(
                    adjust_offset_windows!(1398, 50)..adjust_offset_windows!(1437, 50)
                )
            }]
        );
    }

    #[test]
    fn test_parse_interface() {
        let cursor = parse_file(include_str!("../../test-data/InterfaceSample.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_interface("IInterfacedSample", &items);
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Title,
                comment: "The interface".to_string(),
                span: utf8_range(adjust_offset_windows!(62, 3)..adjust_offset_windows!(82, 3))
            }]
        );
    }

    #[test]
    fn test_parse_library() {
        let cursor = parse_file(include_str!("../../test-data/LibrarySample.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_library("StringUtils", &items);
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Title,
                comment: "StringUtils".to_string(),
                span: utf8_range(adjust_offset_windows!(62, 3)..adjust_offset_windows!(80, 3))
            }]
        );
    }

    #[test]
    fn test_parse_external_function() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "viewFunctionNoParams",
            Some(Parent::Contract("ParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Inheritdoc {
                        parent: INTERNER.get_or_intern("IParserTest")
                    },
                    comment: String::new(),
                    span: utf8_range(
                        adjust_offset_windows!(2076, 78)..adjust_offset_windows!(2099, 78)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Dev,
                    comment: "Dev comment for the function".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(2106, 79)..adjust_offset_windows!(2139, 79)
                    )
                }
            ]
        );
    }

    #[test]
    fn test_parse_constant() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_variable(
            "SOME_CONSTANT",
            Some(Parent::Contract("ParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Inheritdoc {
                    parent: INTERNER.get_or_intern("IParserTest")
                },
                comment: String::new(),
                span: utf8_range(
                    adjust_offset_windows!(1543, 55)..adjust_offset_windows!(1566, 55)
                )
            },]
        );
    }

    #[test]
    fn test_parse_variable() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_variable("someVariable", Some(Parent::Contract("ParserTest")), &items);
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Inheritdoc {
                    parent: INTERNER.get_or_intern("IParserTest")
                },
                comment: String::new(),
                span: utf8_range(
                    adjust_offset_windows!(1481, 52)..adjust_offset_windows!(1504, 52)
                )
            },]
        );
    }

    #[test]
    fn test_parse_modifier() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_modifier("someModifier", Some(Parent::Contract("ParserTest")), &items);
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "The description of the modifier".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(1787, 64)..adjust_offset_windows!(1826, 64)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("_param1")
                    },
                    comment: "The only parameter".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(1833, 65)..adjust_offset_windows!(1866, 65)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_modifier_no_param() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_modifier(
            "modifierWithoutParam",
            Some(Parent::Contract("ParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Notice,
                comment: "The description of the modifier".to_string(),
                span: utf8_range(
                    adjust_offset_windows!(1925, 70)..adjust_offset_windows!(1964, 70)
                )
            },]
        );
    }

    #[test]
    fn test_parse_private_function() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function("_viewPrivate", Some(Parent::Contract("ParserTest")), &items);
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Some private stuff".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(2399, 89)..adjust_offset_windows!(2425, 89)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Dev,
                    comment: "Dev comment for the private function".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(2432, 90)..adjust_offset_windows!(2473, 90)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("_paramName")
                    },
                    comment: "The parameter name".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(2480, 91)..adjust_offset_windows!(2516, 91)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Return {
                        name: Some(INTERNER.get_or_intern("_returned"))
                    },
                    comment: "The returned value".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(2523, 92)..adjust_offset_windows!(2559, 92)
                    )
                }
            ]
        );
    }

    #[test]
    fn test_parse_multiline_descriptions() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "_viewMultiline",
            Some(Parent::Contract("ParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Some internal stuff".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(2949, 105)..adjust_offset_windows!(2976, 105)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Separate line".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(2991, 106)..adjust_offset_windows!(3004, 106)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Third one".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(3019, 107)..adjust_offset_windows!(3028, 107)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_multiple_same_tag() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "_viewDuplicateTag",
            Some(Parent::Contract("ParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Some internal stuff".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(3084, 111)..adjust_offset_windows!(3111, 111)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Separate line".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(3118, 112)..adjust_offset_windows!(3139, 112)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_error() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_error(
            "SimpleError",
            Some(Parent::Interface("IParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Notice,
                comment: "Thrown whenever something goes wrong".to_string(),
                span: utf8_range(adjust_offset_windows!(160, 7)..adjust_offset_windows!(204, 7))
            },]
        );
    }

    #[test]
    fn test_parse_event() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_event(
            "SimpleEvent",
            Some(Parent::Interface("IParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Notice,
                comment: "Emitted whenever something happens".to_string(),
                span: utf8_range(adjust_offset_windows!(267, 10)..adjust_offset_windows!(309, 10))
            },]
        );
    }

    #[test]
    fn test_parse_struct() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_struct(
            "SimplestStruct",
            Some(Parent::Interface("IParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "A struct holding 2 variables of type uint256".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(1056, 37)..adjust_offset_windows!(1108, 37)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("a")
                    },
                    comment: "The first variable".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(1115, 38)..adjust_offset_windows!(1143, 38)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("b")
                    },
                    comment: "The second variable".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(1150, 39)..adjust_offset_windows!(1179, 39)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Dev,
                    comment: "This is definitely a struct".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(1186, 40)..adjust_offset_windows!(1218, 40)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_external_function_no_params() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "viewFunctionNoParams",
            Some(Parent::Interface("IParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "View function with no parameters".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(452, 20)..adjust_offset_windows!(492, 20)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Dev,
                    comment: "Natspec for the return value is missing".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(499, 21)..adjust_offset_windows!(543, 21)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Return { name: None },
                    comment: "The returned value".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(550, 22)..adjust_offset_windows!(576, 22)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_external_function_params() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "viewFunctionWithParams",
            Some(Parent::Interface("IParserTest")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "A function with different style of natspec".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(656, 26)..adjust_offset_windows!(706, 26)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("_param1")
                    },
                    comment: "The first parameter".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(712, 27)..adjust_offset_windows!(747, 27)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("_param2")
                    },
                    comment: "The second parameter".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(753, 28)..adjust_offset_windows!(789, 28)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Return { name: None },
                    comment: "The returned value".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(795, 29)..adjust_offset_windows!(821, 29)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_funny_struct() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_struct(
            "SimpleStruct",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(item.natspec, None);
    }

    #[test]
    fn test_parse_funny_variable() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_variable(
            "someVariable",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Inheritdoc {
                        parent: INTERNER.get_or_intern("IParserTest")
                    },
                    comment: String::new(),
                    span: utf8_range(
                        adjust_offset_windows!(3496, 131)..adjust_offset_windows!(3519, 131)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Dev,
                    comment: "Providing context".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(3526, 132)..adjust_offset_windows!(3548, 132)
                    )
                }
            ]
        );
    }

    #[test]
    fn test_parse_funny_constant() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_variable(
            "SOME_CONSTANT",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(item.natspec, None);
    }

    #[test]
    fn test_parse_funny_function_params() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "viewFunctionWithParams",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(item.natspec, None);
    }

    #[test]
    fn test_parse_funny_function_private() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "_viewPrivateMulti",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Some private stuff".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(4137, 161)..adjust_offset_windows!(4165, 161)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("_paramName")
                    },
                    comment: "The parameter name".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(4171, 162)..adjust_offset_windows!(4212, 162)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Return {
                        name: Some(INTERNER.get_or_intern("_returned"))
                    },
                    comment: "The returned value".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(4218, 163)..adjust_offset_windows!(4262, 163)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_funny_function_private_single() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "_viewPrivateSingle",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Some private stuff".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(4453, 173)..adjust_offset_windows!(4481, 173)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Param {
                        name: INTERNER.get_or_intern("_paramName")
                    },
                    comment: "The parameter name".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(4488, 174)..adjust_offset_windows!(4529, 174)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Return {
                        name: Some(INTERNER.get_or_intern("_returned"))
                    },
                    comment: "The returned value".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(4536, 175)..adjust_offset_windows!(4580, 175)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_funny_internal() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "_viewInternal",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(item.natspec, None);
    }

    #[test]
    fn test_parse_funny_linter_fail() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "_viewLinterFail",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "Linter fail".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(5040, 192)..adjust_offset_windows!(5059, 192)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Dev,
                    comment: "What have I done".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(5069, 193)..adjust_offset_windows!(5095, 193)
                    )
                }
            ]
        );
    }

    #[test]
    fn test_parse_funny_empty_return() {
        let cursor = parse_file(include_str!("../../test-data/ParserTest.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_function(
            "functionUnnamedEmptyReturn",
            Some(Parent::Contract("ParserTestFunny")),
            &items,
        );
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![
                NatSpecItem {
                    kind: NatSpecKind::Notice,
                    comment: "fun fact: there are extra spaces after the 1st return".to_string(),
                    span: utf8_range(
                        adjust_offset_windows!(5196, 201)..adjust_offset_windows!(5249, 201)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Return { name: None },
                    comment: String::new(),
                    span: utf8_range(
                        adjust_offset_windows!(5256, 202)..adjust_offset_windows!(5270, 202)
                    )
                },
                NatSpecItem {
                    kind: NatSpecKind::Return { name: None },
                    comment: String::new(),
                    span: utf8_range(
                        adjust_offset_windows!(5277, 203)..adjust_offset_windows!(5284, 203)
                    )
                },
            ]
        );
    }

    #[test]
    fn test_parse_solidity_latest() {
        let contents = include_str!("../../test-data/LatestVersion.sol");
        let solidity_version = detect_solidity_version(contents, PathBuf::new()).unwrap();
        let parser = Parser::create(solidity_version).unwrap();
        let output = parser.parse_file_contents(contents);
        assert!(output.is_valid(), "{:?}", output.errors());
    }

    #[test]
    fn test_parse_solidity_unsupported() {
        let mut parser = SlangParser::builder().skip_version_detection(true).build();
        let file = File::open("test-data/UnsupportedVersion.sol").unwrap();
        let output = parser.parse_document(file, None::<PathBuf>, false);
        assert!(output.is_ok(), "{output:?}");
    }

    #[test]
    fn test_parse_unicode() {
        let cursor = parse_file(include_str!("../../test-data/UnicodeSample.sol"));
        let items = SlangParser::find_items(cursor);
        let item = find_enum("TestEnum", Some(Parent::Contract("UnicodeSample")), &items);
        assert_eq!(
            item.natspec.as_ref().unwrap().items,
            vec![NatSpecItem {
                kind: NatSpecKind::Notice,
                comment: "An enum 👨🏾‍👩🏾‍👧🏾".to_string(),
                span: utf8_range(adjust_offset_windows!(234, 12)..adjust_offset_windows!(280, 12)),
            }]
        );
    }
}
