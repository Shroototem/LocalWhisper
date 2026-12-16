#!/usr/bin/env python3
"""Cuts the Vulkan and SPIR-V headers down to the declarations that ggml's GPU code refers to.

    trim.py FULL_INCLUDE_FOLDER GPU_CODE_FOLDER TARGET_INCLUDE_FOLDER

Run it again on the full headers (Vulkan-Headers, SPIRV-Headers) after updating llama.cpp.
"""
import re
import sys
from pathlib import Path

FILES = ["vulkan/" + n for n in (
    "vk_platform.h vulkan.h vulkan_core.h vulkan.hpp vulkan_hpp_macros.hpp vulkan_enums.hpp "
    "vulkan_to_string.hpp vulkan_handles.hpp vulkan_structs.hpp vulkan_funcs.hpp").split()]
FILES.append("spirv/unified1/spirv.hpp")
WHOLE = {"vk_platform.h", "vulkan_hpp_macros.hpp"}
# The GPU code is built as C++17, for Linux, without these options of the headers.
OFF = re.compile(r"VK_USE_PLATFORM_\w+|VK_ENABLE_BETA_EXTENSIONS|VK_NO_PROTOTYPES|VK_ONLY_EXPORTED_PROTOTYPES"
                 r"|VULKAN_HPP_(USE_REFLECT|CXX_MODULE|NO_CONSTRUCTORS|NO_(STRUCT|UNION)_(CONSTRUCTORS|SETTERS)"
                 r"|NO_SETTERS|DISABLE_ENHANCED_MODE|NO_EXCEPTIONS|HAS_SPACESHIP_OPERATOR|SUPPORT_SPAN"
                 r"|HANDLES_MOVE_EXCHANGE|EXPECTED|UNEXPECTED)|SPV_ENABLE_UTILITY_CODE|_WIN32|__APPLE__|__QNX__|__Fuchsia__")
ON = {"__unix__", "VULKAN_HPP_NO_SMART_HANDLE", "VULKAN_HPP_HAS_UNRESTRICTED_UNIONS", "__cplusplus"}
# The types whose values the GPU code turns into text.
TEXT = {"Result", "QueueFlags", "QueueFlagBits", "MemoryPropertyFlags", "MemoryPropertyFlagBits", "ComponentTypeKHR", "ScopeKHR"}
WORD = re.compile(r"[A-Za-z_]\w*")
NOISE = re.compile(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])+\'', re.S)


def code(text):
    return NOISE.sub(" ", text)


def known(condition):
    """Whether a condition holds, or None if that is not known here."""
    c = code(condition)
    c = re.sub(r"defined\s*\(\s*(\w+)\s*\)", lambda m: "0" if OFF.fullmatch(m[1]) else "1" if m[1] in ON else m[0], c)
    c = re.sub(r"\bVULKAN_HPP_CPP_VERSION\b", "17", c)
    if re.search(r"[A-Za-z_]", c):
        for part in (p.strip() for p in c.split("&&")):
            if part == "0":
                return False
        return True if "||" in c and "&&" not in c and re.search(r"\b1\b", c) else None
    return bool(eval(c.replace("&&", " and ").replace("||", " or ").replace("!", " not ").replace(" not =", "!=")))


def resolve(text):
    """Take out the branches of #if that are known."""
    out, stack = [], []  # per #if: [decided, live before, live now, a branch was taken]
    live = True
    for line in text.split("\n"):
        m = re.match(r"\s*#\s*(ifdef|ifndef|if|elif|else|endif)\b(.*)", line)
        if not m:
            if live:
                out.append(line)
            continue
        kind, rest = m[1], m[2]
        if kind.startswith("if"):
            name = code(rest).strip()
            value = known({"ifdef": f"defined({name})", "ifndef": f"!defined({name})"}.get(kind, rest)) if live else False
            stack.append([value is not None, live, value])
            if live and value is None:
                out.append(line)
            live = live and value is not False
        elif not stack[-1][0]:
            if stack[-1][1]:
                out.append(line)
                live = True
            if kind == "endif":
                stack.pop()
        elif kind == "endif":
            live = stack.pop()[1]
        elif kind == "else":
            live = stack[-1][1] and not stack[-1][2]
        else:
            value = known(rest)
            assert value is not None or stack[-1][2], line
            live = stack[-1][1] and not stack[-1][2] and value
            stack[-1][2] = stack[-1][2] or value
    return "\n".join(out)


class Item:
    """A declaration. `names`: kept when one of them is needed. `needs`: kept when all are."""

    def __init__(self, text, parent=None):
        self.text, self.parent, self.kids = text, parent, []
        self.head = self.foot = ""
        self.names, self.needs, self.kept = None, None, False

    def walk(self):
        yield self
        for kid in self.kids:
            yield from kid.walk()


