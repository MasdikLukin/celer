#include <cstdio>
int main() {
    long long x = 17;
    for (long long i = 0; i < 50000000; ++i)
        x = (x * 31 + i) % 1000000007;
    std::printf("%lld\n", x);
}
