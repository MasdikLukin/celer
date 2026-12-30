#pragma once
#include <memory>
namespace IO {
template<class T> struct Ref {
    std::shared_ptr<T> ptr;
    T& value() const {
        if(!ptr)fail("Empty file or document handle");
        return *ptr;
    }
    bool operator==(const Ref& other)const{return ptr==other.ptr;}
    bool operator!=(const Ref& other)const{return ptr!=other.ptr;}
    str show()const;
};
struct Stream;
struct JsonNode;
struct TomlNode;
using File=Ref<Stream>;
using Json=Ref<JsonNode>;
using Toml=Ref<TomlNode>;
using Bytes=cel_list<u8>;
using Strings=cel_list<str>;
using Rows=cel_list<Strings>;
