// Included only when the module uses collections. Containers retain native
// element types. Heterogeneous storage is opt-in via an explicit any element.
#include <algorithm>
#include <array>
#include <memory>
#include <tuple>
#if CELER_TABLES
#include <unordered_map>
#endif
#include <variant>

inline size_t cel_index(i64 i,i64 n){
    if(i<0)i+=n;
    if(u64(i)>=u64(n))fail("IndexError: индекс за пределами коллекции");
    return size_t(i);
}
inline size_t cel_capacity(i64 count,size_t width){
    if(count<0 || u64(count)>size_t(-1)/width)fail("Недопустимая ёмкость списка");
    return size_t(count);
}
inline i64 cel_count(const Range& r){
    if(!r.valid(r.start))return 0;
    auto distance=r.step>0?r.stop-r.start:r.start-r.stop;
    auto stride=r.step>0?r.step:-r.step;
    auto n=1+(distance-1)/stride;
    // Avoid a speculative huge allocation for unbounded input.
    return n<=16777216?i64(n):0;
}
template<class T> str cel_show(const T& x){
    if constexpr(__is_arithmetic(T)||__is_same(T,str))return str_format(x);
    else return x.show();
}
inline void cel_part(str& text,bool& first,const str& part){
    if(text.size()+part.size()+2>text_limit)fail("Слишком длинная строка");
    if(!first)text+=", ";
    first=false;
    text+=part;
}
struct cel_any {
    std::variant<i128,u128,f64,bool,str> value;
    cel_any()=default;
    cel_any(str s):value(std::move(s)){}
    cel_any(bool b):value(b){}
    template<class T> explicit cel_any(T x){
        if constexpr(__is_floating_point(T))value=f64(x);
        else if constexpr(T(-1)<T(0))value=i128(x);
        else value=u128(x);
    }
    bool operator==(const cel_any& b)const{return value==b.value;}
    bool operator!=(const cel_any& b)const{return !(*this==b);}
    str show()const{return std::visit([](const auto& x){return cel_show(x);},value);}
};

template<class T> struct cel_list;
template<class T,class Derived> struct cel_sequence {
    const auto& data()const{return static_cast<const Derived*>(this)->data();}
    i64 size()const{return i64(data().size());}
    T at(i64 i)const{return data()[cel_index(i,size())];}
    void put(i64 i,T x){static_cast<Derived*>(this)->data()[cel_index(i,size())]=std::move(x);}
    bool contains(const T& x)const{return std::find(data().begin(),data().end(),x)!=data().end();}
    bool operator==(const Derived& x)const{return data()==x.data();}
    bool operator!=(const Derived& x)const{return !(*this==x);}
    str show()const{
        bool first=true;
        str s="[";
        for(const T& x:data())cel_part(s,first,cel_show(x));
        return s+"]";
    }
    cel_list<T> slice(Index a,Index b={},Index step={})const{
        i64 n=size(),stride=step.present?step.value:1;
        if(!stride)fail("Шаг среза не может быть нулевым");
        i64 lo=stride>0?0:-1,hi=stride>0?n:n-1;
        auto bound=[&](Index x,i64 fallback){
            return x.present ? std::clamp(x.value<0?n+x.value:x.value,lo,hi) : fallback;
        };
        Range range(bound(a,stride>0?lo:hi),bound(b,stride>0?hi:lo),stride,false);
        cel_list<T> result;
        if(stride==1 && range.valid(range.start)){
            const auto& src=data();
            result.data().assign(src.begin()+range.start,src.begin()+range.stop);
            return result;
        }
        result.reserve(cel_count(range));
        for(i128 i=range.start;range.valid(i);i+=stride)result.append(data()[size_t(i)]);
        return result;
    }
};
template<class T> struct cel_list : cel_sequence<T,cel_list<T>> {
    using Storage=std::vector<T>;
    std::shared_ptr<Storage> ptr;
    cel_list():ptr(std::make_shared<Storage>()){}
    cel_list(std::initializer_list<T> init):ptr(std::make_shared<Storage>(init)){}
    Storage& data(){return *ptr;}
    const Storage& data()const{return *ptr;}
    // Inline the capacity check and store. Leave reallocation on the cold path.
    [[clang::always_inline]] void append(T x){
        [[clang::always_inline]] ptr->push_back(std::move(x));
    }
    void grow_for(const Range& r){
        auto count=cel_count(r);
        // Ignore speculative reservations over 128 MiB. Preserve amortized
        // growth for small repeated loops on an existing list.
        if(count>0 && u64(count)<=134217728/sizeof(T) && ptr->empty())
            ptr->reserve(size_t(count));
    }
    void reserve(i64 n){ptr->reserve(cel_capacity(n,sizeof(T)));}
    void remove(const T& x){
        auto pos=std::find(ptr->begin(),ptr->end(),x);
        if(pos==ptr->end())fail("ValueError: элемент отсутствует в списке");
        ptr->erase(pos);
    }
    void clear(){ptr->clear();}
};
template<class T,size_t N> struct cel_array : cel_sequence<T,cel_array<T,N>> {
    std::array<T,N> values{};
    auto& data(){return values;}
    const auto& data()const{return values;}
};

