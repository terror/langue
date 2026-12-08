use super::*;

pub(crate) struct NeovimPlugin;

impl NeovimPlugin {
  pub(crate) fn package(
    compilation: &Compilation,
  ) -> CompileResult<Vec<Artifact>> {
    let name = compilation.name();

    let context = compilation.context;

    let server = format!("langue-{}", compilation.package_name());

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
        Artifact::new(&format!("langue/{name}.langue"), compilation.source),
        Artifact::new(
          &format!("lsp/{server}.lua"),
          formatdoc! {"
            return {{
              cmd = {{
                'langue',
                'serve',
                vim.api.nvim_get_runtime_file('langue/{name}.langue', false)[1],
              }},
              filetypes = {{ '{name}' }},
            }}
          "},
        ),
        Artifact::new(
          &format!("plugin/{name}.lua"),
          formatdoc! {"
            vim.lsp.enable('{server}')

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
      .collect(),
    )
  }
}
