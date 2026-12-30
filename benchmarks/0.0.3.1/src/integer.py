def main():
    x = 17
    for i in range(50_000_000):
        x = (x * 31 + i) % 1_000_000_007
    print(x)
main()
