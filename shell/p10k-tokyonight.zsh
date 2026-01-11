# Ghost KDE - Powerlevel10k Tokyo Night Color Overrides
# Add this to your .p10k.zsh or source it after p10k initialization
#
# Usage:
#   source ~/.config/ghost-kde/p10k-tokyonight.zsh
#
# Or add the color definitions directly to your .p10k.zsh

# =============================================================================
# Tokyo Night Color Palette for P10k
# =============================================================================

# Background colors (for segments)
typeset -g POWERLEVEL9K_BACKGROUND=236                    # #1a1b26 equivalent

# Prompt character colors
typeset -g POWERLEVEL9K_PROMPT_CHAR_OK_{VIINS,VICMD,VIVIS,VIOWR}_FOREGROUND=114    # Green #9ece6a
typeset -g POWERLEVEL9K_PROMPT_CHAR_ERROR_{VIINS,VICMD,VIVIS,VIOWR}_FOREGROUND=210 # Red #f7768e

# Directory colors
typeset -g POWERLEVEL9K_DIR_FOREGROUND=111                # Blue #7aa2f7
typeset -g POWERLEVEL9K_DIR_SHORTENED_FOREGROUND=103      # Dim blue
typeset -g POWERLEVEL9K_DIR_ANCHOR_FOREGROUND=117         # Cyan #7dcfff

# VCS (Git) colors
typeset -g POWERLEVEL9K_VCS_CLEAN_FOREGROUND=114          # Green #9ece6a
typeset -g POWERLEVEL9K_VCS_MODIFIED_FOREGROUND=215       # Orange #ff9e64
typeset -g POWERLEVEL9K_VCS_UNTRACKED_FOREGROUND=210      # Red #f7768e
typeset -g POWERLEVEL9K_VCS_CONFLICTED_FOREGROUND=210     # Red
typeset -g POWERLEVEL9K_VCS_LOADING_FOREGROUND=179        # Yellow #e0af68

# Status colors
typeset -g POWERLEVEL9K_STATUS_OK_FOREGROUND=114          # Green
typeset -g POWERLEVEL9K_STATUS_ERROR_FOREGROUND=210       # Red
typeset -g POWERLEVEL9K_STATUS_ERROR_SIGNAL_FOREGROUND=210

# Command execution time
typeset -g POWERLEVEL9K_COMMAND_EXECUTION_TIME_FOREGROUND=179   # Yellow

# Background jobs
typeset -g POWERLEVEL9K_BACKGROUND_JOBS_FOREGROUND=141    # Purple #bb9af7

# Context (user@host)
typeset -g POWERLEVEL9K_CONTEXT_FOREGROUND=117            # Cyan
typeset -g POWERLEVEL9K_CONTEXT_ROOT_FOREGROUND=210       # Red

# Time
typeset -g POWERLEVEL9K_TIME_FOREGROUND=103               # Dim foreground

# Battery colors
typeset -g POWERLEVEL9K_BATTERY_LOW_FOREGROUND=210        # Red
typeset -g POWERLEVEL9K_BATTERY_CHARGING_FOREGROUND=179   # Yellow
typeset -g POWERLEVEL9K_BATTERY_CHARGED_FOREGROUND=114    # Green
typeset -g POWERLEVEL9K_BATTERY_DISCONNECTED_FOREGROUND=103

# Node.js
typeset -g POWERLEVEL9K_NODE_VERSION_FOREGROUND=114       # Green

# Python
typeset -g POWERLEVEL9K_PYTHON_ICON='%F{179}'             # Yellow
typeset -g POWERLEVEL9K_VIRTUALENV_FOREGROUND=179
typeset -g POWERLEVEL9K_PYENV_FOREGROUND=179

# Rust
typeset -g POWERLEVEL9K_RUST_VERSION_FOREGROUND=215       # Orange

# Go
typeset -g POWERLEVEL9K_GO_VERSION_FOREGROUND=117         # Cyan

# Ruby
typeset -g POWERLEVEL9K_RBENV_FOREGROUND=210              # Red
typeset -g POWERLEVEL9K_RVM_FOREGROUND=210

# Docker
typeset -g POWERLEVEL9K_DOCKER_MACHINE_FOREGROUND=117     # Cyan

# Kubernetes
typeset -g POWERLEVEL9K_KUBECONTEXT_FOREGROUND=111        # Blue

# AWS
typeset -g POWERLEVEL9K_AWS_FOREGROUND=215                # Orange

# Terraform
typeset -g POWERLEVEL9K_TERRAFORM_FOREGROUND=141          # Purple

# =============================================================================
# Segment Background Colors (optional - for non-transparent themes)
# =============================================================================
# Uncomment these if you want colored backgrounds instead of transparent

# typeset -g POWERLEVEL9K_DIR_BACKGROUND=237
# typeset -g POWERLEVEL9K_VCS_CLEAN_BACKGROUND=237
# typeset -g POWERLEVEL9K_VCS_MODIFIED_BACKGROUND=237
# typeset -g POWERLEVEL9K_VCS_UNTRACKED_BACKGROUND=237

# =============================================================================
# Icon Colors (optional)
# =============================================================================
typeset -g POWERLEVEL9K_HOME_ICON='%F{111}'
typeset -g POWERLEVEL9K_HOME_SUB_ICON='%F{111}'
typeset -g POWERLEVEL9K_FOLDER_ICON='%F{111}'
typeset -g POWERLEVEL9K_VCS_GIT_ICON='%F{215}'
typeset -g POWERLEVEL9K_VCS_GIT_GITHUB_ICON='%F{103}'
typeset -g POWERLEVEL9K_VCS_GIT_GITLAB_ICON='%F{215}'
typeset -g POWERLEVEL9K_VCS_BRANCH_ICON='%F{141}'
