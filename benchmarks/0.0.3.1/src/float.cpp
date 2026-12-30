#include <cstdio>
int main() {
    double x = 0.25;
    for (long long i = 0; i < 40000000; ++i)
        x = 3.75 * x * (1.0 - x);
    std::printf("%.17g\n", x);
}
