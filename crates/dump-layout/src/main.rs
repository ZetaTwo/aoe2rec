//! Prints the structs and enums of Rust layout files as plain text, one field per line.
//!
//! Reads genie's layouts (genie-rec's `de/command/generated.rs`, genie-save's
//! `generated/world.rs`) as well as this repo's (`crates/aoe2rec/src/commands.rs`, the files
//! of `crates/aoe2rec/src/world/`). Dumping two genie versions and diffing the dumps shows
//! what a new build changed; dumping genie and ours shows where they differ.
//!
//! Kept: binrw attributes (`br`, `bw`, `brw`, without `little`), field offsets (genie's
//! command docs start with `` `+0x04` ``) and the `const`s of a type's inherent `impl`
//! (genie's `BYTE`, `FIXED`), and notes on where this repo deliberately differs from genie:
//! a doc paragraph starting `aoe2rec:` on an item, field or variant, printed as a trailing
//! `// aoe2rec: ...`, so a diff against genie shows the reason next to each intended
//! difference. Left out: other docs, derives, serde and lint attributes.
//! Tokens are printed in one normalized style, so source formatting never shows in a diff.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use serde::Serialize;
use syn::{Attribute, Expr, Fields, ImplItem, Item, Lit, Meta, Type};

/// Print the structs and enums of Rust layout files as text (or JSON).
#[derive(Parser)]
struct Args {
    /// Order items by name, to compare files whose items are in a different order (genie's
    /// single `world.rs` and our modules).
    #[arg(long)]
    sort: bool,
    /// Print the items as JSON instead (for scripts).
    #[arg(long)]
    json: bool,
    /// Rust files, or directories whose `.rs` files are read in name order.
    #[arg(required = true)]
    paths: Vec<PathBuf>,
}

/// A struct or an enum.
#[derive(Serialize)]
struct Layout {
    kind: &'static str,
    name: String,
    attrs: Vec<String>,
    /// The `aoe2rec:` note of the item's docs.
    note: Option<String>,
    consts: BTreeMap<String, String>,
    /// The fields of a struct, the variants of an enum.
    fields: Vec<Field>,
}

/// A struct field or an enum variant.
#[derive(Serialize)]
struct Field {
    name: String,
    /// The field's type; a variant's payload (`A, B` or `{ a: A }`), empty for a unit variant.
    #[serde(rename = "type")]
    ty: String,
    /// A variant's discriminant.
    value: Option<String>,
    attrs: Vec<String>,
    /// The offset in genie's command docs, `0x04` (`0x18..` for a tail).
    offset: Option<String>,
    /// The `aoe2rec:` note of the field's docs.
    note: Option<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let mut layouts = Vec::new();
    for path in &args.paths {
        let files = match rust_files(path) {
            Ok(files) => files,
            Err(err) => {
                eprintln!("{}: {err}", path.display());
                return ExitCode::FAILURE;
            }
        };
        for file in files {
            let parsed = std::fs::read_to_string(&file)
                .map_err(|err| err.to_string())
                .and_then(|source| syn::parse_file(&source).map_err(|err| err.to_string()));
            match parsed {
                Ok(parsed) => layouts.extend(file_layouts(&parsed)),
                Err(err) => {
                    eprintln!("{}: {err}", file.display());
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    if args.sort {
        layouts.sort_by(|a, b| a.name.cmp(&b.name));
    }
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&layouts).expect("layouts serialize")
        );
    } else {
        let dumps: Vec<String> = layouts.iter().map(dump).collect();
        println!("{}", dumps.join("\n\n"));
    }
    ExitCode::SUCCESS
}

fn rust_files(path: &Path) -> std::io::Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(path)? {
        let file = entry?.path();
        if file.extension().is_some_and(|ext| ext == "rs") {
            files.push(file);
        }
    }
    files.sort();
    Ok(files)
}

