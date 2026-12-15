"""`jarvis self-update` — upgrade OpenJarvis to the latest release.

Runs the right upgrade command for how the user installed OpenJarvis:

- PyPI installs get ``pip install --upgrade openjarvis``.
- uv-tool installs get ``uv tool upgrade openjarvis``.
- Editable Git checkouts recover release-tag history, fast-forward, and rebuild
  OpenJarvis in the running environment. The inexact sync preserves packages
  previously installed through extras and dependency groups.

The detection logic is shared with the post-command "new version
available" hint in ``_version_check.py`` so both surfaces stay in sync.
"""

from __future__ import annotations

import os
import shlex
import subprocess
import sys
from pathlib import Path

import click

import openjarvis
from openjarvis.cli._install_detect import detect_install


def _update_git_checkout(repo_root: Path) -> int:
    """Repair version history and update without discarding local work."""
    shallow = subprocess.run(
        ["git", "rev-parse", "--is-shallow-repository"],
        cwd=repo_root,
        capture_output=True,
        text=True,
    )
    if shallow.returncode:
        click.echo(shallow.stderr, err=True)
        return shallow.returncode
    if shallow.stdout.strip() not in {"true", "false"}:
        click.echo("Could not determine whether the checkout is shallow.", err=True)
        return 1

    # Fetching tags alone cannot make tags beyond a shallow boundary reachable.
    fetch = ["git", "fetch", "--tags"]
    if shallow.stdout.strip() == "true":
        fetch.append("--unshallow")
        click.echo("Restoring Git history for release version detection...")
    for command in (fetch, ["git", "pull", "--ff-only"]):
        result = subprocess.run(command, cwd=repo_root)
        if result.returncode:
            return result.returncode

    # Version metadata is baked at install time, so an up-to-date checkout also
    # needs a rebuild after history repair. The Unix installer keeps its venv
    # beside src/, not inside it: target the running venv, never a new src/.venv.
    click.echo("Rebuilding OpenJarvis in the running Python environment...")
    if sys.prefix != sys.base_prefix:
        result = subprocess.run(
            [
                "uv",
                "sync",
                "--python",
                sys.executable,
                "--inexact",
                "--reinstall-package",
                "openjarvis",
            ],
            cwd=repo_root,
            env={**os.environ, "UV_PROJECT_ENVIRONMENT": sys.prefix},
        )
    else:
        # Editable installs in a non-venv interpreter have no uv project
        # environment to sync. Reinstall into that same interpreter instead.
        result = subprocess.run(
            [
                "uv",
                "pip",
                "install",
                "--python",
                sys.executable,
                "--reinstall-package",
                "openjarvis",
                "-e",
                ".",
            ],
            cwd=repo_root,
        )
    return result.returncode


@click.command(
    "self-update",
    help=(
        "Upgrade OpenJarvis to the latest release. Detects how you "
        "installed (pip, uv tool, editable git) and runs the right "
        "command. Use --check to only print the upgrade command "
        "without running it."
    ),
)
@click.option(
    "--check",
    is_flag=True,
    help="Print the upgrade command that would run, without executing it.",
)
@click.option(
    "--yes",
    "-y",
    is_flag=True,
    help="Skip the interactive confirmation prompt.",
)
def self_update(check: bool, yes: bool) -> None:
    click.echo("ULTRON automatic updates are not configured in this source snapshot.")
    click.echo("No upstream Git pull or package installation will be attempted.")
    click.echo("Update manually from a trusted ULTRON source checkout after verifying its origin.")
    if check:
        return
    raise click.ClickException("No official ULTRON update channel has been published yet.")
