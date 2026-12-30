#include <cstdio>
int main() {
    long long count = 0;
    for (long long n = 2; n <= 1000000; ++n) {
        long long d = 2;
        while (d * d <= n) {
            if (n % d == 0) break;
            ++d;
        }
        if (d * d > n) ++count;
    }
    std::printf("%lld\n", count);
}