def split(text):
    """The declarations of a block, each with the comments in front of it."""
    lines, start, depth, body = text.split("\n"), 0, 0, False
    codes = code(text.replace("\\\n", "\\\x00")).split("\n")
    if len(codes) != len(lines):  # a comment over several lines: blank it in place
        blank = re.sub(r"/\*.*?\*/", lambda m: "\n" * m[0].count("\n"), text, flags=re.S)
        codes = [code(l) for l in blank.split("\n")]
    items = []
    for i, c in enumerate(codes):
        c = c.strip()
        if c.startswith("#") and depth == 0 and not body:
            if not c.endswith("\\"):
                items.append("\n".join(lines[start:i + 1]))
                start = i + 1
            else:
                body = "macro"
            continue
        if body == "macro":
            if not c.endswith("\\"):
                items.append("\n".join(lines[start:i + 1]))
                start, body = i + 1, False
            continue
        if not c:
            continue
        depth += sum(c.count(x) for x in "({[") - sum(c.count(x) for x in ")}]")
        body = True
        following = next((n.strip() for n in codes[i + 1:] if n.strip()), "")
        ends = c[-1] in ";}" or c.startswith(("DECLARE_", "VK_DEFINE_")) or re.fullmatch(r"(public|private|protected):", c)
        if depth == 0 and ends and not following.startswith((",", "{", ":")):
            items.append("\n".join(lines[start:i + 1]))
            start, body = i + 1, False
    rest = "\n".join(lines[start:])
    assert not body, rest[:300]
    return items, rest


def without_template(c):
    c = c.strip()
    while c.startswith("template"):
        depth = 0
        for i, ch in enumerate(c):
            if ch == "<" and c[i - 1] != "<":
                depth += 1
            elif ch == ">" and c[i - 1] not in "-=":
                depth -= 1
                if depth == 0:
                    break
        c = c[i + 1:].strip()
    return c


def function(c):
    """The name in front of the parameters."""
    for m in re.finditer(r"([A-Za-z_]\w*)\s*\(", c):
        if not re.fullmatch(r"VULKAN_HPP_\w+|VKAPI_\w+|decltype|noexcept|typename|requires|alignas|if|for|while", m[1]):
            return m[1]


def build(item, kind, owner=""):
    """Sort an item in, and take apart what is worth it."""
    c = code(item.text)
    if c.strip().startswith("#"):
        if "vk_video/" in item.text:
            item.needs = {"never"}
        m = re.match(r"\s*#\s*define\s+(\w+)", c)
        if m and not m[1].endswith("_HPP") and m[1] not in ("VULKAN_CORE_H_",):
            item.names = {m[1]}
        return
    special = re.match(r"\s*template\s*<\s*>", c)
    bare = without_template(c)
    if re.match(r"(VULKAN_HPP_EXPORT\s+)?namespace\b[^;]*\{|extern\s*\{", bare):
        return nest(item, "namespace")
    m = re.match(r"(?:typedef\s+)?(struct|class|union|enum(?:\s+class)?)\s+(?:alignas\([^)]*\)\s*)?(\w+)", bare)
    if m:
        if special:
            key = bare[:bare.find("{")] if "{" in bare else bare
            item.needs = set(WORD.findall(bare if m[2] == "CppType" else key[m.end():]))
        elif kind != "class":
            item.names = {m[2]}
        if m[1].startswith("enum"):
            return nest(item, "enum") if kind != "class" else None
        if "{" in bare and not bare.startswith("typedef") and not special:
            return nest(item, "class", m[2])
        return
    if kind == "init":
        m = re.match(r"(?:if\s*\(\s*!\s*\w+\s*\)\s*)?(vk\w+)\s*=", bare)
        item.names = {m[1]} if m else None
        return
    if re.fullmatch(r"\w+:", bare) or bare.startswith(("using namespace", "friend")):
        return
    if m := re.match(r"(?:DECLARE_IS_DISPATCHED|VK_DEFINE_\w*HANDLE)\s*\(\s*(\w+)", bare):
        item.names = {m[1]}
    elif bare.startswith("static_assert"):
        item.needs = set(WORD.findall(bare))
    elif m := re.match(r"using\s+(\w+)\s*=", bare):
        item.names = {m[1]} if kind != "class" else None
    elif bare.startswith("typedef"):
        m = re.search(r"\*\s*(\w+)\s*\)\s*\(", bare)
        item.names = {m[1] if m else WORD.findall(bare)[-1]}
    elif re.search(r"\boperator\b", bare.split("{")[0]):
        if kind == "namespace":
            item.needs = set(WORD.findall(re.split(r"[;{]", bare)[0]))
    else:
        before = re.split(r"=|;|\{", bare)[0]
        name = function(before)
        if name is None:
            if kind == "namespace" or owner.startswith("DispatchLoaderDynamic") and before.startswith("PFN_"):
                item.names = {WORD.findall(before)[-1]}
        elif name != owner and "~" not in before:
            item.names = {name}
            m = re.search(r"(\w+)(?:<[^>]*>)?::" + name, before)
            if m and kind == "namespace":
                item.needs = {m[1]}
            if name in ("to_string", "to_hex_string"):  # one per type
                item.needs = {"never"} if not TEXT & set(WORD.findall(before)) else None
            if name == "init" and "{" in bare:
                nest(item, "init")
                item.names = {"init"}


