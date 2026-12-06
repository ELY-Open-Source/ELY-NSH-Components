"""Names vulture cannot see used, given to it beside the repository's Python files."""

from vulture.whitelist_utils import Whitelist

handler = Whitelist()
handler.log_message  # http.server calls it on tools/bench/web.py's Quiet
