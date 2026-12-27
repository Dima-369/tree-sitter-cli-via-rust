use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::io::Write;
use std::process::exit;
use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator, Tree};
use tree_sitter_language::LanguageFn;
use tree_sitter_md::{INLINE_LANGUAGE, LANGUAGE};

pub struct QueryHighlight {
    pub capture: String,
    pub start_byte: usize,
    pub end_byte: usize,
}

pub static LANGUAGES: [&str; 23] = [
    "kotlin",
    "php",
    "bash",
    "json",
    "dockerfile",
    "python",
    "java",
    "rust",
    "lua",
    "toml",
    "groovy",
    "css",
    "html",
    "javascript",
    "typescript",
    "tsx",
    "markdown",
    "markdown-inline",
    "typst",
    "fish",
    "yaml",
    "just",
    "svelte",
];

pub enum Language {
    Kotlin,
    Php,
    Bash,
    Json,
    Dockerfile,
    Python,
    Java,
    Rust,
    Lua,
    Toml,
    Groovy,
    Css,
    Html,
    Javascript,
    Typescript,
    Tsx,
    Markdown,
    MarkdownInline,
    Typst,
    Fish,
    Yaml,
    Just,
    Svelte,
}

pub fn map_language_to_enum(language: &str) -> Language {
    match language {
        "kotlin" => Language::Kotlin,
        "php" => Language::Php,
        "bash" => Language::Bash,
        "json" => Language::Json,
        "dockerfile" => Language::Dockerfile,
        "python" => Language::Python,
        "java" => Language::Java,
        "rust" => Language::Rust,
        "lua" => Language::Lua,
        "toml" => Language::Toml,
        "groovy" => Language::Groovy,
        "css" => Language::Css,
        "html" => Language::Html,
        "javascript" => Language::Javascript,
        "typescript" => Language::Typescript,
        "tsx" => Language::Tsx,
        "markdown" => Language::Markdown,
        "markdown-inline" => Language::MarkdownInline,
        "typst" => Language::Typst,
        "fish" => Language::Fish,
        "yaml" => Language::Yaml,
        "just" => Language::Just,
        "svelte" => Language::Svelte,
        _ => panic!("Unsupported language: {}", language),
    }
}

pub fn set_parser_language(language: &str, parser: &mut Parser, language_enum: Language) {
    match language_enum {
        Language::Kotlin => parser.set_language(&tree_sitter_kotlin::LANGUAGE.into()),
        Language::Php => parser.set_language(&tree_sitter_php::LANGUAGE_PHP.into()),
        Language::Bash => parser.set_language(&tree_sitter_bash::LANGUAGE.into()),
        Language::Json => parser.set_language(&tree_sitter_json::LANGUAGE.into()),
        Language::Dockerfile => parser.set_language(&tree_sitter_dockerfile::language()),
        Language::Python => parser.set_language(&tree_sitter_python::LANGUAGE.into()),
        Language::Java => parser.set_language(&tree_sitter_java::LANGUAGE.into()),
        Language::Rust => parser.set_language(&tree_sitter_rust::LANGUAGE.into()),
        Language::Lua => parser.set_language(&tree_sitter_lua::LANGUAGE.into()),
        Language::Fish => parser.set_language(&tree_sitter_fish::language()),
        Language::Yaml => parser.set_language(&tree_sitter_yaml::LANGUAGE.into()),
        Language::Just => parser.set_language(&tree_sitter_just::LANGUAGE.into()),
        Language::Svelte => parser.set_language(&tree_sitter_svelte_ng::LANGUAGE.into()),
        Language::Toml => parser.set_language(&tree_sitter_toml::LANGUAGE.into()),
        Language::Groovy => parser.set_language(&tree_sitter_groovy::LANGUAGE.into()),
        Language::Css => parser.set_language(&tree_sitter_css::LANGUAGE.into()),
        Language::Html => parser.set_language(&tree_sitter_html::LANGUAGE.into()),
        Language::Javascript => parser.set_language(&tree_sitter_javascript::LANGUAGE.into()),
        Language::Typescript => {
            parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
        }
        Language::Tsx => parser.set_language(&tree_sitter_typescript::LANGUAGE_TSX.into()),
        Language::Markdown => parser.set_language(&LANGUAGE.into()),
        Language::MarkdownInline => parser.set_language(&INLINE_LANGUAGE.into()),
        Language::Typst => {
            // The typst grammar crate still uses the old tree-sitter 0.20 bindings, so link the
            // raw C symbol and wrap it in the modern LanguageFn/Language types.
            let language_fn = unsafe { LanguageFn::from_raw(tree_sitter_typst) };
            parser.set_language(&tree_sitter::Language::from(language_fn))
        }
    }
    .unwrap_or_else(|_| panic!("Error loading {} grammar", language))
}