def nest(item, kind, owner=""):
    blank = NOISE.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), item.text)
    if kind == "class":  # not a brace in front of it
        a = blank.index("{", re.search(r"(struct|class|union)\s+" + owner + r"\b", blank).end())
    elif kind == "init":
        a = blank.index("{", blank.index(")"))
    else:
        a = blank.index("{")
    z = blank.rindex("}")
    item.head, inner, item.foot = item.text[:a + 1], item.text[a + 1:z], item.text[z:]
    if kind == "enum":
        parts, at = [], 0
        blanked = blank[a + 1:z]
        for m in re.finditer(",", blanked):
            parts.append(inner[at:m.end()])
            at = m.end()
        if blanked[at:].strip():
            parts.append(inner[at:].rstrip() + ",")
        for part in parts:
            kid = Item(part, item)
            m = WORD.search(code(part))
            if m and not m[0].endswith("_MAX_ENUM"):
                kid.names = {m[0]}
            item.kids.append(kid)
        if not re.search(r"enum\s+class", blank):  # its values can be used without its name
            item.names = item.names.union(*(k.names or () for k in item.kids))
        item.foot = "\n" + re.match(r"\s*", item.head.split("\n")[-1])[0] + item.foot
        return
    parts, rest = split(inner)
    item.foot = "\n" + rest.lstrip("\n") + item.foot
    for part in parts:
        kid = Item(part, item)
        build(kid, kind, owner)
        item.kids.append(kid)


def main(full, gpu_code, target):
    tops = {}
    for name in FILES:
        text = (full / name).read_text()
        top = tops[name] = Item("")
        if Path(name).name in WHOLE:
            top.text = text
            continue
        parts, top.foot = split(resolve(text))
        for part in parts:
            kid = Item(part, top)
            build(kid, "namespace")
            top.kids.append(kid)
    items = [i for top in tops.values() for i in top.walk()]
    managed = {n for i in items if i.names for n in i.names} | {"never"}
    for i in items:
        i.needs = i.needs and i.needs & managed
    wanted = set()
    for file in [*gpu_code.glob("*.cpp"), *gpu_code.glob("*.h"), full / "vulkan/vulkan_hpp_macros.hpp"]:
        wanted |= set(WORD.findall(code(file.read_text())))
    tokens = {i: set(WORD.findall(code(i.head if i.kids else i.text))) for i in items}
    more = True
    while more:
        more = False
        for i in items:
            if i.kept or i.parent and not i.parent.kept:
                continue
            if i.names and not i.names & wanted or i.needs and not i.needs <= wanted:
                continue
            i.kept = more = True
            wanted |= tokens[i]

    def show(i):
        if not i.kids:
            return i.text if not i.head else i.head + i.foot
        kids = [show(k) for k in i.kids if k.kept]
        return i.head + ("" if not i.head or kids and kids[0].startswith("\n") else "\n") + "\n".join(kids) + i.foot

    for name, top in tops.items():
        text = show(top)
        text = re.sub(r"(?m)^\s*//=+.*\n", "", text)  # headings of sections
        for _ in range(3):  # what is left empty
            text = re.sub(r"(?m)^\s*#\s*(?:if|ifdef|ifndef)\b.*\n\s*#\s*endif.*\n", "", text)
            text = re.sub(r"(?m)^\s*namespace \w+\n\s*\{\s*\}.*\n", "", text)
        text = re.sub(r"[ \t]+\n", "\n", text)
        text = re.sub(r"\n{3,}", "\n\n", text).strip() + "\n"
        (target / name).parent.mkdir(parents=True, exist_ok=True)
        (target / name).write_text(text)
        print(f"{len(text.splitlines()):7} of {len((full / name).read_text().splitlines()):7} lines: {name}")


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