fn file_layouts(file: &syn::File) -> Vec<Layout> {
    let mut layouts = Vec::new();
    for item in &file.items {
        match item {
            Item::Struct(item) => layouts.push(Layout {
                kind: "struct",
                name: type_name(&item.ident, &item.generics),
                attrs: binrw_attrs(&item.attrs),
                note: note(&item.attrs),
                consts: BTreeMap::new(),
                fields: item
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, field)| Field {
                        name: field
                            .ident
                            .as_ref()
                            .map_or_else(|| i.to_string(), ToString::to_string),
                        ty: print_type(&field.ty),
                        value: None,
                        attrs: binrw_attrs(&field.attrs),
                        offset: offset(&field.attrs),
                        note: note(&field.attrs),
                    })
                    .collect(),
            }),
            Item::Enum(item) => layouts.push(Layout {
                kind: "enum",
                name: type_name(&item.ident, &item.generics),
                attrs: binrw_attrs(&item.attrs),
                note: note(&item.attrs),
                consts: BTreeMap::new(),
                fields: item
                    .variants
                    .iter()
                    .map(|variant| {
                        let mut attrs = binrw_attrs(&variant.attrs);
                        attrs.extend(
                            variant
                                .fields
                                .iter()
                                .flat_map(|field| binrw_attrs(&field.attrs)),
                        );
                        let types = variant.fields.iter().map(|field| match &field.ident {
                            Some(name) => format!("{name}: {}", print_type(&field.ty)),
                            None => print_type(&field.ty),
                        });
                        let types = types.collect::<Vec<_>>().join(", ");
                        Field {
                            name: variant.ident.to_string(),
                            ty: match variant.fields {
                                Fields::Named(_) => format!("{{ {types} }}"),
                                _ => types,
                            },
                            value: variant
                                .discriminant
                                .as_ref()
                                .map(|(_, expr)| print_tokens(expr.to_token_stream(), false)),
                            attrs,
                            offset: offset(&variant.attrs),
                            note: note(&variant.attrs),
                        }
                    })
                    .collect(),
            }),
            Item::Impl(item) if item.trait_.is_none() => {
                let Type::Path(self_ty) = &*item.self_ty else {
                    continue;
                };
                let Some(name) = self_ty.path.segments.last().map(|s| s.ident.to_string()) else {
                    continue;
                };
                // The type is defined earlier in the same file in all the inputs.
                let Some(layout) = layouts
                    .iter_mut()
                    .rev()
                    .find(|l| base_name(&l.name) == name)
                else {
                    continue;
                };
                for impl_item in &item.items {
                    if let ImplItem::Const(c) = impl_item {
                        layout.consts.insert(
                            c.ident.to_string(),
                            print_tokens(c.expr.to_token_stream(), false),
                        );
                    }
                }
            }
            _ => {}
        }
    }
    layouts
}

fn type_name(ident: &syn::Ident, generics: &syn::Generics) -> String {
    if generics.params.is_empty() {
        ident.to_string()
    } else {
        format!("{ident}{}", print_tokens(generics.to_token_stream(), true))
    }
}

fn base_name(name: &str) -> &str {
    name.split('<').next().unwrap_or(name)
}

/// The `br`/`bw`/`brw` attributes as `br(...)`, without `little`.
fn binrw_attrs(attrs: &[Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter_map(|attr| {
            let Meta::List(list) = &attr.meta else {
                return None;
            };
            let path = list.path.get_ident()?.to_string();
            if !matches!(path.as_str(), "br" | "bw" | "brw") {
                return None;
            }
            let inner = print_tokens(list.tokens.clone(), false);
            let inner = match inner.strip_prefix("little") {
                Some("") => return None,
                Some(rest) => rest.strip_prefix(", ").unwrap_or(rest).to_string(),
                None => inner,
            };
            Some(format!("{path}({inner})"))
        })
        .collect()
}

/// The lines of the doc comments, in order.
fn doc_lines(attrs: &[Attribute]) -> impl Iterator<Item = String> + '_ {
    attrs.iter().filter_map(|attr| {
        let Meta::NameValue(doc) = &attr.meta else {
            return None;
        };
        if !doc.path.is_ident("doc") {
            return None;
        }
        let Expr::Lit(lit) = &doc.value else {
            return None;
        };
        let Lit::Str(text) = &lit.lit else {
            return None;
        };
        Some(text.value().trim().to_string())
    })
}

/// The `` `+0x04` `` offset a genie command doc starts with.
fn offset(attrs: &[Attribute]) -> Option<String> {
    doc_lines(attrs).find_map(|line| {
        let rest = line.strip_prefix("`+")?;
        Some(rest[..rest.find('`')?].to_string())
    })
}

