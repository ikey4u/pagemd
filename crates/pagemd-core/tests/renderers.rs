use pagemd_core::{
    parser, FootnoteDisplay, FootnoteRegistry, HtmlRenderContext, HtmlRenderer,
    Renderer,
};
use syntect::{highlighting::ThemeSet, parsing::SyntaxSet};

#[test]
fn complete_html_renderer_consumes_shared_parser_results() {
    let source = "# PageMD\n\n前**「重点」**后。\n\n```rust\nlet n = 1;\n```\n";
    let document = parser::parse(source, &parser::ParseOptions::gfm()).unwrap();
    let registry = FootnoteRegistry::from_markdown(document.source());
    let syntax = SyntaxSet::load_defaults_newlines();
    let themes = ThemeSet::load_defaults();
    let mut extracted = vec![];
    let section = HtmlRenderer
        .render(
            &document,
            HtmlRenderContext {
                base_dir: std::path::Path::new("."),
                math_font_size: 16.,
                font_dir: "",
                ss: &syntax,
                ts: &themes,
                footnotes: &registry,
                depth: 0,
                client_mermaid: false,
                footnote_display: FootnoteDisplay::default(),
                smart_punctuation: false,
                writing: Default::default(),
                extracted_footnotes: &mut extracted,
            },
        )
        .unwrap();
    assert_eq!(section.title, "PageMD");
    assert!(section.html.contains("<strong>「重点」</strong>"));
    assert!(section.html.contains("language-rust"));
    assert_eq!(document.source(), source);
}

#[cfg(feature = "gpui")]
#[test]
fn built_in_backends_share_the_renderer_contract() {
    fn implements_renderer<R: Renderer>() {}
    implements_renderer::<HtmlRenderer>();
    implements_renderer::<pagemd_core::gpui::GpuiRenderer>();
}

#[test]
fn complete_html_renderer_displays_frontmatter_without_consuming_body() {
    let syntax = SyntaxSet::load_defaults_newlines();
    let themes = ThemeSet::load_defaults();
    for (metadata, language) in [
        ("---\nname: reviewdoc\ndescription: 中文\n---\n", "yaml"),
        ("+++\nname = 'reviewdoc'\n+++\n", "toml"),
        ("{\"name\":\"reviewdoc\",\"enabled\":true}\n", "json"),
    ] {
        let source = format!("{metadata}# Body\n\nVisible.");
        let source =
            parser::extensions::preprocess_markdown_extensions(&source);
        let document =
            parser::parse(&source, &parser::ParseOptions::gfm()).unwrap();
        let registry = FootnoteRegistry::from_markdown(document.source());
        let mut extracted = vec![];
        let section = HtmlRenderer
            .render(
                &document,
                HtmlRenderContext {
                    base_dir: std::path::Path::new("."),
                    math_font_size: 16.,
                    font_dir: "",
                    ss: &syntax,
                    ts: &themes,
                    footnotes: &registry,
                    depth: 0,
                    client_mermaid: false,
                    footnote_display: FootnoteDisplay::default(),
                    smart_punctuation: false,
                    writing: Default::default(),
                    extracted_footnotes: &mut extracted,
                },
            )
            .unwrap();
        assert_eq!(section.title, "Body");
        assert!(section.html.contains("reviewdoc"));
        assert!(section.html.contains("pagemd-metadata"), "{language}");
        assert!(!section.html.contains("<pre"));
        assert!(section.html.contains("Visible."));
    }
}

