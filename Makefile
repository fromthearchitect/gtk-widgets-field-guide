# The dev container without VS Code: the same image and flags as
# .devcontainer/devcontainer.json, for anyone not using VS Code.
#
#   make image               build the image (run again after changing the Containerfile)
#   make shell               interactive shell, with the host display and session bus
#   make run POST=03         build one post's example and open it on the host desktop
#   make check               rustfmt and clippy across every post
#   make claude              Claude Code in the container, at the repo root
#   make nvim                Neovim in the container, at the repo root
#   make dev                 tmux with nvim, claude and a shell, in a container
#                            that keeps running: run it again to reattach
#   make stop                stop the `make dev` container (and its session)
#
# POST is a folder name or any unique prefix of one: 03, 03-first-factory.
#
# Keep the volume names, mount paths and GUI flags in step with devcontainer.json.

IMAGE     ?= gtk-field-guide-dev
# Extra `podman run` flags, e.g. PODMAN_FLAGS=--device=nvidia.com/gpu=all for
# the proprietary NVIDIA driver (see README.md, "Known limitations").
PODMAN_FLAGS ?=
WORKSPACE := /workspaces/$(notdir $(CURDIR))
# -t only when there is a terminal, so the targets also work in CI.
TTY       := $(shell [ -t 0 ] && echo -t)

# Every numbered folder with a Cargo.toml is a post.
POSTS     := $(patsubst %/Cargo.toml,%,$(wildcard [0-9]*/Cargo.toml))
POST_DIR   = $(filter $(POST)%,$(POSTS))

# keep-id maps the host user onto the image's UID 1000 vscode user; z relabels
# the checkout so the confined container can write to it; the volumes keep
# downloaded crates and the shared target dir across image rebuilds.
# The host's time zone, so clocks, Claude's idea of today and commit times
# match the host rather than UTC. Left out if the host doesn't say.
HOST_TZ := $(shell timedatectl show -p Timezone --value 2>/dev/null)

# The flags every container from this image gets: PODMAN_RUN for the one-shot
# targets, `make dev` for its long-lived container.
PODMAN_COMMON := \
	--userns=keep-id --user vscode \
	$(if $(HOST_TZ),-e TZ=$(HOST_TZ)) \
	-v "$(CURDIR):$(WORKSPACE):z" -w "$(WORKSPACE)" \
	-v gtk-field-guide-cargo-registry:/home/vscode/.cargo/registry \
	-v gtk-field-guide-cargo-git:/home/vscode/.cargo/git \
	-v gtk-field-guide-cargo-target:/home/vscode/.cache/cargo-target \
	-v gtk-field-guide-gh:/home/vscode/.config/gh \
	-v gtk-field-guide-claude:/home/vscode/.claude \
	-v gtk-field-guide-nvim-data:/home/vscode/.local/share/nvim \
	-v gtk-field-guide-nvim-state:/home/vscode/.local/state/nvim \
	$(PODMAN_FLAGS)
PODMAN_RUN := podman run --rm -i $(TTY) $(PODMAN_COMMON)

# The host session: Wayland socket, session bus and accessibility bus mounted at
# their host paths (so addresses handed out over D-Bus, like the a11y bus's, are
# valid inside too), and /dev/dri for GPU rendering. Only individual sockets, not
# all of $(XDG_RUNTIME_DIR), which also holds keyring, gpg and ssh-agent sockets.
#
# label=disable because the confined container_t domain may not connect to the
# compositor or the bus, and no stock container type allows only that. See the
# README's "Known limitations" for the alternatives and why they're worse.
XDG_RUNTIME_DIR ?= /run/user/$(shell id -u)
WAYLAND_DISPLAY ?= wayland-0
GUI_FLAGS := \
	--security-opt label=disable \
	--device /dev/dri \
	-e XDG_RUNTIME_DIR=$(XDG_RUNTIME_DIR) \
	-e WAYLAND_DISPLAY=$(WAYLAND_DISPLAY) \
	-e DBUS_SESSION_BUS_ADDRESS=unix:path=$(XDG_RUNTIME_DIR)/bus \
	-v $(XDG_RUNTIME_DIR)/$(WAYLAND_DISPLAY):$(XDG_RUNTIME_DIR)/$(WAYLAND_DISPLAY) \
	-v $(XDG_RUNTIME_DIR)/bus:$(XDG_RUNTIME_DIR)/bus \
	-v $(XDG_RUNTIME_DIR)/at-spi:$(XDG_RUNTIME_DIR)/at-spi

