use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use syntect::{highlighting::ThemeSet, parsing::SyntaxSet};

use crate::{
    export::{
        self,
        html::{
            favicon::default_icon_label_from_text, resolve_icon_label,
            section_label,
        },
        HtmlExportOptions, OutputFormat,
    },
    ext::math::find_katex_fonts,
    md::{render_markdown, FootnoteDisplay},
    model::{Document, Section},
    util::exclude::ExcludeMatcher,
    ConvertOptions, RenderOptions,
};

#[derive(Debug, Clone)]
pub struct ResolvedInputs {
    pub files: Vec<PathBuf>,
    pub directories: Vec<PathBuf>,
}

pub struct RenderResources {
    pub ss: SyntaxSet,
    pub ts: ThemeSet,
    pub font_dir: String,
}

fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            matches!(ext.to_ascii_lowercase().as_str(), "md" | "markdown")
        })
        .unwrap_or(false)
}

fn canonical_key(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn push_unique_file(
    files: &mut Vec<PathBuf>,
    seen: &mut HashSet<PathBuf>,
    path: PathBuf,
) {
    if seen.insert(canonical_key(&path)) {
        files.push(path);
    }
}

fn collect_markdown_files(
    dir: &Path,
    scan_root: &Path,
    exclude: &ExcludeMatcher,
    files: &mut Vec<PathBuf>,
) -> Result<()> {
    let mut entries = fs::read_dir(dir)
        .with_context(|| format!("Cannot read directory {}", dir.display()))?
        .collect::<std::result::Result<Vec<_>, _>>()
        .with_context(|| format!("Cannot list directory {}", dir.display()))?;
    entries.sort_by_key(|entry| entry.path());

    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .with_context(|| format!("Cannot inspect {}", path.display()))?;
        if file_type.is_dir() {
            if exclude.should_skip_dir(&path, scan_root) {
                continue;
            }
            collect_markdown_files(&path, scan_root, exclude, files)?;
        } else if file_type.is_file()
            && is_markdown_file(&path)
            && !exclude.should_skip_file(&path, scan_root)
        {
            files.push(path);
        }
    }

    Ok(())
}

fn nearest_scan_root(path: &Path, directories: &[PathBuf]) -> PathBuf {
    let canonical = canonical_key(path);
    directories
        .iter()
        .map(|dir| canonical_key(dir))
        .filter(|dir| canonical.starts_with(dir))
        .max_by_key(|dir| dir.components().count())
        // Outside every `--dir`: match the path as given, so `--exclude guide`
        // skips `-i guide/topic.md`. (Stripping the file's own parent left
        // only the file name to match.)
        .unwrap_or_default()
}

pub fn resolve_inputs(opts: &ConvertOptions) -> Result<ResolvedInputs> {
    if opts.inputs.is_empty() && opts.directories.is_empty() {
        bail!(
            "Missing required input. Pass --input <FILE|DIR> or --dir <DIR>."
        );
    }

    let mut files = Vec::new();
    let mut directories = Vec::new();
    let mut seen_files = HashSet::new();
    let mut seen_dirs = HashSet::new();

    let exclude = ExcludeMatcher::new(&opts.excludes);

    for dir in &opts.directories {
        if !dir.exists() {
            bail!("Input directory does not exist: {}", dir.display());
        }
        if !dir.is_dir() {
            bail!("Input is not a directory: {}", dir.display());
        }

        let canonical = canonical_key(dir);
        if seen_dirs.insert(canonical.clone()) {
            directories.push(canonical);
        }
    }

    for input in &opts.inputs {
        if !input.exists() {
            bail!("Input path does not exist: {}", input.display());
        }
        if input.is_dir() {
            let canonical = canonical_key(input);
            if seen_dirs.insert(canonical.clone()) {
                directories.push(canonical);
            }
            continue;
        }
        if !input.is_file() {
            bail!(
                "Input is neither a file nor a directory: {}",
                input.display()
            );
        }
        if !exclude.is_empty() {
            let scan_root = nearest_scan_root(input, &directories);
            if exclude.should_skip_file(input, &scan_root) {
                continue;
            }
        }
        push_unique_file(&mut files, &mut seen_files, input.clone());
    }

    for dir in &directories {
        let mut dir_files = Vec::new();
        collect_markdown_files(dir, dir, &exclude, &mut dir_files)?;
        for path in dir_files {
            push_unique_file(&mut files, &mut seen_files, path);
        }
    }

    if files.is_empty() {
        bail!("No Markdown files found. Pass --input <FILE|DIR> or --dir <DIR> containing .md/.markdown files.");
    }

    Ok(ResolvedInputs { files, directories })
}

pub fn prepare_resources(opts: &ConvertOptions) -> Result<RenderResources> {
    let font_dir = find_katex_fonts(opts.katex_fonts.as_deref())?;
    Ok(RenderResources {
        ss: SyntaxSet::load_defaults_newlines(),
        ts: ThemeSet::load_defaults(),
        font_dir,
    })
}

