use super::*;

pub(crate) struct NeovimPlugin;

impl NeovimPlugin {
  pub(crate) fn package(
    compilation: &Compilation,
    server: Option<&str>,
  ) -> CompileResult<Vec<Artifact>> {
    let name = compilation.name();

    let context = compilation.context;

    let cmd = match server {
      Some(server) => vec![quote(server, '\''), "'serve'".into()],
      None => vec![
        "'langue'".into(),
        "'serve'".into(),
        format!(
          "vim.api.nvim_get_runtime_file('langue/{name}.langue', false)[1]"
        ),
      ],
    }
    .join(",\n    ");

    let id = format!("langue-{}", compilation.package_name());

    let grammar = TreeSitterGrammar::artifacts(compilation)?
      .into_iter()
      .map(|artifact| artifact.nest("grammar"));

    let queries = format!("queries/{name}");

    Ok(
      [
        Artifact::new(
          &format!("ftdetect/{name}.lua"),
          format!(
            "vim.filetype.add({{ extension = {{ {name} = '{name}' }} }})\n"
          ),
        ),
        Artifact::new(
          &format!("ftplugin/{name}.lua"),
          formatdoc! {"
            vim.bo.expandtab = true
            vim.bo.shiftwidth = {indent}
            vim.bo.softtabstop = {indent}
          ", indent = compilation.language.indent},
        ),
        Artifact::new(
          &format!("lsp/{id}.lua"),
          formatdoc! {"
            return {{
              cmd = {{
                {cmd},
              }},
              filetypes = {{ '{name}' }},
            }}
          "},
        ),
        Artifact::new(
          &format!("plugin/{name}.lua"),
          formatdoc! {"
            vim.lsp.enable('{id}')

            vim.api.nvim_create_autocmd('FileType', {{
              pattern = '{name}',
              callback = function()
                pcall(vim.treesitter.start)
              end,
            }})
          "},
        ),
      ]
      .into_iter()
      .chain(compilation.sources("langue/"))
      .chain(grammar)
      .chain([
        Artifact::new(
          &format!("{queries}/folds.scm"),
          TreeSitterFolds { context },
        ),
        Artifact::new(
          &format!("{queries}/highlights.scm"),
          TreeSitterHighlights {
            grammar: context.grammar(),
            language: compilation.language,
          },
        ),
        Artifact::new(
          &format!("{queries}/locals.scm"),
          TreeSitterLocals { context },
        ),
      ])
      .chain(TreeSitterInjections::artifact(
        compilation,
        &format!("{queries}/injections.scm"),
      ))
      .collect(),
    )
  }
}
