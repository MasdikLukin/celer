#include <memory>
namespace Canvas {
struct Resource;
struct State {
    std::string kind,text;
    double x=0,y=0,z=0,width=0,height=0,radius=0,size=0,x2=0,y2=0,thickness=2;
    double rx=0,ry=0,rz=0,scale=1,angle=0,opacity=1;
    int64_t color=0xffffff;
    bool visible=true,removed=false,hit=false;
    void (*callback)()=nullptr;
    std::shared_ptr<Resource> resource;
};
struct Handle {
    std::shared_ptr<State> ptr;
    bool operator==(const Handle& other)const{return ptr==other.ptr;}
    bool operator!=(const Handle& other)const{return ptr!=other.ptr;}
    std::string show()const{return ptr?ptr->kind:"empty";}
};
State& node(const Handle&);
void onClick(const Handle&,void(*)());
}
