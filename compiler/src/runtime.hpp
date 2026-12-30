// Helpers emitted only for programs with runtime control flow.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#if CELER_TEXT
#include <string>
#include <utility>
using str=std::string;
#endif
#if CELER_REAL
#include <charconv>
#include <cmath>
#endif
using i8=int8_t; using i16=int16_t; using i32=int32_t; using i64=int64_t; using i128=__int128;
using u8=uint8_t; using u16=uint16_t; using u32=uint32_t; using u64=uint64_t; using u128=unsigned __int128;
using f32=float; using f64=double;
[[noreturn]] static void fail(const char* message){
    std::fprintf(stderr,"Celer: %s\n",message);
    std::exit(1);
}
inline i64 square(i64 x){
    // floor(sqrt(INT64_MAX))
    constexpr i64 limit=3037000499;
    if(x < -limit || x > limit)fail("Переполнение целого числа");
    return x*x;
}
template<class T> T calc(char op,T x,T y){
#if CELER_TEXT
    if constexpr(__is_same(T,str)){
        if(x.size()+y.size()>4000000)fail("Слишком длинная строка");
        x.append(y);
        return x;
    }else
#endif
#if CELER_REAL
    if constexpr(__is_floating_point(T)){
        switch(op){
            case '+':return x+y;
            case '-':return x-y;
            case '*':return x*y;
            case '/':return x/y;
            case '^':return std::pow(x,y);
            default:{
                T r=std::fmod(x,y);
                return r!=0 && std::signbit(r)!=std::signbit(y)?r+y:r;
            }
        }
    }else
#endif
    {
        T z;
        switch(op){
            case '+':if(!__builtin_add_overflow(x,y,&z))return z;break;
            case '-':if(!__builtin_sub_overflow(x,y,&z))return z;break;
            case '*':if(!__builtin_mul_overflow(x,y,&z))return z;break;
            case '^':{
                if(y<0||u128(y)>UINT32_MAX)fail("Недопустимая степень");
                z=1;
                while(y){
                    if(y&1)z=calc('*',z,x);
                    y>>=1;
                    if(y)x=calc('*',x,x);
                }
                return z;
            }
            default:{
                if(!y)fail("Деление на ноль");
                if(y<0 && y==-1 && __builtin_sub_overflow(T(0),x,&z))break;
                // Unsigned division is sufficient on the non-negative path.
                // Keep floor division and the divisor's sign on the other path.
                if constexpr(__is_same(T,i64)){
                    if(__builtin_expect(x>=0 && y>0,true)){
                        if(op=='%')return i64(u64(x)%u64(y));
                        return i64(u64(x)/u64(y));
                    }
                }
                T r=x%y;
                if(op=='%'){
                    if(__builtin_expect(r!=0 && (r<0)!=(y<0),false))return r+y;
                    return r;
                }
                return x/y - (r!=0 && (r<0)!=(y<0));
            }
        }
        fail("Переполнение целого числа");
    }
}
#if CELER_TEXT
inline void write_value(const str& text){std::fputs(text.c_str(),stdout);}
#endif
inline void write_value(bool b){std::fputs(b?"true":"false",stdout);}
template<class T> void write_value(T x){
#if CELER_REAL
    if constexpr(__is_floating_point(T)){
        char buf[64];
        char* end=std::to_chars(buf,buf+sizeof(buf),x).ptr;
        std::fwrite(buf,1,end-buf,stdout);
        if(!std::isfinite(x))return;
        for(char* p=buf;p!=end;++p)if(*p=='.'||*p=='e'||*p=='E')return;
        std::fputs(".0",stdout);
    }else
#endif
    if constexpr(sizeof(T)<=8){
        if constexpr(T(-1)<T(0))std::printf("%lld",static_cast<long long>(x));
        else std::printf("%llu",static_cast<unsigned long long>(x));
    }else{
        char buf[42],*p=buf+42;
        u128 n=x<0?0-u128(x):u128(x);
        do{*--p=char('0'+n%10);n/=10;}while(n);
        if(x<0)*--p='-';
        std::fwrite(p,1,buf+42-p,stdout);
    }
}
struct Range{
    i128 start,stop,step;
    Range(i64 a,i64 b,i64 s,bool inclusive):start(a),stop(i128(b)+inclusive),step(s){
        if(!step)fail("Шаг range не может быть нулевым");
    }
    bool valid(i128 i)const{return step>0?i<stop:i>stop;}
    bool contains(i64 i)const{return valid(i)&&(step>0?i>=start:i<=start)&&(i-start)%step==0;}
};
template<class F,class T> F exact(T x){
    u128 n=x<0?0-u128(x):u128(x);
    if(n<=(u128(1)<<(sizeof(F)==4?24:53)))return F(x);
    while(!(n&1))n>>=1;
    if(n>=(u128(1)<<(sizeof(F)==4?24:53)))fail("Потеря точности при делении");
    return F(x);
}

// A forward call may reach a module binding before its initializer.
template<class T> const T& load_global(bool ready,const T& value){
    if(!ready)fail("Глобальная переменная ещё не инициализирована");
    return value;
}
struct CallDepth{
    inline static thread_local unsigned depth=0;
    CallDepth(){if(++depth>1024)fail("Превышена глубина вызовов (1024)");}
    ~CallDepth(){--depth;}
};
// List initialization sequences both operands from left to right.
template<class T> struct Operands{
    T left,right;
    T apply(char op)&&{
#if CELER_TEXT
        if constexpr(__is_same(T,str))return calc<T>(op,std::move(left),std::move(right));
#endif
        return calc<T>(op,left,right);
    }
};
