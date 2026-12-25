#!/usr/bin/env python3
# Copyright (C) 2026 Shirofune Security Co., Ltd.
#
# Unless explicitly acquired and licensed from Licensor under another license, the contents of this
# file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
# allowed by the RPL, and You may not copy or use this file in either source code or executable
# form, except in compliance with the terms and conditions of the RPL.
#
# All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
# OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
# INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
# PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
# and limitations under the RPL.

"""Write the files in synthetic/: history files with the odd and damaged parts that the shells
themselves rarely write, for `parse-file shell-history -f`. Run it again to get the same bytes:

    python3 make_synthetic.py
"""

from pathlib import Path

OUT = Path(__file__).resolve().parent / "synthetic"

FILES = {
    # bash: a comment and a command before the first time stamp, CR LF, lines bash reads as
    # time stamps that are not times, a time stamp without a command, invalid UTF-8, a
    # here-document and a last line without a line feed.
    "edge.bash_history": b"".join(
        [
            b"# a comment typed at the prompt\n",
            b"uptime\n",
            b"\n",
            b"#1798088607\r\n",
            b"ls -la\r\n",
            b"#1 is not a time\n",
            b"whoami\n",
            b"#1798088620\n",
            b"#1798088630\n",
            b"echo \xff\xfe\n",
            b"#0\n",
            b"id\n",
            b"#99999999999999999999\n",
            b"hostname\n",
            b"#5\n",
            b"date\n",
            b"#1798088700\n",
            b"cat <<'EOF' > run.sh\n",
            b"#!/bin/sh\n",
            b"\n",
            b"EOF\n",
            b"#1798088710\n",
            b"tail -c 20 /etc/passwd",
        ]
    ),
    # zsh: a line that starts with ':' but is not EXTENDED_HISTORY, a start time of 0, an octal
    # start time, an old file's finish time, a lone Meta byte, an escaped colon, a NUL, and a
    # last line that ends with a backslash.
    "edge.zsh_history": b"".join(
        [
            b": not an extended line\n",
            b": 1798088800:0;echo first\n",
            b": 0:0;echo zero start\n",
            b": 017:0;echo octal start\n",
            b": 1798088810:1798088815;echo finish time\n",
            b": 1798088820:3;echo \x83\n",
            b"\\: plain with a colon\n",
            b"echo nul\x00byte\n",
            b": 1798088830:0;echo end\\\n",
        ]
    ),
    # fish: escapes, added_when, a time that is not a number, lines fish ignores, YAML marks, an
    # unknown key, paths, a NUL, a cmd line without a colon, an entry without when, and a last
    # line without a line feed.
    "edge.fish_history": b"".join(
        [
            b"- cmd: printf 'a\\\\nb'\\nprintf done\n",
            b"  when: 1798088900\n",
            b"- cmd: ssh analyst@host01\n",
            b"  when: 1798088990\n",
            b"  added_when: 1798088910\n",
            b"- cmd: bad \\t escape\n",
            b"  when: soon\n",
            b"stray text line\n",
            b"---\n",
            b"%YAML 1.2\n",
            b"- cmd: cat notes.txt\n",
            b"  when: 1798089000\n",
            b"  colour: red\n",
            b"  paths:\n",
            b"    - notes.txt\n",
            b"\x00- cmd: corrupted\n",
            b"- cmd no colon\n",
            b"- cmd: no time\n",
            b"- cmd: last\n",
            b"  when: 1798089010",
        ]
    ),
    # libedit: strvis escapes, escapes libedit cannot read, and an empty line.
    "libedit.python_history": b"".join(
        [
            b"_HiStOrY_V2_\n",
            b'print("tab\\011and\\040space")\n',
            b"\\M-f\\M^W\\M-%\n",
            b"bad\\400octal\n",
            b"bad\\Mxmeta\n",
            b"trailing\\\n",
            b"\n",
            b"x\\x41y\n",
        ]
    ),
    # The new Python REPL: a multi-line command that the file ends inside.
    "unfinished.python_history": b"import sys\nfor i in range(2):\r\n    print(i)\r\n",
    # A .python_history with Windows line breaks.
    "crlf.python_history": b"import os\r\nos.listdir('.')\r\n",
    # Node.js 22 on Windows: CR LF between entries, none after the last.
    "crlf.node_repl_history": b".exit\r\n1 + 1\r\nconst a = 1",
    # ksh93: a command run again with r (written, cancelled and followed by the command that
    # ran), a command-number mark, and a last command cut short.
    "edge.sh_history": b"".join(
        [
            b"\x81\x01",
            b"ls\n\x00\x00",
            b"r ls\n\x00\x00",
            b"\x81\x00",
            b"ls\n\x00\x00",
            b"\x82\x00\x00\x00\x04\x00",
            b"whoami\n\x00\x00",
            b"cut sho",
        ]
    ),
    # ksh93 marks ksh does not write: a cancel mark with nothing to cancel and a lone 0x82.
    "marks.sh_history": b"\x81\x01\x81\x00id\n\x00\x00\x82pwd\n\x00",
    # A ksh history version ksh93 does not write, and a file that is only part of the header.
    "version7.sh_history": b"\x81\x07id\n\x00",
    "header-only.sh_history": b"\x81",
    # A command longer than most, and an empty file.
    "long-line.bash_history": b"echo " + b"A" * 70000 + b"\nls\n",
    "empty.bash_history": b"",
    # Names that are not history file names: the content decides.
    "history.log": b": 1798089100:0;echo from a log\n",
    "notes.txt": b"ls\nwhoami\n",
}


def main():
    OUT.mkdir(exist_ok=True)
    for name, data in FILES.items():
        (OUT / name).write_bytes(data)


if __name__ == "__main__":
    main()