/// The doc paragraph starting `aoe2rec:`, joined into one line.
fn note(attrs: &[Attribute]) -> Option<String> {
    let mut lines = doc_lines(attrs).skip_while(|line| !line.starts_with("aoe2rec:"));
    let first = lines.next()?;
    let rest = lines.take_while(|line| !line.is_empty());
    Some(
        std::iter::once(first)
            .chain(rest)
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn print_type(ty: &Type) -> String {
    print_tokens(ty.to_token_stream(), true)
}

/// Tokens in one style: spaces between tokens except inside joint punctuation, after an
/// opening and before a closing delimiter, around `.` and `::`, before `,` `;` `:` `?`, after
/// a prefix operator (`!x`, `-1`, `&x`, `*x`), inside closure pipes (`|a, b|`), and between a
/// name and its `(...)`/`[...]`. With `generics`, and inside a turbofish (`::<...>`), `<` and
/// `>` are brackets rather than comparisons.
fn print_tokens(stream: TokenStream, generics: bool) -> String {
    let mut out = String::new();
    write_tokens(&mut out, stream, generics);
    out
}

fn punct(tree: Option<&TokenTree>) -> Option<(char, Spacing)> {
    match tree {
        Some(TokenTree::Punct(p)) => Some((p.as_char(), p.spacing())),
        _ => None,
    }
}

/// Whether token `i` is a prefix operator: it follows nothing or punctuation, except as the
/// second half of a doubled operator (the second `&` of `&&`).
fn is_prefix(tokens: &[TokenTree], i: usize) -> bool {
    let Some((c, _)) = punct(tokens.get(i)) else {
        return false;
    };
    if !matches!(c, '-' | '!' | '&' | '*') {
        return false;
    }
    match i.checked_sub(1).map(|j| &tokens[j]) {
        None => true,
        Some(prev) => match punct(Some(prev)) {
            Some((p, Spacing::Joint)) => p != c,
            Some(_) => true,
            None => false,
        },
    }
}

fn write_tokens(out: &mut String, stream: TokenStream, generics: bool) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut in_params = false;
    let mut turbofish = 0;
    for (i, tree) in tokens.iter().enumerate() {
        let this = punct(Some(tree));
        let prev = i.checked_sub(1).map(|j| &tokens[j]);
        // A closure's `|`: not half of `||`.
        let pipe = this.is_some_and(|(c, spacing)| {
            c == '|'
                && !(spacing == Spacing::Joint
                    && punct(tokens.get(i + 1)).is_some_and(|n| n.0 == '|'))
                && !punct(prev).is_some_and(|p| p.0 == '|' && p.1 == Spacing::Joint)
        });
        if this.is_some_and(|p| p.0 == '<') && (turbofish > 0 || out.ends_with("::")) {
            turbofish += 1;
        }
        let generics = generics || turbofish > 0;
        if let Some(prev) = prev {
            let after_open_pipe = in_params && i >= 1 && is_open_pipe(&tokens, i - 1);
            let closing_pipe = pipe && in_params;
            let space = !after_open_pipe
                && !closing_pipe
                && !is_prefix(&tokens, i - 1)
                && needs_space(prev, tree, out, generics);
            if space {
                out.push(' ');
            }
        }
        if this.is_some_and(|p| p.0 == '>') && turbofish > 0 {
            turbofish -= 1;
        }
        if pipe {
            in_params = !in_params;
        }
        match tree {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{ ", " }"),
                    Delimiter::None => ("", ""),
                };
                out.push_str(open);
                write_tokens(out, group.stream(), generics);
                out.push_str(close);
            }
            other => out.push_str(&other.to_string()),
        }
    }
}

/// Whether token `i` is a `|` opening closure parameters (counting pipes from the start).
fn is_open_pipe(tokens: &[TokenTree], i: usize) -> bool {
    let mut open = false;
    for (j, tree) in tokens.iter().enumerate().take(i + 1) {
        let Some(('|', spacing)) = punct(Some(tree)) else {
            continue;
        };
        let double_first =
            spacing == Spacing::Joint && punct(tokens.get(j + 1)).is_some_and(|n| n.0 == '|');
        let double_second =
            j > 0 && punct(tokens.get(j - 1)).is_some_and(|p| p.0 == '|' && p.1 == Spacing::Joint);
        if double_first || double_second {
            continue;
        }
        open = !open;
        if j == i {
            return open;
        }
    }
    false
}

fn needs_space(prev: &TokenTree, next: &TokenTree, out: &str, generics: bool) -> bool {
    if let TokenTree::Punct(p) = prev {
        if p.spacing() == Spacing::Joint {
            return false;
        }
        match p.as_char() {
            '.' => return false,
            ':' if out.ends_with("::") => return false,
            '<' if generics => return false,
            _ => {}
        }
    }
    match next {
        TokenTree::Punct(p) => match p.as_char() {
            ',' | ';' | ':' | '.' | '?' => false,
            '<' | '>' if generics => false,
            // `name!(...)` is a macro; a joint `!` is `!=`.
            '!' => p.spacing() == Spacing::Joint || !matches!(prev, TokenTree::Ident(_)),
            _ => true,
        },
        TokenTree::Group(group)
            if matches!(
                group.delimiter(),
                Delimiter::Parenthesis | Delimiter::Bracket
            ) =>
        {
            !matches!(prev, TokenTree::Ident(_) | TokenTree::Group(_))
                && !matches!(prev, TokenTree::Punct(p) if p.as_char() == '>')
        }
        _ => true,
    }
}

fn dump(layout: &Layout) -> String {
    let mut head = format!("{} {}", layout.kind, layout.name);
    for (name, value) in &layout.consts {
        head += &format!("  {name}={value}");
    }
    for attr in &layout.attrs {
        head += &format!("  {attr}");
    }
    if let Some(note) = &layout.note {
        head += &format!("  // {note}");
    }
    let width = layout
        .fields
        .iter()
        .filter_map(|f| f.offset.as_ref().map(String::len))
        .max();
    let mut lines = vec![head];
    for field in &layout.fields {
        let mut line = String::from("    ");
        if let Some(width) = width {
            line += &format!("{:width$} ", field.offset.as_deref().unwrap_or(""));
        }
        line += &field.name;
        if !field.ty.is_empty() {
            line += &format!(": {}", field.ty);
        }
        if let Some(value) = &field.value {
            line += &format!(" = {value}");
        }
        for attr in &field.attrs {
            line += &format!("  {attr}");
        }
        if let Some(note) = &field.note {
            line += &format!("  // {note}");
        }
        lines.push(line.trim_end().to_string());
    }
    lines.join("\n")
}
