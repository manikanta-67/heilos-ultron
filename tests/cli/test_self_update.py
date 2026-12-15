from __future__ import annotations

from click.testing import CliRunner

from openjarvis.cli.self_update_cmd import self_update


def test_self_update_check_reports_unconfigured_channel() -> None:
    result = CliRunner().invoke(self_update, ["--check"])
    assert result.exit_code == 0
    assert "ULTRON automatic updates are not configured" in result.output
    assert "No upstream Git pull" in result.output


def test_self_update_refuses_to_change_source_tree() -> None:
    result = CliRunner().invoke(self_update, [])
    assert result.exit_code != 0
    assert "No official ULTRON update channel" in result.output
