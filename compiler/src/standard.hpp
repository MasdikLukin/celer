#include <chrono>
#include <thread>
#include <ctime>
#include <random>
#include <filesystem>
#if CELER_REGEX
#include <regex>
#endif
#ifdef _WIN32
#include <process.h>
#else
#include <unistd.h>
#endif
namespace IO {
using Clock=std::chrono::steady_clock;
struct Timer{
    Clock::time_point start=Clock::now();
    str show()const{return "Timer";}
    bool operator==(const Timer& t)const{return start==t.start;}
    bool operator!=(const Timer& t)const{return !(*this==t);}
};
inline Timer time_start(){return {};}
inline double time_Timer_seconds(const Timer& t){return std::chrono::duration<double>(Clock::now()-t.start).count();}
inline double time_Timer_ms(const Timer& t){return time_Timer_seconds(t)*1000;}
inline double time_now(){return std::chrono::duration<double>(std::chrono::system_clock::now().time_since_epoch()).count();}
inline void time_sleep(double s){if(!(s>=0&&s<=1e8))fail("Invalid delay");std::this_thread::sleep_for(std::chrono::duration<double>(s));}
inline auto& engine(){static thread_local std::mt19937_64 e(std::random_device{}());return e;}
inline void random_seed(i64 seed){engine().seed(seed);}
inline i64 random_int(i64 a,i64 b){if(a>b)fail("Invalid range");return std::uniform_int_distribution<i64>(a,b)(engine());}
inline double random_float(){return std::generate_canonical<double,53>(engine());}
template<class T>T random_choice(const cel_list<T>& xs){return xs.at(random_int(0,xs.size()-1));}
inline str datetime_format(double sec,const str& fmt){
    if(!(sec>=0&&sec<253402300800.))fail("Invalid timestamp");
    auto t=std::time_t(sec);auto tm=std::localtime(&t);char buf[4096];
    if(!tm||!std::strftime(buf,sizeof buf,fmt.c_str(),tm))fail("Invalid date format");return buf;
}
inline str datetime_now(){return datetime_format(time_now(),"%Y-%m-%d %H:%M:%S");}
inline str os_name(){
#ifdef _WIN32
return "windows";
#elif defined(__APPLE__)
return "macos";
#else
return "linux";
#endif
}
inline i64 os_pid(){
#ifdef _WIN32
return _getpid();
#else
return getpid();
#endif
}
inline str os_cwd(){return std::filesystem::current_path().string();}
inline str os_env(const str& key){auto v=std::getenv(key.c_str());return v?v:"";}
#if CELER_REGEX
inline const std::regex& pattern(const str& p){
    static thread_local std::optional<std::pair<str,std::regex>> last;
    if(!last||last->first!=p)last.emplace(p,std::regex(p));
    return last->second;
}
inline bool regex_matches(const str& p,const str& s){return std::regex_match(s,pattern(p));}
inline bool regex_search(const str& p,const str& s){return std::regex_search(s,pattern(p));}
inline str regex_replace(const str& p,const str& s,const str& r){return std::regex_replace(s,pattern(p),r);}
#endif
inline i64 color_rgb(i64 r,i64 g,i64 b){
    auto ch=[](i64 x){return std::clamp<i64>(x,0,255);};
    return ch(r)<<16|ch(g)<<8|ch(b);
}
inline str color_hex(i64 v){char b[8];snprintf(b,8,"#%06X",unsigned(v)&0xffffff);return b;}
inline i64 color_from_hex(const str& s){
    auto a=s.data()+(s.size()&&s[0]=='#'),b=s.data()+s.size();unsigned x;
    if(b-a!=6||std::from_chars(a,b,x,16).ptr!=b)fail("Expected #RRGGBB");return x;
}
inline i64 color_mix(i64 a,i64 b,double t){
    if(!(t>=0&&t<=1))fail("Expected 0..1");
    auto ch=[&](int n){return std::lround(((a>>n)&255)*(1-t)+((b>>n)&255)*t);};
    return color_rgb(ch(16),ch(8),ch(0));
}
inline i64 color_hsv(double h,double s,double v){
    if(!std::isfinite(h)||!(s>=0&&s<=1&&v>=0&&v<=1))fail("Invalid HSV");
    auto ch=[&](int n){double k=fmod(n+fmod(h,360.)/60+6,6);return std::lround(255*v*(1-s*std::max(0.,std::min({k,4-k,1.}))));};
    return color_rgb(ch(5),ch(3),ch(1));
}
using Vec=cel_list<double>;using Mat=cel_list<Vec>;
inline Vec vector_vec2(double x,double y){return {x,y};}
inline Vec vector_vec3(double x,double y,double z){return {x,y,z};}
inline Vec vector_vec4(double x,double y,double z,double w){return {x,y,z,w};}
inline double vector_dot(const Vec& a,const Vec& b){
    if(a.size()!=b.size())fail("Vector dimension mismatch");double n=0;
    for(i64 i=0;i<a.size();i++)n+=a.data()[i]*b.data()[i];return n;
}
inline double vector_length(const Vec& v){return std::sqrt(vector_dot(v,v));}
inline Vec vector_normalize(const Vec& v){auto n=vector_length(v);if(!n)fail("Zero vector");Vec r;for(auto x:v.data())r.append(x/n);return r;}
inline Vec vector_add(const Vec& a,const Vec& b){
    if(a.size()!=b.size())fail("Vector dimension mismatch");
    Vec r;r.data().resize(a.size());
    auto dst=r.data().data();auto x=a.data().data(),y=b.data().data();
    #pragma clang loop vectorize(enable)
    for(i64 i=0;i<a.size();i++)dst[i]=x[i]+y[i];return r;
}
inline Vec vector_cross(const Vec& a,const Vec& b){
    if(a.size()!=3||b.size()!=3)fail("Expected vec3");
    Vec r;for(int i=0;i<3;i++){int j=(i+1)%3,k=(i+2)%3;r.append(a.at(j)*b.at(k)-a.at(k)*b.at(j));}return r;
}
inline Mat matrix_identity(i64 n){
    if(n<1||n>1024)fail("Invalid matrix size");Mat m;
    for(int i=0;i<n;i++){Vec row;row.data().resize(n);row.put(i,1);m.append(row);}return m;
}
inline Mat matrix_scale(double x,double y){return {{x,0,0},{0,y,0},{0,0,1}};}
inline Mat matrix_translate(double x,double y){return {{1,0,x},{0,1,y},{0,0,1}};}
inline Mat matrix_rotation(double a){auto c=cos(a),s=sin(a);return {{c,-s,0},{s,c,0},{0,0,1}};}
inline Vec matrix_transform(const Mat& m,const Vec& v){Vec r;for(auto& row:m.data())r.append(vector_dot(row,v));return r;}
inline Mat matrix_multiply(const Mat& a,const Mat& b){
    Mat m;auto n=b.at(0).size();
    for(auto& row:b.data())if(row.size()!=n)fail("Invalid matrix");
    for(auto& row:a.data()){
        if(row.size()!=b.size())fail("Matrix dimension mismatch");
        Vec r;r.data().resize(n);
        for(i64 k=0;k<b.size();k++)for(i64 j=0;j<n;j++)r.data()[j]+=row.data()[k]*b.data()[k].data()[j];
        m.append(r);
    }return m;
}
inline void log_info(const str& s){fprintf(stderr,"[INFO] %s\n",s.c_str());}
inline void log_warn(const str& s){fprintf(stderr,"[WARN] %s\n",s.c_str());}
inline void log_error(const str& s){fprintf(stderr,"[ERROR] %s\n",s.c_str());}
inline str uuid_v4(){
    static thread_local std::random_device rd;str s="xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx";
    for(char& c:s)if(c=='x'||c=='y')c="0123456789abcdef"[c=='y'?8+(rd()&3):rd()&15];return s;
}
}
