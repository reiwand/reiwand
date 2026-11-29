import re
import subprocess
import sys

SPECS = ("*.rs", "*.qml", "*.kt", "*.wgsl", "*.sh")
SHELL_WORD_ENDS = " \t\n;&|(){}"
REGEX_STARTS = "(,=:[!&|?{};"
HEREDOC = re.compile(r"<<(-?)\s*([\"']?)([A-Za-z_][A-Za-z_0-9]*)\2")
RAW_STRING = re.compile(r"b?r(#*)\"")
CHAR = re.compile(r"'(\\.[^']*|[^\\'])'")


def skip_quoted(src, i, quote):
    n = len(src)
    j = i + 1
    while j < n and src[j] != quote and src[j] != "\n":
        j += 2 if src[j] == "\\" else 1
    return j + 1


def skip_block(src, i, nested):
    n = len(src)
    depth = 1
    j = i + 2
    while j < n and depth:
        if nested and src.startswith("/*", j):
            depth += 1
            j += 2
        elif src.startswith("*/", j):
            depth -= 1
            j += 2
        else:
            j += 1
    return j


def skip_regex(src, i):
    n = len(src)
    j = i + 1
    in_class = False
    while j < n and src[j] != "\n" and (in_class or src[j] != "/"):
        if src[j] == "\\":
            j += 2
            continue
        if src[j] == "[":
            in_class = True
        elif src[j] == "]":
            in_class = False
        j += 1
    return j + 1


def starts_regex(src, i):
    k = i - 1
    while k >= 0 and src[k] in " \t":
        k -= 1
    word = re.search(r"[A-Za-z_]+$", src[max(0, k - 8) : k + 1])
    return k < 0 or src[k] in REGEX_STARTS or bool(word and word.group(0) == "return")


def c_like(src, ext):
    n = len(src)
    i = 0
    found = []
    quotes = {"rs": "\"", "qml": "\"'`", "kt": "\"'", "wgsl": ""}[ext]
    nested = ext in ("rs", "kt", "wgsl")
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            found.append(i)
            i = j
        elif src.startswith("/*", i):
            found.append(i)
            i = skip_block(src, i, nested)
        elif ext == "rs" and RAW_STRING.match(src, i) and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")):
            m = RAW_STRING.match(src, i)
            end = '"' + m.group(1)
            j = src.find(end, m.end())
            i = n if j < 0 else j + len(end)
        elif ext == "kt" and src.startswith('"""', i):
            j = src.find('"""', i + 3)
            i = n if j < 0 else j + 3
        elif ext == "rs" and c == "'":
            m = CHAR.match(src, i)
            i = m.end() if m else i + 1
        elif ext == "qml" and c == "/" and starts_regex(src, i):
            i = skip_regex(src, i)
        elif c in quotes:
            i = skip_quoted(src, i, c)
        else:
            i += 1
    return found


def shell(src):
    n = len(src)
    i = 0
    found = []
    pending = []
    prev = " "
    while i < n:
        c = src[i]
        if c == "\n":
            i += 1
            while pending:
                tag, dash = pending.pop(0)
                while i < n:
                    j = src.find("\n", i)
                    j = n if j < 0 else j
                    line = src[i:j]
                    i = j + 1
                    if (line.strip() if dash else line) == tag:
                        break
            prev = "\n"
        elif c == "\\":
            i += 2
            prev = "x"
        elif c == "'":
            j = src.find("'", i + 1)
            i = n if j < 0 else j + 1
            prev = "x"
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            i = j + 1
            prev = "x"
        elif c == "$" and src.startswith("${#", i):
            i += 3
            prev = "x"
        elif c == "$" and src.startswith("$#", i):
            i += 2
            prev = "x"
        elif c == "#" and prev in SHELL_WORD_ENDS:
            j = src.find("\n", i)
            j = n if j < 0 else j
            text = src[i:j]
            if not (i == 0 and text.startswith("#!")) and not text.startswith("# shellcheck"):
                found.append(i)
            i = j
        elif src.startswith("<<", i) and not src.startswith("<<<", i) and HEREDOC.match(src, i):
            m = HEREDOC.match(src, i)
            pending.append((m.group(3), m.group(1) == "-"))
            i = m.end()
            prev = "x"
        else:
            prev = c
            i += 1
    return found


def comments(path, src):
    ext = path.rsplit(".", 1)[-1]
    return shell(src) if ext == "sh" else c_like(src, ext)


def tracked():
    args = ["git", "ls-files", *SPECS, ":!:vendor/"]
    return subprocess.check_output(args, text=True).split()


def main():
    bad = 0
    for path in tracked():
        with open(path, encoding="utf-8") as handle:
            src = handle.read()
        for at in comments(path, src):
            print(f"{path}:{src.count(chr(10), 0, at) + 1}: comment", file=sys.stderr)
            bad += 1
    if bad:
        print(f"{bad} comments: move what they explain to docs/development/notes", file=sys.stderr)
        sys.exit(1)


main()
