// Value types for native math. No heap storage in the arithmetic paths.
#include <algorithm>
#include <array>
#include <cmath>
#include <limits>
namespace cel_nm {
constexpr double pi = 3.14159265358979323846;
inline double divide(double a, double b) {
  if (b == 0)
    fail("Division by zero");
  return a / b;
}
inline double clamp(double x, double a, double b) {
  if (a > b)
    fail("Invalid interval");
  return std::min(std::max(x, a), b);
}
inline double lerp(double a, double b, double t) { return a + (b - a) * t; }
inline double inverse_lerp(double a, double b, double x) {
  if (a == b)
    fail("Empty interval");
  return (x - a) / (b - a);
}
inline double remap(double x, double a, double b, double c, double d) {
  return lerp(c, d, inverse_lerp(a, b, x));
}
inline double smoothstep(double a, double b, double x) {
  auto t = clamp(inverse_lerp(a, b, x), 0, 1);
  return t * t * (3 - 2 * t);
}
inline double smooth_damp(double a, double b, double time, double dt) {
  if (time <= 0 || dt < 0)
    fail("Invalid damping time");
  return lerp(a, b, -std::expm1(-dt / time));
}
inline double move_towards(double a, double b, double step) {
  return a + clamp(b - a, -step, step);
}
inline double wrap(double x, double a, double b) {
  if (b <= a)
    fail("Invalid interval");
  return x - std::floor((x - a) / (b - a)) * (b - a);
}
inline double ping_pong(double x, double n) {
  return n - std::abs(wrap(x, 0, 2 * n) - n);
}
inline bool approximately(double a, double b, double eps = 1e-9) {
  return a == b ||
         (std::isfinite(a) && std::isfinite(b) &&
          std::abs(a - b) <= eps * std::max({1., std::abs(a), std::abs(b)}));
}
template <int N, class T = double> struct V {
  std::array<T, N> d{};
  V() = default;
  template <class... A, typename = std::enable_if_t<sizeof...(A) == N>>
  constexpr V(A... x) : d{T(x)...} {}
  T &operator[](int i) { return d[i]; }
  T operator[](int i) const { return d[i]; }
  bool operator==(const V &b) const { return d == b.d; }
  bool operator!=(const V &b) const { return !(*this == b); }
  template <char op> V combine(V b) const {
    V r;
#if defined(__clang__) && (defined(__aarch64__) || defined(__SSE2__))
    // Use two packed doubles on NEON/SSE2. Only target AVX if enabled by the
    // toolchain.
    if constexpr (std::is_same_v<T, double>) {
#ifdef __AVX__
      constexpr int lanes = N == 4 ? 4 : 2;
#else
      constexpr int lanes = 2;
#endif
      using Pack = double __attribute__((ext_vector_type(lanes)));
      for (int j = 0; j + lanes <= N; j += lanes) {
        Pack x, y, z;
        __builtin_memcpy(&x, d.data() + j, sizeof x);
        __builtin_memcpy(&y, b.d.data() + j, sizeof y);
        if constexpr (op == '+')
          z = x + y;
        else if constexpr (op == '-')
          z = x - y;
        else
          z = x * y;
        __builtin_memcpy(r.d.data() + j, &z, sizeof z);
      }
      if constexpr (N == 3)
        r[2] = op == '+' ? d[2] + b[2] : op == '-' ? d[2] - b[2] : d[2] * b[2];
      return r;
    }
#endif
    for (int i = 0; i < N; i++) {
      if constexpr (std::is_integral_v<T>)
        r[i] = calc<T>(op, d[i], b[i]);
      else if constexpr (op == '+')
        r[i] = d[i] + b[i];
      else if constexpr (op == '-')
        r[i] = d[i] - b[i];
      else
        r[i] = d[i] * b[i];
    }
    return r;
  }
  V operator+(V b) const { return combine<'+'>(b); }
  V operator-(V b) const { return combine<'-'>(b); }
  V operator-() const { return V{} - *this; }
  V operator*(T x) const {
    V b;
    b.d.fill(x);
    return combine<'*'>(b);
  }
  friend V operator*(T x, V a) { return a * x; }
  V operator/(double x) const {
    if (!x)
      fail("Division by zero");
    V r;
    for (int i = 0; i < N; i++)
      r[i] = d[i] / x;
    return r;
  }
  double dot(V b) const {
    double r = 0;
    for (int i = 0; i < N; i++)
      r += double(d[i]) * b[i];
    return r;
  }
  double length_squared() const { return dot(*this); }
  double length() const { return std::sqrt(length_squared()); }
  V normalized() const {
    auto n = length();
    return n ? *this / n : V{};
  }
  double distance_to(V b) const { return (b - *this).length(); }
  V direction_to(V b) const { return (b - *this).normalized(); }
  V lerp(V b, double t) const { return *this + (b - *this) * t; }
  V move_towards(V b, double s) const {
    if (s < 0)
      fail("Negative step");
    auto v = b - *this;
    auto n = v.length();
    return n <= s ? b : *this + v * (s / n);
  }
  V reflect(V n) const { return *this - n * (2 * dot(n)); }
  V clamp(V lo, V hi) const {
    V r;
    for (int i = 0; i < N; i++)
      r[i] = cel_nm::clamp(d[i], lo[i], hi[i]);
    return r;
  }
  V limit_length(double n) const {
    if (n < 0)
      fail("Negative length");
    return length_squared() > n * n ? normalized() * n : *this;
  }
  double angle_to(V b) const {
    double n = length() * b.length();
    return n ? std::acos(cel_nm::clamp(dot(b) / n, -1, 1)) : 0;
  }
  V cross(V b) const {
    return {d[1] * b[2] - d[2] * b[1], d[2] * b[0] - d[0] * b[2],
            d[0] * b[1] - d[1] * b[0]};
  }
  V rotated(double a) const {
    return {d[0] * cos(a) - d[1] * sin(a), d[0] * sin(a) + d[1] * cos(a)};
  }
  V rotated(V axis, double a) const {
    auto u = axis.normalized();
    if (!u.length_squared())
      fail("Zero axis");
    return *this * cos(a) + u.cross(*this) * sin(a) +
           u * (u.dot(*this) * (1 - cos(a)));
  }
  template <int... I> V<sizeof...(I), T> swizzle() const { return {d[I]...}; }
  str show() const {
    str s = std::is_integral_v<T> ? "ivec" : "vec";
    s += char('0' + N);
    s += "(";
    for (int i = 0; i < N; i++) {
      if (i)
        s += ", ";
      s += cel_show(d[i]);
    }
    return s + ")";
  }
};
using vec2 = V<2>;
using vec3 = V<3>;
using vec4 = V<4>;
using ivec2 = V<2, i64>;
using ivec3 = V<3, i64>;
using ivec4 = V<4, i64>;
static_assert(sizeof(vec3) == 24 && sizeof(ivec4) == 32);
template <int N> struct M {
  std::array<V<N>, N> row{};
  bool operator==(const M &b) const { return row == b.row; }
  bool operator!=(const M &b) const { return !(*this == b); }
  static M identity() {
    M m;
    for (int i = 0; i < N; i++)
      m.row[i][i] = 1;
    return m;
  }
  V<N> operator*(V<N> v) const {
    V<N> r;
    for (int i = 0; i < N; i++)
      r[i] = row[i].dot(v);
    return r;
  }
  M operator*(const M &b) const {
    M r;
    for (int i = 0; i < N; i++)
      for (int k = 0; k < N; k++)
        r.row[i] = r.row[i] + b.row[k] * row[i][k];
    return r;
  }
  M transposed() const {
    M r;
    for (int i = 0; i < N; i++)
      for (int j = 0; j < N; j++)
        r.row[j][i] = row[i][j];
    return r;
  }
  // Pivoted Gauss-Jordan reduction. The determinant-only path discards the
  // inverse.
  double reduce(M *out) const {
    auto a = *this;
    double det = 1;
    for (int i = 0; i < N; i++) {
      int p = i;
      for (int k = i + 1; k < N; k++)
        if (std::abs(a.row[k][i]) > std::abs(a.row[p][i]))
          p = k;
      if (p != i) {
        std::swap(a.row[i], a.row[p]);
        if (out)
          std::swap(out->row[i], out->row[p]);
        det = -det;
      }
      double x = a.row[i][i];
      if (!x) {
        if (out)
          fail("Singular matrix");
        return 0;
      }
      det *= x;
      a.row[i] = a.row[i] / x;
      if (out)
        out->row[i] = out->row[i] / x;
      for (int j = 0; j < N; j++)
        if (j != i) {
          double f = a.row[j][i];
          a.row[j] = a.row[j] - a.row[i] * f;
          if (out)
            out->row[j] = out->row[j] - out->row[i] * f;
        }
    }
    return det;
  }
  double determinant() const { return reduce(nullptr); }
  M inverse() const {
    auto r = identity();
    reduce(&r);
    return r;
  }
  static M translate(V<N - 1> v) {
    auto r = identity();
    for (int i = 0; i < N - 1; i++)
      r.row[i][N - 1] = v[i];
    return r;
  }
  static M scale(V<N - 1> v) {
    auto r = identity();
    for (int i = 0; i < N - 1; i++)
      r.row[i][i] = v[i];
    return r;
  }
  static M turn(double a, int i, int j) {
    auto r = identity();
    r.row[i][i] = r.row[j][j] = cos(a);
    r.row[i][j] = -sin(a);
    r.row[j][i] = sin(a);
    return r;
  }
  static M rotate(double a) { return turn(a, 0, 1); }
  static M rotate_x(double a) { return turn(a, 1, 2); }
  static M rotate_y(double a) { return turn(a, 2, 0); }
  static M rotate_z(double a) { return rotate(a); }
  static M perspective(double f, double aspect, double n, double z) {
    if (!(f > 0 && f < pi && aspect > 0 && n > 0 && z > n))
      fail("Invalid perspective");
    M m;
    double k = 1 / tan(f / 2);
    m.row[0][0] = k / aspect;
    m.row[1][1] = k;
    m.row[2][2] = (z + n) / (n - z);
    m.row[2][3] = 2 * z * n / (n - z);
    m.row[3][2] = -1;
    return m;
  }
  static M orthographic(double l, double r, double b, double t, double n,
                        double f) {
    if (l == r || b == t || n == f)
      fail("Empty volume");
    auto m = identity();
    m.row[0] = {2 / (r - l), 0, 0, -(r + l) / (r - l)};
    m.row[1] = {0, 2 / (t - b), 0, -(t + b) / (t - b)};
    m.row[2] = {0, 0, -2 / (f - n), -(f + n) / (f - n)};
    return m;
  }
  static M look_at(vec3 eye, vec3 target, vec3 up) {
    auto z = (eye - target).normalized(), x = up.cross(z).normalized(),
         y = z.cross(x);
    if (!x.length_squared())
      fail("Invalid camera basis");
    M m = identity();
    m.row[0] = {x[0], x[1], x[2], -x.dot(eye)};
    m.row[1] = {y[0], y[1], y[2], -y.dot(eye)};
    m.row[2] = {z[0], z[1], z[2], -z.dot(eye)};
    return m;
  }
  V<N - 1> transform(V<N - 1> v) const {
    V<N> p;
    for (int i = 0; i < N - 1; i++)
      p[i] = v[i];
    p[N - 1] = 1;
    auto q = *this * p;
    if (!q[N - 1])
      fail("Point at infinity");
    for (int i = 0; i < N - 1; i++)
      v[i] = q[i] / q[N - 1];
    return v;
  }
  str show() const {
    str s = "[";
    for (int i = 0; i < N; i++) {
      if (i)
        s += ", ";
      s += row[i].show();
    }
    return s + "]";
  }
};
using mat2 = M<2>;
using mat3 = M<3>;
using mat4 = M<4>;
struct quat {
  vec4 q{0, 0, 0, 1};
  bool operator==(quat b) const { return q == b.q; }
  bool operator!=(quat b) const { return q != b.q; }
  static quat euler(double x, double y, double z) {
    double a = cos(x / 2), b = sin(x / 2), c = cos(y / 2), d = sin(y / 2),
           e = cos(z / 2), f = sin(z / 2);
    return {{b * c * e - a * d * f, a * d * e + b * c * f,
             a * c * f - b * d * e, a * c * e + b * d * f}};
  }
  static quat look_at(vec3 v) {
    if (!v.length_squared())
      fail("Zero direction");
    return euler(atan2(v[1], hypot(v[0], v[2])), atan2(-v[0], -v[2]), 0);
  }
  quat slerp(quat b, double t) const {
    auto v = b.q;
    double d = q.dot(v);
    if (d < 0) {
      d = -d;
      v = -v;
    }
    if (d > 0.9995)
      return {q.lerp(v, t).normalized()};
    double a = acos(d);
    return {(q * sin((1 - t) * a) + v * sin(t * a)) / sin(a)};
  }
  vec3 rotate(vec3 v) const {
    vec3 u = q.swizzle<0, 1, 2>();
    auto t = u.cross(v) * 2;
    return v + t * q[3] + u.cross(t);
  }
  str show() const { return "quat" + q.show().substr(4); }
};
struct color {
  double r = 0, g = 0, b = 0, a = 1;
  bool operator==(color c) const {
    return r == c.r && g == c.g && b == c.b && a == c.a;
  }
  bool operator!=(color c) const { return !(*this == c); }
  static i64 byte(double x) { return i64(std::round(clamp(x, 0, 1) * 255)); }
  i64 packed() const {
    return (1LL << 32) | (byte(a) << 24) | (byte(r) << 16) | (byte(g) << 8) |
           byte(b);
  }
  color with_alpha(double v) const { return {r, g, b, clamp(v, 0, 1)}; }
  color mix(color c, double t) const {
    return {lerp(r, c.r, t), lerp(g, c.g, t), lerp(b, c.b, t), lerp(a, c.a, t)};
  }
  color lighter(double t) const { return mix({1, 1, 1, a}, t); }
  color darker(double t) const { return mix({0, 0, 0, a}, t); }
  color inverted() const { return {1 - r, 1 - g, 1 - b, a}; }
  str to_hex() const {
    str s = "#";
    for (auto x : {r, g, b, a}) {
      auto n = byte(x);
      s += "0123456789ABCDEF"[n >> 4];
      s += "0123456789ABCDEF"[n & 15];
    }
    if (byte(a) == 255)
      s.resize(7);
    return s;
  }
  str show() const { return to_hex(); }
};
inline color rgba(i64 r, i64 g, i64 b, double a) {
  return {clamp(r / 255., 0, 1), clamp(g / 255., 0, 1), clamp(b / 255., 0, 1),
          clamp(a, 0, 1)};
}
inline color rgb(i64 r, i64 g, i64 b) { return rgba(r, g, b, 1); }
inline color hex(const str &s) {
  if ((s.size() != 7 && s.size() != 9) || s[0] != '#')
    fail("Expected #RRGGBB or #RRGGBBAA");
  unsigned v = 0;
  for (size_t i = 1; i < s.size(); i++) {
    int c = s[i];
    if (c >= 'a' && c <= 'f')
      c -= 32;
    if (c >= '0' && c <= '9')
      c -= '0';
    else if (c >= 'A' && c <= 'F')
      c -= 'A' - 10;
    else
      fail("Invalid hex color");
    v = v * 16 + c;
  }
  if (s.size() == 7)
    v = v * 256 + 255;
  return rgba(v >> 24, (v >> 16) & 255, (v >> 8) & 255, (v & 255) / 255.);
}
inline color hsv(double h, double s, double v) {
  h = wrap(h, 0, 360) / 60;
  s = clamp(s, 0, 1);
  v = clamp(v, 0, 1);
  auto f = [&](double n) {
    auto k = fmod(n + h, 6.);
    return v * (1 - s * clamp(std::min(k, 4 - k), 0, 1));
  };
  return {f(5), f(3), f(1), 1};
}
inline color hsl(double h, double s, double l) {
  l = clamp(l, 0, 1);
  double v = l + clamp(s, 0, 1) * std::min(l, 1 - l);
  return hsv(h, v ? 2 * (1 - l / v) : 0, v);
}
template <int N> struct Bounds {
  V<N> lo, hi;
  bool contains(V<N> p) const {
    for (int i = 0; i < N; i++)
      if (p[i] < lo[i] || p[i] > hi[i])
        return false;
    return true;
  }
  bool intersects(Bounds b) const {
    for (int i = 0; i < N; i++)
      if (hi[i] < b.lo[i] || b.hi[i] < lo[i])
        return false;
    return true;
  }
  str show() const { return lo.show() + ".." + hi.show(); }
};
using Rect = Bounds<2>;
using AABB = Bounds<3>;
inline Rect rect(double x, double y, double w, double h) {
  return {{x, y}, {x + w, y + h}};
}
template <int N> struct Ball {
  V<N> center;
  double radius;
  bool contains(V<N> p) const {
    return (center - p).length_squared() <= radius * radius;
  }
  bool intersects(Ball b) const {
    return (center - b.center).length_squared() <=
           square_radius(radius + b.radius);
  }
  static double square_radius(double r) { return r * r; }
  str show() const { return center.show() + " r=" + cel_show(radius); }
};
using Circle = Ball<2>;
using Sphere = Ball<3>;
struct Ray {
  vec3 origin, dir;
  vec3 at(double t) const { return origin + dir * t; }
  str show() const { return origin.show() + " -> " + dir.show(); }
};
struct Plane {
  vec3 normal;
  double offset;
  double distance_to(vec3 v) const {
    return divide(normal.dot(v) + offset, normal.length());
  }
  str show() const { return normal.show() + " d=" + cel_show(offset); }
};
using Transform2D = mat3;
using Transform3D = mat4;
template <class T> T check(T x, T lo, T hi) {
  if (!(x >= lo && x <= hi))
    fail("Value outside declared range");
  return x;
}
template <unsigned char... C> struct Q {
  double v;
  str show() const {
    char buf[64];
    auto end = std::to_chars(buf, buf + sizeof(buf), v,
                             std::chars_format::general, 15);
    return str(buf, end.ptr) + " " + str{char(C)...};
  }
  bool operator==(Q b) const { return v == b.v; }
  bool operator!=(Q b) const { return v != b.v; }
  bool operator<(Q b) const { return v < b.v; }
  bool operator>(Q b) const { return v > b.v; }
  bool operator<=(Q b) const { return v <= b.v; }
  bool operator>=(Q b) const { return v >= b.v; }
};
} // namespace cel_nm