pub fn process_query<W>(parser: &Parser, highlights: &str, tree: &Tree, code: &str, writer: &mut W)
where
    W: Write,
{
    let mut query_cursor = QueryCursor::new();
    let mut query_cache = HashMap::new();
    match query_highlights(
        parser,
        highlights,
        tree,
        code,
        &mut query_cursor,
        &mut query_cache,
    ) {
        Ok(query_highlights) => {
            for highlight in query_highlights {
                writeln!(
                    writer,
                    "{} {} {}",
                    highlight.capture, highlight.start_byte, highlight.end_byte
                )
                .expect("write should succeed");
            }
        }
        Err(error) => {
            eprintln!("{}", error);
            exit(1);
        }
    }
}

pub fn query_highlights(
    parser: &Parser,
    highlights: &str,
    tree: &Tree,
    code: &str,
    query_cursor: &mut QueryCursor,
    query_cache: &mut HashMap<String, Query>,
) -> Result<Vec<QueryHighlight>, String> {
    let parser_language = parser.language().unwrap();
    let query = match query_cache.entry(highlights.to_string()) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => {
            let q = Query::new(&parser_language, highlights)
                .map_err(|e| format!("Failed to create query for passed highlights: {e}"))?;
            entry.insert(q)
        }
    };
    let mut matches = query_cursor.matches(query, tree.root_node(), code.as_bytes());
    let mut query_highlights = Vec::new();
    while let Some(m) = matches.next() {
        for capture in m.captures {
            let node = capture.node;
            let capture_name = query.capture_names()[capture.index as usize];
            query_highlights.push(QueryHighlight {
                capture: capture_name.to_string(),
                start_byte: node.byte_range().start,
                end_byte: node.byte_range().end,
            });
        }
    }
    Ok(query_highlights)
}

// Referencing the crate is required for cargo to link its build-script-compiled C parser
// (libparser.a), because no Rust symbol from the crate is used directly.
const _TYPST_PARSER_LINK: &str = tree_sitter_typst::NODE_TYPES;

extern "C" {
    // Compiled by the tree-sitter-typst crate's build script; the crate's own Rust bindings
    // return the old tree-sitter 0.20 Language type, which cannot be passed to the
    // tree-sitter 0.25 runtime used here.
    fn tree_sitter_typst() -> *const ();
}

#[cfg(test)]
mod tests {
    use crate::{get_command, handle_args};

    pub fn run_test_with_highlights<S: AsRef<str>>(
        code: S,
        language: S,
        highlights_query: &str,
        expected_output: &str,
    ) {
        let mut output = Vec::new();
        let args = get_command().get_matches_from(vec![
            "main",
            "--code",
            code.as_ref(),
            "--language",
            language.as_ref(),
            "--highlights",
            highlights_query,
        ]);
        handle_args(args, &mut output);
        let output = String::from_utf8(output).expect("Output array should be UTF-8");
        assert_eq!(expected_output, output);
    }

    #[test]
    fn test_kotlin() {
        run_test_with_highlights(
            "val test = 1",
            "kotlin",
            tree_sitter_kotlin::HIGHLIGHTS_QUERY,
            r#"keyword 0 3
void 4 8
operator 9 10
number 11 12
"#,
        )
    }