/// Render one Markdown file into a [`Section`] (used by parallel + incremental pipelines).
pub fn render_file_section(
    opts: &ConvertOptions,
    resources: &RenderResources,
    input_path: &Path,
    footnote_display: FootnoteDisplay,
) -> Result<Section> {
    let base_dir = input_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let source = fs::read_to_string(input_path)
        .with_context(|| format!("Cannot read {}", input_path.display()))?;
    render_markdown(
        &source,
        &base_dir,
        opts.math_font_size,
        &resources.font_dir,
        &resources.ss,
        &resources.ts,
        opts.client_mermaid,
        footnote_display,
    )
    .with_context(|| format!("Failed to render {}", input_path.display()))
}

fn build_document(
    opts: &ConvertOptions,
    title_hint: Option<&Path>,
    resources: &RenderResources,
    input_files: &[PathBuf],
    footnote_display: FootnoteDisplay,
) -> Result<Document> {
    use rayon::prelude::*;

    let rendered: Vec<(String, Section)> = input_files
        .par_iter()
        .map(|input_path| {
            let section = render_file_section(
                opts,
                resources,
                input_path,
                footnote_display,
            )?;
            Ok((section_label(input_path), section))
        })
        .collect::<Result<Vec<_>>>()?;

    let mut sections = Vec::with_capacity(rendered.len());
    let mut nav_labels = Vec::with_capacity(rendered.len());
    let mut doc_title = opts.title.clone().unwrap_or_default();

    for (label, section) in rendered {
        if doc_title.is_empty() && !section.title.is_empty() {
            doc_title = section.title.clone();
        }
        nav_labels.push(label);
        sections.push(section);
    }

    if doc_title.is_empty() {
        doc_title = title_hint
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .or_else(|| {
                input_files
                    .first()
                    .and_then(|p| p.file_stem())
                    .and_then(|s| s.to_str())
            })
            .unwrap_or("Document")
            .to_string();
    }

    let icon_label = resolve_icon_label(opts, input_files);

    Ok(Document {
        title: doc_title,
        icon_label,
        sections,
        nav_labels,
        input_paths: input_files.to_vec(),
    })
}

pub fn export_to_file(
    opts: &ConvertOptions,
    html_opts: &HtmlExportOptions,
    output: &Path,
) -> Result<export::ExportOutput> {
    let resolved = resolve_inputs(opts)?;
    let resources = prepare_resources(opts)?;
    let result = export_with_resources(
        opts,
        html_opts,
        &resources,
        &resolved.files,
        Some(output),
    )?;
    fs::write(output, result.html.as_bytes())
        .with_context(|| format!("Cannot write {}", output.display()))?;
    Ok(result)
}

pub fn export_with_resources(
    opts: &ConvertOptions,
    html_opts: &HtmlExportOptions,
    resources: &RenderResources,
    input_files: &[PathBuf],
    title_hint: Option<&Path>,
) -> Result<export::ExportOutput> {
    let doc = build_document(
        opts,
        title_hint,
        resources,
        input_files,
        html_opts.footnotes,
    )?;
    export::export_document(&doc, OutputFormat::Html, html_opts)
}

/// Render an in-memory Markdown string with the same pipeline as file conversion.
pub fn export_source(
    source: &str,
    opts: &RenderOptions,
) -> Result<export::ExportOutput> {
    let convert_opts = ConvertOptions {
        title: opts.title.clone(),
        icon: opts.icon.clone(),
        math_font_size: opts.math_font_size,
        katex_fonts: opts.katex_fonts.clone(),
        client_mermaid: opts.client_mermaid,
        ..ConvertOptions::default()
    };
    let resources = prepare_resources(&convert_opts)?;

    let section = crate::md::render_markdown_with_typography(
        source,
        &opts.base_dir,
        opts.math_font_size,
        &resources.font_dir,
        &resources.ss,
        &resources.ts,
        opts.client_mermaid,
        opts.html.footnotes,
        opts.smart_punctuation,
        crate::md::Writing {
            raw_html: opts.raw_html,
            resources: opts.resources,
            hard_breaks: opts.hard_breaks,
        },
    )
    .context("Failed to render Markdown source")?;

    let mut doc_title = opts.title.clone().unwrap_or_default();
    if doc_title.is_empty() {
        doc_title = if section.title.is_empty() {
            "Document".to_string()
        } else {
            section.title.clone()
        };
    }

    let icon_label = opts
        .icon
        .clone()
        .unwrap_or_else(|| default_icon_label_from_text(&doc_title));

    let doc = Document {
        title: doc_title,
        icon_label,
        nav_labels: vec![if section.title.is_empty() {
            "Document".to_string()
        } else {
            section.title.clone()
        }],
        sections: vec![section],
        input_paths: Vec::new(),
    };

    export::export_document(&doc, OutputFormat::Html, &opts.html)
}
