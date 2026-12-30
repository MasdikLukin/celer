#include "toml_license.hpp"
#include "prelude.hpp"
#include "vendor/toml.hpp"
#include <sstream>

namespace IO {
// A one-item holder preserves TOML dates, times and heterogeneous arrays.
struct TomlNode {std::shared_ptr<toml::node> storage;};
static toml::node& item(const Toml& v){return *v.value().storage;}
template<class T> static std::shared_ptr<toml::node> snapshot(T&& x){
    auto holder=std::make_shared<toml::table>();
    holder->insert("v",std::forward<T>(x));
    return {holder,holder->get("v")};
}
template<class T> static Toml wrap(T&& x){
    return {std::make_shared<TomlNode>(TomlNode{snapshot(std::forward<T>(x))})};
}
static Toml view(const Toml& v,toml::node& child){
    return {std::make_shared<TomlNode>(TomlNode{std::shared_ptr<toml::node>(v.value().storage,&child)})};
}
static void detach(const Toml& v){
    auto& p=v.value().storage;
    if(p.use_count()!=1)p=snapshot(*p);
}
Toml toml_parse(const str& text){
    try{return wrap(toml::parse(text));}
    catch(const toml::parse_error& e){
        std::ostringstream msg;msg<<"TOML: "<<e;fail(msg.str().c_str());
    }
}
Toml toml_read(const str& p){return toml_parse(fs_read(p));}
str toml_stringify(const Toml& v){
    std::ostringstream out;out<<toml::toml_formatter(item(v));
    auto text=out.str();if(text.size()>text_limit)fail("TOML exceeds Celer text limit");return text;
}
template<> str Toml::show()const{return toml_stringify(*this);}
void toml_write(const str& p,const Toml& v){
    if(!item(v).is_table())fail("TOML: root must be a table");
    fs_write(p,toml_stringify(v));
}
Toml toml_object(){return wrap(toml::table{});}
Toml toml_array(){return wrap(toml::array{});}
static toml::table& table(const Toml& v){
    auto t=item(v).as_table();if(!t)fail("TOML: expected table");return *t;
}
static toml::array& array(const Toml& v){
    auto a=item(v).as_array();if(!a)fail("TOML: expected array");return *a;
}
Toml toml_Toml_get(const Toml& v,const str& k){
    auto n=table(v).get(k);if(!n)fail(("TOML: missing key "+k).c_str());
    return view(v,*n);
}
Toml toml_Toml_at(const Toml& v,i64 index){
    auto& a=array(v);return view(v,a[cel_index(index,a.size())]);
}
bool toml_Toml_has(const Toml& v,const str& k){return table(v).contains(k);}
Strings toml_Toml_keys(const Toml& v){
    Strings keys;
    for(auto [k,x]:table(v)){str key(k.str());validate_utf8(key);keys.append(std::move(key));}
    return keys;
}
i64 toml_Toml_size(const Toml& v){return item(v).is_array()?array(v).size():table(v).size();}
str toml_Toml_kind(const Toml& v){
    auto& n=item(v);
    if(n.is_string())return "str";
    if(n.is_integer())return "int";
    if(n.is_floating_point())return "float";
    if(n.is_boolean())return "bool";
    if(n.is_table())return "object";
    if(n.is_array())return "array";
    if(n.is_date())return "date";
    if(n.is_time())return "time";
    return "datetime";
}
str toml_Toml_as_str(const Toml& v){
    auto& n=item(v);
    if(n.is_date()||n.is_time()||n.is_date_time())return toml_stringify(v);
    if(!n.is_string())fail("TOML: expected string");
    auto s=n.as_string()->get();validate_utf8(s);return s;
}
i64 toml_Toml_as_int(const Toml& v){
    if(!item(v).is_integer())fail("TOML: expected integer");
    return item(v).as_integer()->get();
}
f64 toml_Toml_as_float(const Toml& v){
    if(item(v).is_integer())return toml_Toml_as_int(v);
    if(!item(v).is_floating_point())fail("TOML: expected number");
    return item(v).as_floating_point()->get();
}
bool toml_Toml_as_bool(const Toml& v){
    if(!item(v).is_boolean())fail("TOML: expected boolean");
    return item(v).as_boolean()->get();
}
#define TOML_MUTATORS(T,expr) \
void toml_Toml_set(const Toml& v,const str& k,T x){detach(v);table(v).insert_or_assign(k,expr);} \
void toml_Toml_push(const Toml& v,T x){detach(v);array(v).push_back(expr);}
TOML_MUTATORS(const str&,x)
TOML_MUTATORS(i64,x)
TOML_MUTATORS(f64,x)
TOML_MUTATORS(bool,x)
// Snapshot before modifying a container, including insertion into itself.
void toml_Toml_set(const Toml& v,const str& k,const Toml& x){
    auto copy=x.value().storage;detach(v);table(v).insert_or_assign(k,*copy);
}
void toml_Toml_push(const Toml& v,const Toml& x){
    auto copy=x.value().storage;detach(v);array(v).push_back(*copy);
}
#undef TOML_MUTATORS
}