#if CELER_TABLES
template<class K> struct cel_hash{
    size_t operator()(const K& k)const{
        if constexpr(__is_same(K,i128)||__is_same(K,u128))
            return size_t(k)^size_t(u128(k)>>64);
        else return std::hash<K>{}(k);
    }
};
// Hash lookup, insertion-order iteration. Structural changes never invalidate
// a cursor: loop bodies receive values and the next step checks the live size.
template<class K,class V> struct cel_table{
    struct Storage{
        std::unordered_map<K,V,cel_hash<K>> entries;
        std::vector<K> keys;
    };
    std::shared_ptr<Storage> ptr=std::make_shared<Storage>();
    i64 size()const{return i64(ptr->keys.size());}
    void grow_for(const Range& r){
        auto n=cel_count(r);
        if(n<=0 || n>2097152 || !ptr->entries.empty())return;
        size_t capacity=1;
        while(capacity<size_t(n))capacity*=2;
        ptr->entries.reserve(capacity);
        ptr->keys.reserve(size_t(n));
    }
    K key(i64 i)const{return ptr->keys[cel_index(i,size())];}
    bool contains(const K& k)const{return ptr->entries.find(k)!=ptr->entries.end();}
    void put(K k,V v){
        if constexpr(__is_floating_point(K))if(std::isnan(k))fail("NaN недопустим как ключ");
        if(ptr->entries.insert_or_assign(k,std::move(v)).second)ptr->keys.push_back(std::move(k));
    }
    void remove(const K& k){
        if(!ptr->entries.erase(k))fail("KeyError: ключ отсутствует");
        auto& keys=ptr->keys;
        keys.erase(std::find(keys.begin(),keys.end(),k));
    }
    void clear(){ptr->entries.clear();ptr->keys.clear();}
    bool operator==(const cel_table& b)const{return ptr->entries==b.ptr->entries;}
    bool operator!=(const cel_table& b)const{return !(*this==b);}
};
template<class K,class V,bool Dense=__is_same(K,i64) && (__is_arithmetic(V)||__is_same(V,str))> struct cel_dict : cel_table<K,V>{
    cel_dict()=default;
    cel_dict(std::initializer_list<std::pair<K,V>> init){
        this->ptr->entries.reserve(init.size());
        for(const auto& entry:init)this->put(entry.first,entry.second);
    }
    V at(const K& k)const{
        auto p=this->ptr->entries.find(k);
        if(p==this->ptr->entries.end())fail("KeyError: ключ отсутствует");
        return p->second;
    }
    str show()const{
        bool first=true;
        str s="{";
        for(const K& key:this->ptr->keys)cel_part(s,first,cel_show(key)+": "+cel_show(at(key)));
        return s+"}";
    }
};
// Dense integer keys do not need a hash node or a separate order vector.
// Conversion on the first gap is shared by all aliases and preserves order.
template<class V> struct cel_dict<i64,V,true>{
    struct Storage{
        std::vector<V> values;
        std::unique_ptr<cel_dict<i64,V,false>> sparse;
        void convert(){
            auto table=std::make_unique<cel_dict<i64,V,false>>();
            table->ptr->entries.reserve(values.size());
            table->ptr->keys.reserve(values.size());
            for(size_t i=0;i<values.size();++i)table->put(i64(i),values[i]);
            sparse=std::move(table);
            std::vector<V>().swap(values);
        }
    };
    std::shared_ptr<Storage> ptr=std::make_shared<Storage>();
    cel_dict()=default;
    cel_dict(std::initializer_list<std::pair<i64,V>> init){
        for(const auto& x:init)put(x.first,x.second);
    }
    void grow_for(const Range& r){
        if(ptr->sparse){ptr->sparse->grow_for(r);return;}
        auto n=cel_count(r);
        if(ptr->values.empty() && r.start==0 && r.step==1 && n>0 && n<=2097152)
            ptr->values.reserve(size_t(n));
    }
    i64 size()const{return ptr->sparse?ptr->sparse->size():i64(ptr->values.size());}
    i64 key(i64 i)const{return ptr->sparse?ptr->sparse->key(i):i64(cel_index(i,size()));}
    bool contains(i64 k)const{return ptr->sparse?ptr->sparse->contains(k):u64(k)<ptr->values.size();}
    V at(i64 k)const{
        if(ptr->sparse)return ptr->sparse->at(k);
        if(u64(k)>=ptr->values.size())fail("KeyError: ключ отсутствует");
        return ptr->values[size_t(k)];
    }
    void put(i64 k,V v){
        if(!ptr->sparse){
            if(u64(k)==ptr->values.size()){ptr->values.push_back(std::move(v));return;}
            if(u64(k)<ptr->values.size()){ptr->values[size_t(k)]=std::move(v);return;}
            ptr->convert();
        }
        ptr->sparse->put(k,std::move(v));
    }
    void remove(i64 k){
        if(!ptr->sparse){
            if(!contains(k))fail("KeyError: ключ отсутствует");
            if(k==size()-1){ptr->values.pop_back();return;}
            ptr->convert();
        }
        ptr->sparse->remove(k);
    }
    void clear(){ptr->sparse.reset();ptr->values.clear();}
    bool operator==(const cel_dict& other)const{
        if(size()!=other.size())return false;
        for(i64 i=0;i<size();++i){
            i64 k=key(i);
            if(!other.contains(k)||at(k)!=other.at(k))return false;
        }
        return true;
    }
    bool operator!=(const cel_dict& other)const{return !(*this==other);}
    str show()const{
        bool first=true;
        str s="{";
        for(i64 i=0;i<size();++i){
            auto k=key(i);
            cel_part(s,first,cel_show(k)+": "+cel_show(at(k)));
        }
        return s+"}";
    }
};
template<class T> struct cel_set : cel_table<T,bool>{
    cel_set()=default;
    cel_set(std::initializer_list<T> init){for(const auto& x:init)add(x);}
    void add(T x){this->put(std::move(x),true);}
    str show()const{
        bool first=true;
        str s="{";
        for(const T& x:this->ptr->keys)cel_part(s,first,cel_show(x));
        return s+"}";
    }
};
#endif
template<class... Ts> struct cel_tuple{
    std::tuple<Ts...> values;
    constexpr i64 size()const{return sizeof...(Ts);}
    bool operator==(const cel_tuple& b)const{return values==b.values;}
    bool operator!=(const cel_tuple& b)const{return !(*this==b);}
    template<size_t I> auto get()const{return std::get<I>(values);}
    auto at(i64 i)const{
        using T=std::tuple_element_t<0,std::tuple<Ts...>>;
        size_t j=cel_index(i,size()),k=0;
        T out{};
        std::apply([&](const auto&... x){((k++==j?void(out=x):void()),...);},values);
        return out;
    }
    str show()const{
        bool first=true;
        str s="(";
        std::apply([&](const auto&... x){(cel_part(s,first,cel_show(x)),...);},values);
        return s+(sizeof...(Ts)==1?",)":")");
    }
};