    #[test]
    fn test_php() {
        run_test_with_highlights(
            "<?php $test = 1;",
            "php",
            tree_sitter_php::HIGHLIGHTS_QUERY,
            r#"tag 0 5
variable 6 11
operator 6 7
number 14 15
"#,
        );
    }

    #[test]
    fn test_bash() {
        run_test_with_highlights(
            "echo 'hi'",
            "bash",
            tree_sitter_bash::HIGHLIGHT_QUERY,
            r#"function 0 4
string 5 9
"#,
        )
    }

    #[test]
    fn test_fish() {
        run_test_with_highlights(
            "echo 'hi'",
            "fish",
            tree_sitter_fish::HIGHLIGHTS_QUERY,
            r#"function 0 4
string 5 9
"#,
        )
    }

    #[test]
    fn test_yaml() {
        run_test_with_highlights(
            "key: true # c",
            "yaml",
            tree_sitter_yaml::HIGHLIGHTS_QUERY,
            r#"property 0 3
string 0 3
punctuation.delimiter 3 4
boolean 5 9
comment 10 13
"#,
        )
    }

    #[test]
    fn test_just() {
        run_test_with_highlights(
            "build name=\"a\": clean\n    echo {{name}}\n",
            "just",
            // the file which Kotlin Emacs reads
            include_str!("../tree-sitter-grammars/tree-sitter-just/queries/just/highlights.scm"),
            r#"function 0 5
variable.parameter 6 10
operator 10 11
string 11 14
operator 14 15
function.call 16 21
punctuation.bracket 31 33
variable 33 37
punctuation.bracket 37 39
"#,
        )
    }

    #[test]
    fn test_svelte() {
        // the files which Kotlin Emacs reads, those of Svelte inherit the ones of HTML
        let highlights = concat!(
            include_str!("../tree-sitter-grammars/tree-sitter-html/queries/highlights.scm"),
            "\n",
            include_str!("../tree-sitter-grammars/tree-sitter-svelte/queries/highlights.scm"),
            "\n(svelte_raw_text) @expression\n"
        );
        run_test_with_highlights(
            "{#if a}<b>{c}</b>{/if}",
            "svelte",
            highlights,
            r#"punctuation.bracket 0 1
tag.delimiter 1 2
keyword.conditional 2 4
expression 5 6
punctuation.bracket 6 7
punctuation.bracket 7 8
tag 8 9
punctuation.bracket 9 10
punctuation.bracket 10 11
expression 11 12
punctuation.bracket 12 13
punctuation.bracket 13 15
tag 15 16
punctuation.bracket 16 17
punctuation.bracket 17 18
tag.delimiter 18 19
keyword.conditional 19 21
punctuation.bracket 21 22
"#,
        )
    }

    #[test]
    fn test_json() {
        run_test_with_highlights(
            "{\"test\": 1}",
            "json",
            tree_sitter_json::HIGHLIGHTS_QUERY,
            r#"string.special.key 1 7
string 1 7
number 9 10
"#,
        )
    }

    #[test]
    fn test_dockerfile() {
        run_test_with_highlights(
            "FROM apache:latest",
            "dockerfile",
            tree_sitter_dockerfile::HIGHLIGHTS_QUERY,
            r#"keyword 0 4
operator 11 12
"#,
        )
    }

    #[test]
    fn test_python() {
        run_test_with_highlights(
            "test = 1",
            "python",
            tree_sitter_python::HIGHLIGHTS_QUERY,
            r#"variable 0 4
operator 5 6
number 7 8
"#,
        )
    }

    #[test]
    fn test_java() {
        run_test_with_highlights(
            "package test",
            "java",
            tree_sitter_java::HIGHLIGHTS_QUERY,
            r#"keyword 0 7
variable 8 12
"#,
        )
    }

    #[test]
    fn test_rust() {
        run_test_with_highlights(
            "static TEST: i32 = 1;",
            "rust",
            tree_sitter_rust::HIGHLIGHTS_QUERY,
            r#"keyword 0 6
constructor 7 11
punctuation.delimiter 11 12
type.builtin 13 16
constant.builtin 19 20
punctuation.delimiter 20 21
"#,
        )
    }

