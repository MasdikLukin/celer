#include <stdexcept>
#include <cstring>
struct cel_failure : std::runtime_error {
    std::string kind, trace;
    cel_failure(const std::string& k,const std::string& m):std::runtime_error(m),kind(k){}
};
[[noreturn]] static void fail(const char* m){
    const char* kind=std::strstr(m,"IndexError")?"IndexError":
        std::strstr(m,"KeyError")?"KeyError":std::strstr(m,"ноль")?"ZeroDivisionError":
        std::strstr(m,"Переполнение")?"OverflowError":std::strncmp(m,"IO:",3)==0?"IOError":"ValueError";
    throw cel_failure(kind,m);
}
