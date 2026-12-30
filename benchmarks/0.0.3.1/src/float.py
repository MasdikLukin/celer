def main():
    x = 0.25
    for i in range(40_000_000):
        x = 3.75 * x * (1.0 - x)
    print(x)
main()
