# TODO

* [ ] make a non-tui mode that outputs suggested frontmatter to stdout in yaml format or, if json is specified, in json format
* [ ] for suggesting a folder to move to, need to prompt the llm (separate prompt?) with current folder and all possible folders
* [ ] hint about using folders to get extra context for tags. for example, if in a folder under an ironcore folder, tag with ironcore, if in an "ideas" folder, tag with "ideas"
* [ ] option to call out to an ollama server (including any required settings via CLI or config)
* [ ] make a neovim plugin / mode that will analyze the file in the current buffer and will then automatically add information to the header in the buffer (not on disk) giving the user a chance to review and change before saving.  probably this means a cli mode that has programmatic output.  because this is a neovim plugin, use lua.  also, we want a nix package for the plugin, which includes the binary in a bundled way, so we can add this functionality to our nix-driven pwnvim project. while it will definitely be easiest to just run a command and wait for it to return, the need to load a model into memory each time will make it slow
* [ ] need to rework the keys that are used for different things and the hints for them. also, how does batch mode even work?