# Git identity and signing for `shell` and `claude`, as VS Code provides them:
# the host's SSH agent and git config, each only if the host has one. They
# need GUI_FLAGS' label=disable, since confined containers may not read files
# from $HOME or connect to the agent's socket.
GIT_FLAGS := \
	$(if $(wildcard $(SSH_AUTH_SOCK)),-v $(SSH_AUTH_SOCK):/tmp/ssh-agent.sock -e SSH_AUTH_SOCK=/tmp/ssh-agent.sock) \
	$(if $(wildcard $(HOME)/.gitconfig),-v $(HOME)/.gitconfig:/home/vscode/.gitconfig:ro) \
	$(if $(wildcard $(HOME)/.config/git),-v $(HOME)/.config/git:/home/vscode/.config/git:ro)

# The host's Neovim config for `shell` and `nvim`, if there is one. Read-write
# so lazy.nvim can update its lockfile; plugins themselves install into the
# nvim-data volume, built for this image rather than the host. Needs
# label=disable like GIT_FLAGS.
NVIM_FLAGS := \
	$(if $(wildcard $(HOME)/.config/nvim),-v $(HOME)/.config/nvim:/home/vscode/.config/nvim)

# `make dev`'s container: named so a second `make dev` finds it, --init so it
# stops promptly (sleep isn't PID 1), --rm so `make stop` also removes it. It
# keeps running after you detach or close the terminal; the image it runs is
# the one it started with, so `make stop` after `make image`.
DEV_CONTAINER ?= gtk-field-guide
TMUX_FLAGS := \
	$(if $(wildcard $(HOME)/.config/tmux),-v $(HOME)/.config/tmux:/home/vscode/.config/tmux:ro)
# The host terminal's colour support, for nvim and tmux in the container, and a
# UTF-8 locale: without one tmux assumes the terminal can't show UTF-8 and
# draws every icon and symbol as `_`.
TERM_FLAGS := -e TERM=$(or $(TERM),xterm-256color) -e COLORTERM=$(or $(COLORTERM),truecolor) \
	-e LANG=C.UTF-8

.PHONY: image shell run check claude nvim dev stop

image:
	podman build -t $(IMAGE) -f .devcontainer/Containerfile .devcontainer

shell:
	$(PODMAN_RUN) $(GUI_FLAGS) $(GIT_FLAGS) $(NVIM_FLAGS) $(IMAGE) bash

# With the host session for the clipboard, and git for fugitive and the like.
nvim:
	$(PODMAN_RUN) $(GUI_FLAGS) $(GIT_FLAGS) $(NVIM_FLAGS) $(IMAGE) nvim

# With the host session, so Claude Code can run the examples it builds.
claude:
	$(PODMAN_RUN) $(GUI_FLAGS) $(GIT_FLAGS) $(IMAGE) claude

dev:
	@[ -t 0 ] || { echo 'make dev needs a terminal' >&2; exit 2; }
	@if [ "$$(podman container inspect -f '{{.State.Running}}' $(DEV_CONTAINER) 2>/dev/null)" != true ]; then \
		podman run -d --rm --init --name $(DEV_CONTAINER) $(PODMAN_COMMON) \
			$(GUI_FLAGS) $(GIT_FLAGS) $(NVIM_FLAGS) $(TMUX_FLAGS) \
			$(IMAGE) sleep infinity >/dev/null; \
	fi
	podman exec -it $(TERM_FLAGS) -w "$(WORKSPACE)" $(DEV_CONTAINER) .devcontainer/dev-session.sh

stop:
	podman stop --ignore $(DEV_CONTAINER)

run:
	@[ -n "$(POST)" ] || { echo 'usage: make run POST=<folder or prefix>; posts: $(POSTS)' >&2; exit 2; }
	@[ $(words $(POST_DIR)) -eq 1 ] || { echo 'POST=$(POST) matches [$(POST_DIR)]; posts: $(POSTS)' >&2; exit 2; }
	$(PODMAN_RUN) $(GUI_FLAGS) -w "$(WORKSPACE)/$(POST_DIR)" $(IMAGE) cargo run

# check doesn't need the host session, so it runs fully confined.
check:
	$(PODMAN_RUN) $(IMAGE) bash -c 'set -e; for p in $(POSTS); do echo "== $$p"; (cd "$$p" && cargo fmt --check && cargo clippy --all-targets); done'
