// Retained objects are drawn in creation order over the immediate layer.
static std::vector<Handle> scene;
static bool hasScene(){return !scene.empty();}
static Handle add(const str& kind,double x,double y,i64 color=0xffffff){
    requireWindow();
    auto h=make(kind);auto& s=node(h);
    s.x=x;s.y=y;s.color=color;scene.push_back(h);return h;
}
Handle Window(const str& title,i64 width,i64 height){window(title,width,height);return make("Window");}
bool obj_running(Handle h,i64 fps){node(h);return frame(fps);}
void obj_quit(Handle h){node(h);close();}
Handle Text(const str& text,double x,double y,double size,i64 color){
    auto h=add("Text",x,y,color);h.ptr->text=text;h.ptr->size=size;return h;
}
Handle Button(const str& text,double x,double y,double width,double height,i64 color){
    auto h=add("Button",x,y,color);auto& s=node(h);
    s.text=text;s.width=width;s.height=height;return h;
}
Handle Circle(double x,double y,double radius,i64 color){
    auto h=add("Circle",x,y,color);h.ptr->radius=radius;return h;
}
Handle Rect(double x,double y,double width,double height,i64 color,double radius){
    auto h=add("Rect",x,y,color);auto& s=node(h);
    s.width=width;s.height=height;s.radius=radius;return h;
}
Handle Square(double x,double y,double size,i64 color,double radius){
    auto h=add("Square",x,y,color);h.ptr->size=size;h.ptr->radius=radius;return h;
}
Handle Line(double x,double y,double x2,double y2,i64 color,double thickness){
    auto h=add("Line",x,y,color);auto& s=node(h);
    s.x2=x2;s.y2=y2;s.thickness=thickness;return h;
}
Handle Cube(double x,double y,double z,double size,i64 color){
    auto h=add("Cube",x,y,color);h.ptr->z=z;h.ptr->size=size;return h;
}
Handle Sprite(Handle t,double x,double y,double width,double height){
    auto h=add("Sprite",x,y);auto& s=node(h);
    s.resource=node(t).resource;s.width=width?width:t.ptr->width;s.height=height?height:t.ptr->height;
    return h;
}
Handle Model(const str& path,double x,double y,double z,double scale){
    auto h=add("Model",x,y);auto& s=node(h);
    s.resource=loadModel(assetPath(path));s.z=z;s.scale=scale;return h;
}
void onClick(const Handle& h,void(*fn)()){node(h).callback=fn;}
bool obj_clicked(Handle h){return node(h).hit;}
static bool inside(const State& s,double x,double y){
    return s.visible&&s.opacity>0&&over(x,y,s.x,s.y,s.width,s.height);
}
bool obj_hovered(Handle h){return inside(node(h),mx,my);}

using Property=double State::*;
enum Curve{Smooth,Linear,In,Out};
struct Tween{
    Property property;
    double from,to,begin,duration;
    Curve curve;
};
// A scene node owns its storage until removal. Erase its tracks before release.
// Replacing one property scans at most six tracks, regardless of scene size.
static std::unordered_map<State*,std::vector<Tween>> animations;
void obj_stopAnimation(Handle h){animations.erase(&node(h));}
void obj_remove(Handle h){
    auto& s=node(h);animations.erase(&s);s.removed=true;s.resource.reset();
}
static void tween(State& s,Property p,double value,double duration,Curve curve,double stamp){
    if(std::isnan(value))return;
    if(!std::isfinite(duration)||duration<0)error("Invalid animation duration");
    auto& tracks=animations[&s];
    auto it=std::find_if(tracks.begin(),tracks.end(),[p](const Tween& t){return t.property==p;});
    if(!duration){
        s.*p=value;
        if(it!=tracks.end())tracks.erase(it);
        if(tracks.empty())animations.erase(&s);
        return;
    }
    Tween next{p,s.*p,value,stamp,duration,curve};
    if(it==tracks.end())tracks.push_back(next);
    else *it=next;
}
void obj_animate(Handle h,double x,double y,double duration,double opacity,const str& easing){
    auto& s=node(h);auto stamp=clockNow();
    Curve curve=Smooth;
    if(easing=="linear")curve=Linear;
    else if(easing=="easeIn")curve=In;
    else if(easing=="easeOut")curve=Out;
    else if(easing!="smooth")error("Unknown easing curve");
    tween(s,&State::x,x,duration,curve,stamp);
    tween(s,&State::y,y,duration,curve,stamp);
    tween(s,&State::opacity,opacity,duration,curve,stamp);
}
void obj_fadeIn(Handle h,double duration){
    auto& s=node(h);s.visible=true;s.opacity=0;
    tween(s,&State::opacity,1,duration,Smooth,clockNow());
}
void obj_fadeOut(Handle h,double duration){tween(node(h),&State::opacity,0,duration,Smooth,clockNow());}
void obj_rotateTo(Handle h,double x,double y,double z,double duration){
    auto& s=node(h);auto stamp=clockNow();
    tween(s,&State::rx,x,duration,Smooth,stamp);
    tween(s,&State::ry,y,duration,Smooth,stamp);
    tween(s,&State::rz,z,duration,Smooth,stamp);
}
static void tick(double stamp){
    for(auto it=animations.begin();it!=animations.end();){
        auto& tracks=it->second;
        tracks.erase(std::remove_if(tracks.begin(),tracks.end(),[&](const Tween& t){
            double u=std::clamp((stamp-t.begin)/t.duration,0.,1.);
            if(t.curve==Smooth)u=u*u*(3-2*u);
            else if(t.curve==In)u*=u;
            else if(t.curve==Out)u=u*(2-u);
            it->first->*t.property=u==1?t.to:t.from+(t.to-t.from)*u;
            return u==1;
        }),tracks.end());
        if(tracks.empty())it=animations.erase(it);
        else ++it;
    }
}
static void updateScene(){
    tick(clockNow());
    scene.erase(std::remove_if(scene.begin(),scene.end(),[](const Handle& h){return h.ptr->removed;}),scene.end());
    void (*callback)()=nullptr;
    for(auto i=scene.rbegin();i!=scene.rend();++i){
        auto& s=*i->ptr;
        if(s.kind!="Button")continue;
        s.hit=click&&inside(s,downX,downY)&&inside(s,upX,upY);
        if(s.hit){click=false;callback=s.callback;}
    }
    if(callback)callback();
}
static void drawScene(){
    bool pending=click;click=false;
    for(const auto& h:scene){
        auto& s=*h.ptr;
        if(s.removed||!s.visible||s.opacity<=0)continue;
        opacityFactor=std::clamp(s.opacity,0.,1.);
        if(s.kind=="Text")text(s.text,s.x,s.y,s.size,s.color);
        else if(s.kind=="Circle")circle(s.x,s.y,s.radius,s.color);
        else if(s.kind=="Button")button(s.text,s.x,s.y,s.width,s.height,s.color);
        else if(s.kind=="Rect")rect(s.x,s.y,s.width,s.height,s.color,s.radius);
        else if(s.kind=="Square")square(s.x,s.y,s.size,s.color,s.radius);
        else if(s.kind=="Line")line(s.x,s.y,s.x2,s.y2,s.color,s.thickness);
        else if(s.kind=="Cube")cube(s.x,s.y,s.z,s.size,s.color,s.rx,s.ry,s.rz);
        else if(s.kind=="Sprite")picture(*s.resource,s.x,s.y,s.width,s.height,s.angle,s.opacity);
        else if(s.kind=="Model")drawModel(s);
    }
    click=pending;opacityFactor=1;
}
