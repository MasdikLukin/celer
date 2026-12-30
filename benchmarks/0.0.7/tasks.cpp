#include <cstdio>
#include <vector>
#include <variant>
using Int = long long;
struct Point {
    Int x, y;
    Int norm2() const { return x*x + y*y; }
};
struct Move { Int x, y; };
struct Add { Int n; };
struct Skip {};
using Event = std::variant<Move, Add, Skip>;
Event event(Int i) {
    if (i%5 == 0) return Skip{};
    if (i%2 == 0) return Move{i, i%37};
    return Add{i};
}
int main() {
    Int total = 0;
#ifdef POINTS
    std::vector<Point> points;
    points.reserve(2000000);
    for (Int i=0; i<2000000; ++i) points.push_back({i%1009, i%257});
    for (auto p:points) total += p.norm2();
#else
    std::vector<Event> events;
    events.reserve(1000000);
    for (Int i=0; i<1000000; ++i) events.push_back(event(i));
    for (const auto& e:events) {
        switch (e.index()) {
            case 0: total += std::get<Move>(e).x + std::get<Move>(e).y; break;
            case 1: total += std::get<Add>(e).n; break;
            default: break;
        }
    }
#endif
    std::printf("%lld\n", total);
}
