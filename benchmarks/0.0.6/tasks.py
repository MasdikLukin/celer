import sys


def run(task):
    total = 0
    if task == "lookup":
        table = {}
        for i in range(250000):
            table[i] = i * 3
        for i in range(1000000):
            total += table[(i * 7919) % 250000]
    else:
        if task == "append":
            xs = []
            for i in range(3000000):
                xs.append(i % 1009)
        elif task == "reserved":
            xs = [0] * 3000000
            for i in range(3000000):
                xs[i] = i % 1009
        elif task == "squares":
            xs = [i * i for i in range(2000000)]
        for x in xs:
            total += x
    return total


print(run(sys.argv[1]))
