# TODO

* [x] Look into using [mlx-rs](https://github.com/oxideai/mlx-rs) instead with qwen3 mlx
* [ ] make a non-tui mode that outputs suggested frontmatter to stdout in yaml format or, if json is specified, in json format
* [x] in the tui, let me also pick which tags and which people and orgs i want
* [x] update the help to show how to save
* [x] in mock mode, indicate that in the status
* [ ] for suggesting a folder to move to, need to prompt the llm (separate prompt?) with current folder and all possible folders
* [x] i want the note preview to happen on hover over a note
* [x] i want the note preview to colorize and prettify the markdown
* [x] make sure we always keep existing tags by default as part of the suggested set
* [x] let the user add extra tags/people/orgs as well with an input for other entries
* [x] restrict to 3-5 tags rather than being comprehensive
* [x] show feedback to the user as the file is being analyzed by the llm and do it async so things don't freeze
* [ ] hint about using folders to get extra context for tags. for example, if in a folder under an ironcore folder, tag with ironcore, if in an "ideas" folder, tag with "ideas"
* [x] loading of the model should not freeze the app; ui should be responsive even as it loads
* [ ] make a neovim plugin / mode that will analyze the file in the current buffer and will then automatically add information to the header in the buffer (not on disk) giving the user a chance to review and change before saving.  probably this means a cli mode that has programmatic output.  because this is a neovim plugin, use lua.  also, we want a nix package for the plugin, which includes the binary in a bundled way, so we can add this functionality to our nix-driven pwnvim project
