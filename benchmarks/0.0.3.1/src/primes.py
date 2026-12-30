def main():
    count = 0
    for n in range(2, 1_000_001):
        d = 2
        while d * d <= n:
            if n % d == 0:
                break
            d += 1
        if d * d > n:
            count += 1
    print(count)
main()
