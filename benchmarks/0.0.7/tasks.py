import sys
from dataclasses import dataclass


@dataclass(slots=True)
class Point:
    x: int
    y: int

    def norm2(self):
        return self.x * self.x + self.y * self.y


@dataclass(slots=True)
class Move:
    x: int
    y: int


@dataclass(slots=True)
class Add:
    n: int


class Skip:
    __slots__ = ()


SKIP = Skip()


def event(i):
    if i % 5 == 0:
        return SKIP
    if i % 2 == 0:
        return Move(i, i % 37)
    return Add(i)


def main():
    total = 0
    if sys.argv[1] == "points":
        points = [Point(i % 1009, i % 257) for i in range(2000000)]
        for p in points:
            total += p.norm2()
    else:
        events = [event(i) for i in range(1000000)]
        for e in events:
            match e:
                case Move(x, y):
                    total += x + y
                case Add(n):
                    total += n
                case Skip():
                    pass
    print(total)


main()
