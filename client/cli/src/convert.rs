use std::path::{Path, PathBuf};

use pagemd_core::{ConvertOptions, OutputFormat};

use crate::cli::CliArgs;

impl From<&CliArgs> for ConvertOptions {
    fn from(args: &CliArgs) -> Self {
        ConvertOptions {
            inputs: args.inputs.clone(),
            directories: args.directories.clone(),
            excludes: args.excludes.clone(),
            title: args.title.clone(),
            icon: args.icon.clone(),
            math_font_size: args.math_font_size,
            katex_fonts: args.katex_fonts.clone(),
            output_format: OutputFormat::Html,
            client_mermaid: false,
        }
    }
}

impl From<CliArgs> for ConvertOptions {
    fn from(args: CliArgs) -> Self {
        ConvertOptions::from(&args)
    }
}

/// Default HTML path when `--output` is omitted for a single file or directory.
pub(crate) fn default_output_path(args: &CliArgs) -> Option<PathBuf> {
    if let ([path], []) = (args.inputs.as_slice(), args.directories.as_slice())
    {
        if path.is_dir() {
            let name = path.file_name()?.to_string_lossy();
            return Some(PathBuf::from(format!("{name}.html")));
        }
        return Some(path.with_extension("html"));
    }
    if let ([], [path]) = (args.inputs.as_slice(), args.directories.as_slice())
    {
        let name = path.file_name()?.to_string_lossy();
        return Some(PathBuf::from(format!("{name}.html")));
    }
    None
}

fn is_json(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
}

/// The JSON file to show as a tree; JSON converts alone, never with Markdown.
pub(crate) fn json_input(args: &CliArgs) -> anyhow::Result<Option<&Path>> {
    let json = args.inputs.iter().filter(|path| is_json(path)).count();
    match (args.inputs.as_slice(), args.directories.as_slice()) {
        _ if json == 0 => Ok(None),
        ([path], []) if path.is_file() => Ok(Some(path)),
        _ => anyhow::bail!(
            "Convert a JSON file on its own: pagemd -i data.json [-o data.html]"
        ),
    }
}

pub(crate) fn run_json(input: &Path, output: &Path) -> anyhow::Result<()> {
    use anyhow::Context;

    let document = pagemd_json::load_file(input, &Default::default()).map_err(
        |error| anyhow::anyhow!("Cannot read {}: {error}", input.display()),
    )?;
    let name = input
        .file_name()
        .map_or_else(|| "JSON".into(), |name| name.to_string_lossy());
    std::fs::write(output, pagemd_json::render_page(&name, &document))
        .with_context(|| format!("Cannot write {}", output.display()))?;
    eprintln!(
        "Written JSON tree ({} values) -> {}",
        pagemd_json::count(document.node_count()),
        output.display()
    );
    Ok(())
}

pub(crate) fn run_convert(args: &CliArgs) -> anyhow::Result<()> {
    use anyhow::Context;
    use pagemd_core::{export_to_file, HtmlExportOptions};

    let owned_output =
        args.output.clone().or_else(|| default_output_path(args));
    let output = owned_output
        .as_deref()
        .context("Missing required output. Pass --output <FILE>, or convert a single file/directory to use the default <name>.html.")?;
    if let Some(input) = json_input(args)? {
        return run_json(input, output);
    }

    let opts = ConvertOptions::from(args);
    let html_opts = HtmlExportOptions {
        embed_workspace_script: true,
        client_mermaid_runtime: false,
        ..Default::default()
    };
    let result = export_to_file(&opts, &html_opts, output)?;

    eprintln!(
        "Written {} section(s) -> {}",
        result.section_count,
        output.display()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_args() -> CliArgs {
        CliArgs {
            inputs: Vec::new(),
            directories: Vec::new(),
            output: None,
            excludes: Vec::new(),
            title: None,
            icon: None,
            math_font_size: 16.0,
            katex_fonts: None,
        }
    }

    #[test]
    fn default_output_from_single_directory_flag() {
        let mut args = empty_args();
        args.directories = vec![PathBuf::from("docs")];
        assert_eq!(
            default_output_path(&args),
            Some(PathBuf::from("docs.html"))
        );
    }

    #[test]
    fn json_converts_alone_into_a_tree_page() {
        let dir = std::env::temp_dir()
            .join(format!("pagemd-json-cli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("data.json");
        std::fs::write(&input, r#"{"items":[1,2,3]}"#).unwrap();
        let mut args = empty_args();
        args.inputs = vec![input.clone()];
        assert_eq!(json_input(&args).unwrap(), Some(input.as_path()));
        assert_eq!(default_output_path(&args), Some(dir.join("data.html")));
        run_convert(&args).unwrap();
        let html = std::fs::read_to_string(dir.join("data.html")).unwrap();
        assert!(html.contains("<title>data.json</title>"));
        assert!(html.contains("{\"items\":[1,2,3]}</textarea>"));

        args.inputs.push(dir.join("notes.md"));
        assert!(json_input(&args).is_err());
        std::fs::write(&input, "{").unwrap();
        args.inputs.pop();
        let error = run_convert(&args).unwrap_err().to_string();
        assert!(error.contains("line 1, column 2"), "{error}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn default_output_from_single_markdown_file() {
        let mut args = empty_args();
        args.inputs = vec![PathBuf::from("guide/intro.md")];
        assert_eq!(
            default_output_path(&args),
            Some(PathBuf::from("guide/intro.html"))
        );
    }
}
