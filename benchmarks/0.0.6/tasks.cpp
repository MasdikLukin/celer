#include <cstdio>
#include <vector>
#include <unordered_map>
using Int = long long;
int main(){
    Int total = 0;
#if defined(LOOKUP)
    std::unordered_map<Int, Int> table;
    for (Int i=0; i<250000; ++i) table[i]=i*3;
    for (Int i=0; i<1000000; ++i) total+=table.at((i*7919)%250000);
#else
    std::vector<Int> xs;
#if defined(SQUARES)
    xs.reserve(2000000);
    for (Int i=0; i<2000000; ++i) xs.push_back(i*i);
#else
#if defined(RESERVED)
    xs.reserve(3000000);
#endif
    for (Int i=0; i<3000000; ++i) xs.push_back(i%1009);
#endif
    for (auto x:xs) total+=x;
#endif
    std::printf("%lld\n",total);
}
