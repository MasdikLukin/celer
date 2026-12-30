#include "json_license.hpp"
#include "prelude.hpp"
#include "vendor/json.hpp"

namespace IO {
using J=nlohmann::json;
// A get/at handle owns a snapshot. Aliases of that handle share its edits.
struct JsonNode {std::shared_ptr<J> storage;};
static Json wrap(J v){return {std::make_shared<JsonNode>(JsonNode{std::make_shared<J>(std::move(v))})};}
static Json view(const Json& v,J& child){
    return {std::make_shared<JsonNode>(JsonNode{std::shared_ptr<J>(v.value().storage,&child)})};
}
static J& data(const Json& v){return *v.value().storage;}
static J& edit(const Json& v){
    auto& p=v.value().storage;
    if(p.use_count()!=1)p=std::make_shared<J>(*p);
    return *p;
}
static str checked(str s){
    if(s.size()>text_limit)fail("JSON exceeds Celer text limit");
    validate_utf8(s);return s;
}
Json json_parse(const str& text){
    try {
        return wrap(J::parse(text,[](int depth,J::parse_event_t,const J&){
            if(depth>256)fail("JSON nesting exceeds 256 levels");
            return true;
        }));
    }catch(const J::exception& e){fail(e.what());}
}
Json json_read(const str& p){return json_parse(fs_read(p));}
str json_stringify(const Json& v){return checked(data(v).dump());}
template<> str Json::show()const{return json_stringify(*this);}
void json_write(const str& p,const Json& v){fs_write(p,json_stringify(v));}
Json json_object(){return wrap(J::object());}
Json json_array(){return wrap(J::array());}
Json json_Json_get(const Json& v,const str& k){
    auto it=data(v).find(k);
    if(it==data(v).end())fail(("JSON: missing key "+k).c_str());
    return view(v,*it);
}
Json json_Json_at(const Json& v,i64 index){
    auto& a=data(v);if(!a.is_array())fail("JSON: expected array");
    return view(v,a[cel_index(index,a.size())]);
}
bool json_Json_has(const Json& v,const str& k){return data(v).contains(k);}
Strings json_Json_keys(const Json& v){
    auto& a=data(v);if(!a.is_object())fail("JSON: expected object");
    Strings keys;
    for(auto i=a.begin();i!=a.end();++i)keys.append(checked(i.key()));
    return keys;
}
i64 json_Json_size(const Json& v){return data(v).size();}
str json_Json_kind(const Json& v){
    auto& a=data(v);
    if(a.is_number_integer())return "int";
    if(a.is_number_float())return "float";
    if(a.is_string())return "str";
    if(a.is_boolean())return "bool";
    return a.type_name();
}
str json_Json_as_str(const Json& v){
    if(!data(v).is_string())fail("JSON: expected string");
    return checked(data(v).get<str>());
}
i64 json_Json_as_int(const Json& v){
    auto& a=data(v);
    if(!a.is_number_integer()||(a.is_number_unsigned()&&a.get<u64>()>INT64_MAX))fail("JSON: expected signed 64-bit integer");
    return a.get<i64>();
}
f64 json_Json_as_float(const Json& v){
    if(!data(v).is_number())fail("JSON: expected number");
    return data(v).get<f64>();
}
bool json_Json_as_bool(const Json& v){
    if(!data(v).is_boolean())fail("JSON: expected boolean");
    return data(v).get<bool>();
}
static void set(const Json& v,const str& k,J value){
    if(!data(v).is_object())fail("JSON: expected object");
    edit(v)[k]=std::move(value);
}
static void push(const Json& v,J value){
    if(!data(v).is_array())fail("JSON: expected array");
    edit(v).push_back(std::move(value));
}
static f64 finiteValue(f64 n){
    if(!std::isfinite(n))fail("JSON: non-finite number");
    return n;
}
#define JSON_MUTATORS(T, expr) \
void json_Json_set(const Json& v,const str& k,T x){set(v,k,expr);} \
void json_Json_push(const Json& v,T x){push(v,expr);}
JSON_MUTATORS(const str&,x)
JSON_MUTATORS(i64,x)
JSON_MUTATORS(bool,x)
JSON_MUTATORS(f64,finiteValue(x))
JSON_MUTATORS(const Json&,data(x))
#undef JSON_MUTATORS
}