#[test]
fn smart_punctuation_is_an_opt_in_render_option() {
    let source =
        "> [!NOTE]\n> A \"note\" -- here...\n\n\"Quoted\" text, `\"code\"`.\n";
    let plain = pagemd_core::render_to_html(
        source,
        &pagemd_core::RenderOptions::default(),
    )
    .unwrap();
    assert!(
        plain.contains("&quot;Quoted&quot;") || plain.contains("\"Quoted\""),
        "unchanged by default"
    );
    let smart = pagemd_core::render_to_html(
        source,
        &pagemd_core::RenderOptions {
            smart_punctuation: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(smart.contains("\u{201c}Quoted\u{201d}"), "prose");
    assert!(
        smart.contains("\u{201c}note\u{201d} \u{2013} here\u{2026}"),
        "callouts too"
    );
    assert!(
        smart.contains("&quot;code&quot;") || smart.contains("\"code\""),
        "code keeps its text"
    );
}

#[test]
fn html_renderer_renders_dollar_double_dollar_and_latex_bracket_math() {
    let source = concat!(
        "Inline: $\\sum_{i=1}^{n}i(n-i+1)=\\frac{n(n+1)(n+2)}{6}=\\Theta(n^3)$\n\n",
        "Bracket display: \\[ \\sum_{i=1}^{n}i(n-i+1)=\\frac{n(n+1)(n+2)}{6}=\\Theta(n^3). \\]\n\n",
        "Same-line double dollar: $$\\sum_{i=1}^{n} i(n - i + 1) = \\Theta(n^3)$$\n\n",
        "Escaped thin space and CJK: 总时间是 $O\\!\\big(n^2 \\cdot \\min(n, A)\\big)$，空间是 $O\\!\\big(\\min(n, A)\\big)$。\n\n",
        "Paren inline: \\(\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}\\)\n\n",
        "Code span: `\\[x\\]` and `\\(y\\)`.\n",
    );
    let html = pagemd_core::render_to_html(
        source,
        &pagemd_core::RenderOptions::default(),
    )
    .expect("render math markdown");
    assert!(!html.contains("class=\"math-error\""), "unexpected math-error in: {html}");
    assert_eq!(html.matches("class=\"math-inline\"").count(), 4, "html: {html}");
    assert_eq!(html.matches("class=\"math-display\"").count(), 2, "html: {html}");
    assert!(html.contains("<svg"), "expected rendered SVG math in: {html}");
    assert!(html.contains("<code>\\[x\\]</code>"), "code span escaped: {html}");
    assert!(html.contains("<code>\\(y\\)</code>"), "code span escaped: {html}");
}

#[test]
fn escaped_markdown_brackets_are_not_misclassified_as_math() {
    let source = concat!(
        "Citation \\[1\\], spec \\[RFC 2119\\], option \\[optional\\], Chinese \\[中文说明\\].\n\n",
        "Standalone:\n\n",
        "\\[optional\\]\n",
    );
    let html = pagemd_core::render_to_html(
        source,
        &pagemd_core::RenderOptions::default(),
    )
    .expect("render escaped brackets");
    assert!(!html.contains("class=\"math-display\""), "html: {html}");
    assert!(!html.contains("class=\"math-error\""), "html: {html}");
    assert!(html.contains("[1]"), "html: {html}");
    assert!(html.contains("[RFC 2119]"), "html: {html}");
    assert!(html.contains("[optional]"), "html: {html}");
    assert!(html.contains("[中文说明]"), "html: {html}");
}

#[test]
fn multiline_bracket_math_indented_list_and_inline_span_display_math() {
    let source = concat!(
        "- Item one:\n",
        "  \\[ \\sum_{i=1}^{n} i\n",
        "     = \\frac{n(n+1)}{2} \\]\n",
        "- Item two\n\n",
        "Paragraph prefix $$x^2 + 1$$ suffix\n",
    );
    let html = pagemd_core::render_to_html(
        source,
        &pagemd_core::RenderOptions::default(),
    )
    .expect("render indented multiline math");
    assert!(!html.contains("class=\"math-error\""), "html: {html}");
    assert_eq!(html.matches("class=\"math-display\"").count(), 2, "html: {html}");
    assert_eq!(html.matches("<ul>").count(), 1, "list must not split: {html}");
    assert!(
        html.contains("<p>Paragraph prefix <span class=\"math-display\">"),
        "inline display math inside <p> should use <span>: {html}"
    );
}

#[test]
fn hard_breaks_render_single_newlines_as_br() {
    let source = "First line\nSecond line\n";
    let default_html = pagemd_core::render_to_html(
        source,
        &pagemd_core::RenderOptions::default(),
    )
    .expect("default render");
    assert!(!default_html.contains("<br>"), "default CommonMark soft break: {default_html}");

    let hard_html = pagemd_core::render_to_html(
        source,
        &pagemd_core::RenderOptions {
            hard_breaks: true,
            ..Default::default()
        },
    )
    .expect("hard_breaks render");
    assert!(
        hard_html.contains("First line<br>\nSecond line"),
        "expected <br> between lines: {hard_html}"
    );
}
