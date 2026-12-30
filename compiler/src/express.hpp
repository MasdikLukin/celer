#include <random>
#include <unordered_set>
#include <optional>
struct CaseEntry{unsigned id;const char* text;};
#include "unicode.inc"
inline str cel_ex_case(const str& s,int mode){
    str out;out.reserve(s.size());
    for(size_t i=0;i<s.size();){
        auto start=i;unsigned c=(unsigned char)s[i++];int op=mode==2&&start?0:mode;
        if(c<128){
            if(op&&c>='a'&&c<='z')c-=32;
            else if(!op&&c>='A'&&c<='Z')c+=32;
            out+=char(c);continue;
        }
        c &= c<224?31:c<240?15:7;
        while(i<s.size()&&(s[i]&192)==128)c=c*64+(s[i++]&63);
        auto emit=[&](auto& table){
            auto end=std::end(table);
            auto it=std::lower_bound(std::begin(table),end,c,[](auto& e,unsigned x){return e.id<x;});
            if(it!=end&&it->id==c)out+=it->text;else out.append(s,start,i-start);
        };
        if(op==2)emit(capitalize_map);else if(op)emit(upper_map);else emit(lower_map);
    }
    if(out.size()>text_limit)fail("String too long");return out;
}
inline str cel_ex_trim(const str& s){
    auto a=s.find_first_not_of(" \t\r\n\f\v");
    return a==str::npos?str():s.substr(a,s.find_last_not_of(" \t\r\n\f\v")-a+1);
}
inline bool cel_ex_contains(const str& s,const str& part){return s.find(part)!=str::npos;}
inline bool cel_ex_starts_with(const str& s,const str& p){return s.compare(0,p.size(),p)==0;}
inline bool cel_ex_ends_with(const str& s,const str& p){return p.size()<=s.size()&&s.compare(s.size()-p.size(),p.size(),p)==0;}
inline str cel_ex_repeat(const str& s,i64 n){
    if(n<0||(!s.empty()&&u64(n)>text_limit/s.size()))fail("Invalid repeat count");
    if(s.empty())return {};
    str out;out.reserve(n*s.size());while(n--)out+=s;return out;
}
inline str cel_ex_replace(const str& s,const str& a,const str& b){
    if(a.empty())fail("Empty search string");str out;size_t p=0,q;
    while((q=s.find(a,p))!=str::npos){out.append(s,p,q-p);str_append(out,b);p=q+a.size();}
    out.append(s,p);if(out.size()>text_limit)fail("String too long");return out;
}
inline cel_list<str> cel_ex_split(const str& s,const str& sep){
    if(sep.empty())fail("Empty delimiter");cel_list<str> out;size_t p=0,q;
    while((q=s.find(sep,p))!=str::npos){out.append(s.substr(p,q-p));p=q+sep.size();}
    out.append(s.substr(p));return out;
}
template<class T>void cel_ex_insert(cel_list<T> a,i64 i,T x){
    if(i<0)i+=a.size();if(i<0||i>a.size())fail("IndexError: insert");
    a.data().insert(a.data().begin()+i,std::move(x));
}
template<class T>void cel_ex_shuffle(cel_list<T> a){
    static thread_local std::mt19937 rng(std::random_device{}());std::shuffle(a.data().begin(),a.data().end(),rng);
}
template<class T>auto cel_ex_unique(const cel_list<T>& a){
    cel_list<T> out;
    if constexpr((std::is_integral_v<T> && sizeof(T)<=8)||std::is_floating_point_v<T>||std::is_same_v<T,str>){
        std::unordered_set<T> seen;
        for(const T& x:a.data())if(seen.insert(x).second)out.append(x);
    }else for(const T& x:a.data())if(!out.contains(x))out.append(x);
    return out;
}
template<class T>auto cel_ex_flatten(const cel_list<cel_list<T>>& a){
    cel_list<T> out;for(auto& row:a.data())out.data().insert(out.data().end(),row.data().begin(),row.data().end());return out;
}
template<class T>auto cel_ex_chunk(const cel_list<T>& xs,i64 n){
    if(n<=0)fail("Expected a positive chunk size");
    cel_list<cel_list<T>> out;
    for(i64 i=0;i<xs.size();){auto end=i+std::min(n,xs.size()-i);out.append(xs.slice({true,i},{true,end}));i=end;}return out;
}
template<class T,class U>auto cel_ex_zip(const cel_list<T>& a,const cel_list<U>& b){
    cel_list<cel_tuple<T,U>> out;auto n=std::min(a.size(),b.size());out.reserve(n);
    for(i64 i=0;i<n;i++)out.append({{a.at(i),b.at(i)}});return out;
}
