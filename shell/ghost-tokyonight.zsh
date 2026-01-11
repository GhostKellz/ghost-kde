# Ghost KDE - Tokyo Night Zsh Configuration
# Source this file in your .zshrc or copy the contents

# =============================================================================
# Tokyo Night Color Variables
# =============================================================================
export GHOST_BG="#1a1b26"
export GHOST_FG="#c0caf5"
export GHOST_BLUE="#7aa2f7"
export GHOST_CYAN="#7dcfff"
export GHOST_MAGENTA="#bb9af7"
export GHOST_PURPLE="#9d7cd8"
export GHOST_ORANGE="#ff9e64"
export GHOST_YELLOW="#e0af68"
export GHOST_GREEN="#9ece6a"
export GHOST_RED="#f7768e"
export GHOST_TEAL="#73daca"

# =============================================================================
# Vivid LS Colors (if installed)
# =============================================================================
if command -v vivid &> /dev/null; then
    # Check for ghost theme first, fallback to tokyonight
    if [[ -f "$HOME/.config/vivid/themes/ghost-tokyonight.yml" ]]; then
        export LS_COLORS="$(vivid generate $HOME/.config/vivid/themes/ghost-tokyonight.yml)"
    elif [[ -f "$HOME/.config/vivid/themes/ghost-hacker-blue.yml" ]]; then
        export LS_COLORS="$(vivid generate $HOME/.config/vivid/themes/ghost-hacker-blue.yml)"
    fi
fi

# =============================================================================
# FZF Tokyo Night Theme
# =============================================================================
export FZF_DEFAULT_OPTS=$FZF_DEFAULT_OPTS'
  --color=fg:#c0caf5,bg:#1a1b26,hl:#bb9af7
  --color=fg+:#c0caf5,bg+:#292e42,hl+:#7dcfff
  --color=info:#7aa2f7,prompt:#7dcfff,pointer:#bb9af7
  --color=marker:#9ece6a,spinner:#bb9af7,header:#7aa2f7
  --color=border:#414868,label:#c0caf5,query:#c0caf5'

# =============================================================================
# Bat Theme (if installed)
# =============================================================================
if command -v bat &> /dev/null; then
    export BAT_THEME="TwoDark"  # Close to Tokyo Night
fi

# =============================================================================
# Delta Git Pager Theme (if installed)
# =============================================================================
# Add to your .gitconfig:
# [core]
#     pager = delta
# [delta]
#     syntax-theme = TwoDark
#     line-numbers = true
#     side-by-side = false

# =============================================================================
# Zsh Syntax Highlighting Colors (if zsh-syntax-highlighting is installed)
# =============================================================================
if [[ -n "$ZSH_HIGHLIGHT_STYLES" ]] || true; then
    typeset -gA ZSH_HIGHLIGHT_STYLES
    ZSH_HIGHLIGHT_STYLES[default]='fg=#c0caf5'
    ZSH_HIGHLIGHT_STYLES[unknown-token]='fg=#f7768e'
    ZSH_HIGHLIGHT_STYLES[reserved-word]='fg=#bb9af7'
    ZSH_HIGHLIGHT_STYLES[alias]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[suffix-alias]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[global-alias]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[builtin]='fg=#7aa2f7'
    ZSH_HIGHLIGHT_STYLES[function]='fg=#7aa2f7'
    ZSH_HIGHLIGHT_STYLES[command]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[precommand]='fg=#9ece6a,italic'
    ZSH_HIGHLIGHT_STYLES[commandseparator]='fg=#bb9af7'
    ZSH_HIGHLIGHT_STYLES[autodirectory]='fg=#ff9e64,underline'
    ZSH_HIGHLIGHT_STYLES[path]='fg=#7dcfff,underline'
    ZSH_HIGHLIGHT_STYLES[path_pathseparator]='fg=#bb9af7,underline'
    ZSH_HIGHLIGHT_STYLES[path_prefix]='fg=#7dcfff,underline'
    ZSH_HIGHLIGHT_STYLES[globbing]='fg=#7dcfff'
    ZSH_HIGHLIGHT_STYLES[history-expansion]='fg=#bb9af7'
    ZSH_HIGHLIGHT_STYLES[single-hyphen-option]='fg=#ff9e64'
    ZSH_HIGHLIGHT_STYLES[double-hyphen-option]='fg=#ff9e64'
    ZSH_HIGHLIGHT_STYLES[back-quoted-argument]='fg=#bb9af7'
    ZSH_HIGHLIGHT_STYLES[back-quoted-argument-delimiter]='fg=#bb9af7'
    ZSH_HIGHLIGHT_STYLES[single-quoted-argument]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[double-quoted-argument]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[dollar-quoted-argument]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[dollar-double-quoted-argument]='fg=#7dcfff'
    ZSH_HIGHLIGHT_STYLES[back-double-quoted-argument]='fg=#7dcfff'
    ZSH_HIGHLIGHT_STYLES[back-dollar-quoted-argument]='fg=#7dcfff'
    ZSH_HIGHLIGHT_STYLES[redirection]='fg=#7dcfff'
    ZSH_HIGHLIGHT_STYLES[arg0]='fg=#9ece6a'
    ZSH_HIGHLIGHT_STYLES[comment]='fg=#565f89,italic'
    ZSH_HIGHLIGHT_STYLES[named-fd]='fg=#c0caf5'
    ZSH_HIGHLIGHT_STYLES[numeric-fd]='fg=#c0caf5'
fi

# =============================================================================
# Zsh Autosuggestions Color
# =============================================================================
export ZSH_AUTOSUGGEST_HIGHLIGHT_STYLE="fg=#565f89"

# =============================================================================
# Less Colors
# =============================================================================
export LESS_TERMCAP_mb=$'\e[1;35m'     # begin bold
export LESS_TERMCAP_md=$'\e[1;34m'     # begin blink
export LESS_TERMCAP_me=$'\e[0m'        # reset bold/blink
export LESS_TERMCAP_so=$'\e[01;33m'    # begin standout-mode
export LESS_TERMCAP_se=$'\e[0m'        # reset standout-mode
export LESS_TERMCAP_us=$'\e[1;4;36m'   # begin underline
export LESS_TERMCAP_ue=$'\e[0m'        # reset underline

# =============================================================================
# GCC Colors
# =============================================================================
export GCC_COLORS='error=01;31:warning=01;35:note=01;36:caret=01;32:locus=01:quote=01'
