#include <cstdio>
int main() {
    unsigned long long x = 17;
    for (unsigned long long i = 0; i < 50000000; ++i)
        x = (x * 31 + i) % 1000000007;
    std::printf("%llu\n", x);
}
