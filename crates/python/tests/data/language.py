# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
#
# What the interpreter must do as CPython does it; language.txt is CPython's output of this file.

import math


class A:
    label = "a"
    count = 0

    def __init__(self, x, *rest, y=2, **more):
        self.x = x
        self.y = y
        self.rest = rest
        self.more = more
        A.count += 1

    def who(self):
        return "A{}".format(self.x)

    @classmethod
    def make(cls, x):
        return cls(x)

    @staticmethod
    def twice(v):
        return v * 2

    @property
    def total(self):
        return self.x + self.y


class Mixin:
    def who(self):
        return "mixed " + super().who()


class B(Mixin, A):
    label = "b"

    def __init__(self, x):
        super().__init__(x, 1, 2, k=3)


b = B.make(5)
print(b.who(), b.label, b.total, b.rest, b.more, A.count, A.twice("ab"), B.__name__, B.twice(4))
print(isinstance(b, A), isinstance(b, (int, Mixin)), issubclass(B, A), isinstance(True, int), isinstance(1, float))
print([c.__name__ for c in B.__mro__[:3]], hasattr(b, "nope"), getattr(b, "nope", 7), getattr(b, "x"))

print(7 // 2, -7 // 2, 7 % 3, -7 % 3, 7 / 2, 2 ** 10, 2 ** -1, 7.5 // 2, -7.5 % 2, 1 << 4, 0xff & 0x0f, 5 | 8, 6 ^ 3, ~5)
print(1 < 2 < 3, 1 < 3 < 2, 1 == 1.0, None is None, not [], "a" in "cat", 3 not in {1, 2}, (1, 2) < (1, 3), {1} <= {1, 2})
print(0 or "x", 0 and "x", None or 0, [] and 1, "y" if [] else "n")
print(1e-5, 1e16, 123456.789, 0.1 + 0.2, 1.0, 1e22, -0.0, float("inf"), 5e-324)
print(round(2.5), round(3.5), round(2.675, 2), round(1234, -2), abs(-3), min(3, 1, 2), max([4, 9, 2]), sum([1, 2, 3.5]))

t = (1, 2, 3, 4, 5)
first, *middle, last = t
print(first, middle, last, t[1:3], t[::-1], t[-2:], t[::2], "hello"[1:-1], "hello"[::-1], [1, 2, 3][5:])
d = dict(a=1, b=2)
d["c"] = 3
d.update({"a": 9}, z=0)
print(d, list(d), d.get("q"), d.get("q", 5), "a" in d, d.pop("b"), len(d), sorted(d.items()), {**d, "n": None})
print({i: i * i for i in range(4)}, [x for x in range(10) if x % 2 if x > 3], sorted({3, 1, 2}), [(i, c) for i, c in enumerate("ab", 1)])
print(list(zip([1, 2, 3], "ab")), list(reversed([1, 2, 3])), any([0, 1]), all([]), list(map(str, [1, 2])))
n = [3, 1, 2]
n.sort(key=lambda v: -v)
n.append(0)
n.insert(1, "i")
n += [8]
print(n, n.index(1), n.count(8), n.pop(), n.pop(0), [1, 2] + [3], [0] * 3, n)

print("{} {:d} {:5.2f}|{:<5}|{:>5}|{:^5}|{:05d}|{:,}|{!r}|{{}}".format("a", 3, 3.14159, "l", "r", "m", 42, 1234567, "q"))
print("{1} {0} {name} {0.x} {d[a]}".format(b, "one", name="n", d=d).replace(repr(b), "B") if False else "{1} {0} {name}".format(1, "one", name="n"))
print("%s %d %.3f %5s|%-5s| %% %r %x" % ("s", 4, 2.0, "ab", "cd", "e", 255), "%d%%" % 50)
print("A b,C".lower(), "a b".upper(), "hello world".title(), " x ".strip(), "a,b,,c".split(","), " a  b ".split(), "a.b.c".rsplit(".", 1))
print("-".join(["a", "b"]), "abcabc".replace("b", "X", 1), "abc".startswith(("x", "ab")), "a/b/c".rpartition("/"), "ab".find("z"), "7".zfill(3))
print(repr("it's"), repr('a"b'), repr("tab\t"), str(None), str(1.5), str([1, "a", None, True]), (1,), ())


def generator(n):
    for i in range(n):
        if i == 2:
            continue
        yield i
    yield from ("x", "y")


print(list(generator(4)), next(generator(1)), sum(i for i in range(5)))


def rows(width):
    made = 0
    last = False
    while True:
        if last is True:
            made += 1
        elif last is None:
            yield None
            return made
        last = yield (width, made)


def careful(n):
    try:
        for i in range(n):
            try:
                got = yield i
                if got == "stop":
                    raise ValueError(i)
            except ValueError as e:
                yield "caught {}".format(e)
                break
        else:
            yield "all"
        result = yield from generator(1)
        yield result
    finally:
        print("cleaned")


ask = rows(3)
print(ask.send(None), ask.send(False), ask.send(True), ask.send(None), next(ask, "end"))
ask = careful(5)
print(next(ask), next(ask), ask.send("stop"), list(ask))
print(list(careful(2)))
print([a for a, _ in zip(careful(1), range(9))])


def closure():
    total = 0

    def add(v):
        nonlocal total
        total += v
        return total

    return add


add = closure()
add(2)
print(add(3), (lambda a, b=2, *c, d, **e: (a, b, c, d, e))(1, d=4, f=5), (lambda *, k: k)(k=1))


def control(v):
    try:
        if v == 0:
            raise ValueError("zero")
        if v == 1:
            return {}["missing"]
        if v == 2:
            return [][3]
        if v == 3:
            return None.nope
        return "fine"
    except (ValueError, IndexError) as ex:
        return type(ex).__name__ + ": " + str(ex)
    except KeyError:
        return "key"
    except Exception as ex:
        return "other " + ex.__class__.__name__
    finally:
        seen.append(v)


seen = []
print([control(i) for i in range(5)], seen)

for i in range(5):
    if i == 3:
        break
else:
    print("never")
while i:
    i -= 1
    if i == 1:
        continue
else:
    print("done", i)


def choose(v):
    match v:
        case 'A' | 'B':
            return "letter"
        case 1:
            return "one"
        case (x, y):
            return x + y
        case None:
            return "none"
        case _ if v == 5:
            return "five"
        case other:
            return other


print([choose(v) for v in ("A", 1, (2, 3), None, 5, 6)])
if (length := len(t)) > 3:
    print("long", length)
print(math.pi, math.sqrt(2.0), math.floor(2.7), math.degrees(math.pi))
x = y = [1]
y.append(2)
del d["a"]
print(x, x is y, x == [1, 2], d, b.__class__.__name__, type(b) is B, type(1), callable(add), callable(1))
a, (b1, c1) = 1, (2, 3)
print(a, b1, c1, "con" "cat", """multi
line""", r"\raw", 'a\
b', 1_000, 0b101, 0o17, not 1 == 2, -2 ** 2)


class Told:
    made = []

    def __init_subclass__(cls, extra=0, **kwargs):
        Told.made.append((cls.__name__, extra))


class Other:
    label = "other"

    def say(self):
        return self.label + self.own


Made = type("Made", (Told, Other), {"own": "!", "twice": lambda self: self.own * 2}, extra=3)
print(Made.__name__, Made.label, Made().say(), Made().twice(), Told.made, issubclass(Made, Other))
print([c.__name__ for c in Made.__bases__], hasattr(Made, "nope"), type(Made()) is Made)


class FromObject(object):
    def __init__(self, n):
        self.n = n


one, other = object(), object()
print(one is one, one is other, one == other, one is None, len({one, other}), FromObject(3).n)
