#include <optional>
#include <cmath>
#include <cerrno>
struct cel_null {
    str show()const{return "null";}
    bool operator==(cel_null)const{return true;}
    bool operator!=(cel_null)const{return false;}
};
template<class T> struct cel_maybe {
    std::optional<T> data;
    cel_maybe()=default;
    cel_maybe(T x):data(std::move(x)){}
    bool has()const{return data.has_value();}
    const T& get()const &{if(!has())fail("Cannot unwrap null");return *data;}
    T get()&&{if(!has())fail("Cannot unwrap null");return std::move(*data);}
    str show()const{return has()?cel_show(*data):"null";}
    bool operator==(const cel_maybe& x)const{return data==x.data;}
    bool operator!=(const cel_maybe& x)const{return !(*this==x);}
};
template<class T,class E> struct cel_result {
    std::variant<T,E> data;
    bool has()const{return data.index()==0;}
    const T& get()const &{if(!has())fail("Cannot unwrap Err");return std::get<0>(data);}
    T get()&&{if(!has())fail("Cannot unwrap Err");return std::move(std::get<0>(data));}
    E error()&&{if(has())fail("Cannot unwrap Ok as Err");return std::move(std::get<1>(data));}
    const E& error()const &{if(has())fail("Cannot unwrap Ok as Err");return std::get<1>(data);}
    str show()const{return has()?"Ok("+cel_show(get())+")":"Err("+cel_show(error())+")";}
    bool operator==(const cel_result& x)const{return data==x.data;}
    bool operator!=(const cel_result& x)const{return !(*this==x);}
    static cel_result ok(T x){return {std::variant<T,E>(std::in_place_index<0>,std::move(x))};}
    static cel_result err(E x){return {std::variant<T,E>(std::in_place_index<1>,std::move(x))};}
};
template<class T> cel_maybe<T> cel_parse(const str& s){
    char* end=nullptr;
    errno=0;
    T n;
    if constexpr(__is_same(T,i64))n=std::strtoll(s.c_str(),&end,10);
    else n=std::strtod(s.c_str(),&end);
    if(errno||end==s.c_str()||!std::isfinite(n))return {};
    while(*end && std::isspace((unsigned char)*end))++end;
    if(end!=s.data()+s.size())return {};
    return n;
}
struct cel_error {
    str kind,message;
    str show()const{return kind+": "+message;}
    bool operator==(const cel_error& b)const{return kind==b.kind&&message==b.message;}
    bool operator!=(const cel_error& b)const{return !(*this==b);}
};
inline cel_error cel_catch(const std::exception& e){
    auto p=dynamic_cast<const cel_failure*>(&e);
    return {p?p->kind:"Error",e.what()};
}
template<class F>struct cel_cleanup {
    F f;
    ~cel_cleanup() noexcept(false){
        if(!std::uncaught_exceptions()){f();return;}
        try{f();}catch(...){/* Preserve the original exception. */}
    }
};
template<class F>cel_cleanup<F> cel_guard(F f){return {std::move(f)};}
template<class E>struct cel_propagate {E error;};
struct cel_none {};
template<class T>T cel_take(cel_maybe<T> x){
    if(!x.has())throw cel_none{};
    return std::move(*x.data);
}
template<class T,class E>T cel_take(cel_result<T,E> x){
    if(!x.has())throw cel_propagate<E>{std::move(std::get<1>(x.data))};
    return std::move(std::get<0>(x.data));
}
template<class F>auto cel_attempt(F f){
    try{return f();}catch(const std::exception& e){throw cel_propagate<str>{e.what()};}
}
