{#- The install script's one-liner (ticket 3562): `shell="sh"` for Linux and
    macOS, `shell="powershell"` for Windows, as a code block, with the site's
    own address from the base URL. `cargo xtask check-install` holds these
    lines to `crates/xtask/src/install_lines.rs`, and `cargo xtask llms`
    expands this shortcode the same way. -#}
{%- if shell == "powershell" %}
```powershell
irm {{ get_url(path="install.ps1") }} | iex
```
{%- else %}
```bash
curl -fsSL {{ get_url(path="install.sh") }} | sh
```
{%- endif %}
