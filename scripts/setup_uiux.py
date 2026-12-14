"""Install the pinned upstream UI UX Pro Max skill for project-local Codex.

Initialize tools/ui-ux-pro-max with git submodule update --init first.
Requires Git and Python 3.10+. No network calls or global installs here.
"""
import io
import shutil
import stat
import subprocess
import tempfile
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
SUBMODULE = "tools/ui-ux-pro-max"
UPSTREAM_SKILL = PurePosixPath(".claude/skills/ui-ux-pro-max")
DEST = ROOT / ".agents" / "skills" / "ui-ux-pro-max"
OLD_PATH = "$" + "{CLAUDE_PLUGIN_ROOT}/.claude/skills/ui-ux-pro-max/scripts/search.py"
NEW_PATH = ".agents/skills/ui-ux-pro-max/scripts/search.py"


def git(cwd, *args):
    return subprocess.check_output(["git", "-C", str(cwd), *args])


def installed_files(directory):
    return {
        path.relative_to(directory).as_posix(): path.read_bytes()
        for path in directory.rglob("*")
        if path.is_file() and "__pycache__" not in path.parts
    }


def main():
    entry = git(ROOT, "ls-tree", "HEAD", SUBMODULE).decode("utf-8").strip()
    mode, kind, pin_and_path = entry.split(" ", 2)
    pin, path = pin_and_path.split("\t", 1)
    if mode != "160000" or kind != "commit" or path != SUBMODULE:
        raise SystemExit("Expected a pinned upstream Git submodule.")
    upstream = ROOT / SUBMODULE
    if not upstream.is_dir() or not (upstream / ".git").exists():
        raise SystemExit("Initialize the upstream submodule first (see README).")
    actual = git(upstream, "rev-parse", "HEAD").decode("ascii").strip()
    if actual != pin:
        raise SystemExit(f"Upstream HEAD mismatch: expected {pin}, got {actual}")
    raw = git(upstream, "archive", "--format=zip", pin, str(UPSTREAM_SKILL), "LICENSE")

    # Read committed content, not modified or untracked upstream files.
    for parent in (ROOT / ".agents", DEST.parent, DEST):
        if parent.is_symlink():
            raise SystemExit("Refusing to write through a linked skill directory.")
    DEST.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=DEST.parent, prefix=".uiux-stage-") as temporary:
        stage = Path(temporary) / "skill"
        stage.mkdir()
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            for info in archive.infolist():
                if info.is_dir():
                    continue
                source = PurePosixPath(info.filename)
                if source.is_absolute() or ".." in source.parts or stat.S_ISLNK(info.external_attr >> 16):
                    raise SystemExit("Unsafe archive path or symbolic link.")
                if source == PurePosixPath("LICENSE"):
                    relative = source
                elif source.is_relative_to(UPSTREAM_SKILL):
                    relative = source.relative_to(UPSTREAM_SKILL)
                else:
                    raise SystemExit(f"Unexpected archive file: {source}")
                if any("\\" in part or ":" in part for part in relative.parts):
                    raise SystemExit("Unexpected platform-specific path.")
                output = stage.joinpath(*relative.parts)
                output.parent.mkdir(parents=True, exist_ok=True)
                output.write_bytes(archive.read(info))

        skill = stage / "SKILL.md"
        required = [
            skill, stage / "LICENSE", stage / "scripts/search.py",
            stage / "scripts/core.py", stage / "scripts/design_system.py",
            stage / "data/ux-guidelines.csv", stage / "references/quick-reference.md",
        ]
        if not all(path.is_file() for path in required):
            raise SystemExit("Upstream skill archive is incomplete.")
        original = skill.read_text(encoding="utf-8")
        if OLD_PATH not in original:
            raise SystemExit("Upstream script-path contract changed; review installer.")
        skill.write_text(original.replace(OLD_PATH, NEW_PATH), encoding="utf-8", newline="\n")
        if DEST.exists():
            if DEST.is_dir() and installed_files(DEST) == installed_files(stage):
                print(f"Already installed: {pin}")
                return
            raise SystemExit("Different local skill exists. Back up/move it before installing.")
        shutil.move(str(stage), str(DEST))
        print(f"Installed UI UX Pro Max at {DEST} from {pin}")


if __name__ == "__main__":
    main()
