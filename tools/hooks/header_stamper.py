# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
import subprocess
import sys
from datetime import date
from pathlib import Path


class HeaderStamper:
    def __init__(self):
        self.comment_prefix_by_suffix = {
            ".py": "#",
            ".rs": "//",
            ".go": "//",
            ".java": "//",
            ".cpp": "//",
            ".hpp": "//",
            ".h": "//",
            ".cc": "//",
            ".ts": "//",
            ".tsx": "//",
        }
        self.today = date.today().isoformat()
        self.committer_name = self._git_config("user.name")
        self.committer_email = self._git_config("user.email")
        self.committer_entry = f"{self.committer_name} <{self.committer_email}>"

    def _git_config(self, key):
        result = subprocess.run(["git", "config", "--get", key], capture_output=True, text=True)
        return result.stdout.strip()

    def _staged_files(self):
        result = subprocess.run(
            ["git", "diff", "--cached", "--name-only", "--diff-filter=ACM"],
            capture_output=True,
            text=True,
        )
        return [line for line in result.stdout.splitlines() if line]

    def _header_block(self, prefix, owner, contributors, last_modified):
        contributors_line = ", ".join(contributors)
        return "\n".join(
            [
                f"{prefix} ---",
                f"{prefix} Owner: {owner}",
                f"{prefix} Contributors: {contributors_line}",
                f"{prefix} Last modified: {last_modified}",
                f"{prefix} ---",
            ]
        )

    def _parse_existing_header(self, lines, prefix):
        if not lines or not lines[0].startswith(f"{prefix} ---"):
            return None
        owner = None
        contributors = []
        end_index = 0
        for index, line in enumerate(lines[1:6], start=1):
            if line.startswith(f"{prefix} Owner:"):
                owner = line.split(":", 1)[1].strip()
            elif line.startswith(f"{prefix} Contributors:"):
                contributors = [c.strip() for c in line.split(":", 1)[1].split(",") if c.strip()]
            elif line.startswith(f"{prefix} ---"):
                end_index = index
                break
        return owner, contributors, end_index

    def _stamp_file(self, path):
        suffix = Path(path).suffix
        prefix = self.comment_prefix_by_suffix.get(suffix)
        if prefix is None:
            return
        file_path = Path(path)
        if not file_path.exists():
            return
        original_lines = file_path.read_text(encoding="utf-8").splitlines()
        parsed = self._parse_existing_header(original_lines, prefix)
        if parsed is None:
            owner = self.committer_entry
            contributors = [self.committer_entry]
            remaining_lines = original_lines
        else:
            owner, contributors, end_index = parsed
            if owner is None:
                owner = self.committer_entry
            if self.committer_entry not in contributors:
                contributors.append(self.committer_entry)
            remaining_lines = original_lines[end_index + 1 :]
        header = self._header_block(prefix, owner, contributors, self.today)
        body = "\n".join(remaining_lines).lstrip("\n")
        new_content = f"{header}\n{body}\n" if body else f"{header}\n"
        file_path.write_text(new_content, encoding="utf-8")
        subprocess.run(["git", "add", path])

    def run(self):
        for path in self._staged_files():
            self._stamp_file(path)


if __name__ == "__main__":
    sys.exit(HeaderStamper().run())