    #[test]
    fn test_lua() {
        run_test_with_highlights(
            "test = 1",
            "lua",
            tree_sitter_lua::HIGHLIGHTS_QUERY,
            r#"variable 0 4
operator 5 6
number 7 8
"#,
        )
    }

    #[test]
    fn test_toml() {
        run_test_with_highlights(
            "[package]",
            "toml",
            tree_sitter_toml::HIGHLIGHT_QUERY,
            r#"punctuation.bracket 0 1
property 1 8
punctuation.bracket 8 9
"#,
        )
    }

    /// It returns "string 11 17", because the 😄 emoji is 4 bytes, the " character are in the string twice,
    /// so 17 - 11 = 6 bytes for the string in total. This is important for compatibility with Kotlin Emacs.
    #[test]
    fn test_emojis() {
        run_test_with_highlights(
            "val test = \"😄\"\nval test = \"😄\"",
            "kotlin",
            tree_sitter_kotlin::HIGHLIGHTS_QUERY,
            r#"keyword 0 3
void 4 8
operator 9 10
string 11 17
keyword 18 21
void 22 26
operator 27 28
string 29 35
"#,
        )
    }

    /// Parity checks to Kotlin with the result: It is the same in Kotlin.
    #[test]
    fn test_string_byte_count() {
        assert_eq!("val test =\"😄😄😄\"".len(), 24);
        assert_eq!("val".len(), 3);
        assert_eq!("😄".len(), 4);
    }

    #[test]
    fn test_groovy() {
        run_test_with_highlights(
            "apply plugin: 'java'",
            "groovy",
            tree_sitter_groovy::HIGHLIGHTS_QUERY,
            r#"variable 0 5
variable 6 12
string 14 20
"#,
        )
    }

    #[test]
    fn test_css() {
        run_test_with_highlights(
            ".test { color: red; }",
            "css",
            tree_sitter_css::HIGHLIGHTS_QUERY,
            r#"property 1 5
property 8 13
punctuation.delimiter 13 14
"#,
        )
    }

    #[test]
    fn test_html() {
        run_test_with_highlights(
            "<!DOCTYPE html><p>hi</p>",
            "html",
            tree_sitter_html::HIGHLIGHTS_QUERY,
            r#"constant 0 15
punctuation.bracket 14 15
punctuation.bracket 15 16
tag 16 17
punctuation.bracket 17 18
punctuation.bracket 20 22
tag 22 23
punctuation.bracket 23 24
"#,
        )
    }

    #[test]
    fn test_javascript() {
        run_test_with_highlights(
            "const test = 1;",
            "javascript",
            tree_sitter_javascript::HIGHLIGHT_QUERY,
            r#"keyword 0 5
variable 6 10
operator 11 12
number 13 14
punctuation.delimiter 14 15
"#,
        )
    }

    #[test]
    fn test_markdown() {
        // Test a simple ATX heading
        run_test_with_highlights(
            "# Heading",
            "markdown",
            tree_sitter_md::HIGHLIGHT_QUERY_BLOCK,
            // The "#" marker is captured as punctuation.special
            "punctuation.special 0 1\ntext.title 2 9\n",
        )
    }

    #[test]
    fn test_markdown_inline() {
        // Bold, italic, and inline code are produced by the inline grammar.
        run_test_with_highlights(
            "**bold** *italic* `code`",
            "markdown-inline",
            tree_sitter_md::HIGHLIGHT_QUERY_INLINE,
            r#"text.strong 0 8
punctuation.delimiter 0 1
punctuation.delimiter 1 2
punctuation.delimiter 6 7
punctuation.delimiter 7 8
text.emphasis 9 17
punctuation.delimiter 9 10
punctuation.delimiter 16 17
text.literal 18 24
punctuation.delimiter 18 19
punctuation.delimiter 23 24
"#,
        )
    }
}
