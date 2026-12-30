// UTF-8 operations use Unicode scalar positions. Byte offsets stay internal.
#if CELER_TEXT
#include <cerrno>
#include <charconv>
#include <cmath>
#include <cstring>
#include <vector>

constexpr size_t text_limit=4000000;
inline void str_append(str& dest,const str& tail){
    if(tail.size()>text_limit-dest.size())fail("Слишком длинная строка");
    dest.append(tail);
}
inline str str_join(std::initializer_list<str> parts){
    size_t length=0;
    for(const auto& s:parts){
        length+=s.size();
        if(length>text_limit)fail("Слишком длинная строка");
    }
    str result;
    result.reserve(length);
    for(const auto& s:parts)result+=s;
    return result;
}
inline i64 str_len(const str& s){
    i64 n=0;
    for(unsigned char c:s)n+=(c&0xc0)!=0x80;
    return n;
}

struct Index{bool present=false;i64 value=0;};
struct Slice{
    const str& s;
    Index first,last,step;
    str take(bool single)const{
        const i64 stride=step.present?step.value:1;
        if(!stride)fail("Шаг среза не может быть нулевым");
        // A single scalar only needs one boundary search. For negative
        // indices walk backwards without negating INT64_MIN.
        if(single){
            i64 index=first.value;
            size_t p=index<0?s.size():0;
            auto next=[&](size_t i){
                do{++i;}while(i<s.size() && (s[i]&0xc0)==0x80);
                return i;
            };
            while(index<0){
                if(!p)fail("Индекс за пределами строки");
                do{--p;}while(p && (s[p]&0xc0)==0x80);
                ++index;
            }
            while(index>0 && p<s.size()){p=next(p);--index;}
            if(p>=s.size())fail("Индекс за пределами строки");
            return s.substr(p,next(p)-p);
        }
        // Contiguous UTF-8 slices need only two boundaries, even for mixed signs.
        if(stride==1){
            auto offset=[&](i64 n){
                size_t p=n<0?s.size():0;
                while(n<0 && p){
                    do{--p;}while(p && (s[p]&0xc0)==0x80);
                    ++n;
                }
                while(n>0 && p<s.size()){
                    do{++p;}while(p<s.size() && (s[p]&0xc0)==0x80);
                    --n;
                }
                return p;
            };
            size_t a=first.present?offset(first.value):0;
            size_t b=last.present?offset(last.value):s.size();
            return b>a?s.substr(a,b-a):str{};
        }
        std::vector<size_t> positions;
        for(size_t i=0;i<s.size();++i)
            if((s[i]&0xc0)!=0x80)positions.push_back(i);
        i64 n=positions.size();
        positions.push_back(s.size());
        const i64 low=stride>0?0:-1,high=stride>0?n:n-1;
        auto bound=[&](Index b,i64 fallback){
            if(!b.present)return fallback;
            i64 i=b.value<0?b.value+n:b.value;
            return i<low?low:i>high?high:i;
        };
        i64 a=bound(first,stride>0?low:high),b=bound(last,stride>0?high:low);
        str result;
        for(i128 i=a;stride>0?i<b:i>b;i+=stride)
            result.append(s,positions[i],positions[i+1]-positions[i]);
        return result;
    }
};

inline void validate_utf8(const str& s){
    size_t i=0;
    // Skip whole words of nonzero ASCII without unaligned pointer casts.
    while(s.size()-i>=8){
        uint64_t word;
        std::memcpy(&word,s.data()+i,8);
        if((word|(word-0x0101010101010101ULL))&0x8080808080808080ULL)break;
        i+=8;
    }
    while(i<s.size()){
        unsigned char c=s[i++];
        if(c>0 && c<128)continue;
        int count=c>=0xc2&&c<=0xdf?1:c>=0xe0&&c<=0xef?2:c>=0xf0&&c<=0xf4?3:0;
        if(!count||i+count>s.size())fail("Некорректный ввод UTF-8");
        unsigned char first=s[i];
        if((c==0xe0&&first<0xa0)||(c==0xed&&first>=0xa0)||
           (c==0xf0&&first<0x90)||(c==0xf4&&first>=0x90))fail("Некорректный ввод UTF-8");
        while(count--)if((s[i++]&0xc0)!=0x80)fail("Некорректный ввод UTF-8");
    }
}

inline str str_input(const str& prompt){
    std::fputs(prompt.c_str(),stdout);
    // NUL is excluded from Celer text. Only the IDE requests this marker.
    if(std::getenv("CELER_STUDIO_INPUT"))std::putchar(0);
    std::fflush(stdout);
    str s;
    for(;;){
        int c=std::getchar();
        if(c==EOF){
            if(s.empty())fail("EOFError: ввод завершён");
            break;
        }
        if(c=='\n')break;
        if(s.size()>=text_limit)fail("Слишком длинная строка");
        s.push_back(char(c));
    }
    if(!s.empty()&&s.back()=='\r')s.pop_back();
    validate_utf8(s);
    return s;
}

inline str stripped(const str& s){
    auto begin=s.find_first_not_of(" \t\r\n");
    if(begin==str::npos)fail("ValueError: пустая строка вместо числа");
    return s.substr(begin,s.find_last_not_of(" \t\r\n")-begin+1);
}
inline i64 str_int(const str& s){
    auto text=stripped(s);
    char* end=nullptr;
    errno=0;
    auto n=std::strtoll(text.c_str(),&end,10);
    if(errno||*end||end==text.c_str())fail("ValueError: ожидалось целое число int");
    return n;
}
template<class T> i64 str_int(T x){
    if constexpr(__is_floating_point(T)){
        if(!std::isfinite(x)||x < -0x1p63||x>=0x1p63)fail("ValueError: число за пределами int");
    }else if constexpr(T(-1)>T(0)){
        if(u128(x)>u128(INT64_MAX))fail("ValueError: число за пределами int");
    }else if(i128(x)<INT64_MIN||i128(x)>INT64_MAX)fail("ValueError: число за пределами int");
    return i64(x);
}
inline f64 str_float(const str& s){
    auto text=stripped(s);
    char* end=nullptr;
    errno=0;
    double n=std::strtod(text.c_str(),&end);
    if(errno||*end||end==text.c_str()||!std::isfinite(n))fail("ValueError: ожидалось число float");
    return n;
}
template<class T> f64 str_float(T x){return f64(x);}

template<class T> str str_format(T x,int base=10,int width=0,int precision=-1){
    if constexpr(__is_same(T,str))return x;
    else if constexpr(__is_same(T,bool))return x?"true":"false";
    else if constexpr(__is_floating_point(T)){
        char buf[1400];
        auto r=precision<0?std::to_chars(buf,buf+sizeof(buf),x):
            std::to_chars(buf,buf+sizeof(buf),x,std::chars_format::fixed,precision);
        if(r.ec!=std::errc{})fail("Ошибка формата числа");
        str out(buf,r.ptr);
        if(precision<0&&std::isfinite(x)&&out.find_first_of(".eE")==str::npos)out+=".0";
        return out;
    }else{
        char buf[128],*p=buf+128;
        u128 n=x<0?0-u128(x):u128(x);
        do{*--p="0123456789abcdef"[n%base];n/=base;}while(n);
        str out=x<0?"-":"";
        int padding=width-int(out.size())-int(buf+128-p);
        if(padding>0)out.append(padding,'0');
        out.append(p,buf+128);
        if(precision>0){out+='.';out.append(precision,'0');}
        return out;
    }
}
#endif
