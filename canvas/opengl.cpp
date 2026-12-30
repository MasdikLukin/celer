// OpenGL desktop backend. All public coordinates and rotations match Canvas.
#include "canvas.hpp"
#include "vendor/raylib/raylib.h"
#include "vendor/raylib/raymath.h"
#include "vendor/raylib/rlgl.h"
#include <algorithm>
#include <cmath>
#include <filesystem>
#include <unordered_map>
#include <vector>
#include <stdexcept>
namespace Canvas {
using str=std::string;
using i64=int64_t;
namespace fs=std::filesystem;
static bool running,looping,started,world,click;
static double mx,my,downX,downY,upX,upY,opacityFactor=1;
static Camera3D view={{0,0,5},{0,0,0},{0,1,0},55,CAMERA_PERSPECTIVE};
static Font font;
[[noreturn]] static void error(const str& m){throw std::runtime_error("Canvas: "+m);}
static void requireWindow(){if(!running)error("Open a window first");}
static double clockNow(){return GetTime();}
static void layer(bool depth=false){
    if(!started){BeginDrawing();started=true;}
    if(world!=depth){if(depth)BeginMode3D(view);else EndMode3D();world=depth;}
}
static Color tint(i64 c){
    return {(unsigned char)(c>>16),(unsigned char)(c>>8),(unsigned char)c,
        (unsigned char)(opacityFactor*(c>>24?(c>>24)&255:255))};
}
static bool over(double x,double y,double a,double b,double w,double h){return x>=a&&x<a+w&&y>=b&&y<b+h;}
i64 rgb(i64 r,i64 g,i64 b,i64 a){
    auto channel=[](i64 v){return std::clamp<i64>(v,0,255);};
    return (1LL<<32)|(channel(a)<<24)|(channel(r)<<16)|(channel(g)<<8)|channel(b);
}
void window(const str& title,i64 w,i64 h){
    if(running||w<=0||h<=0||w>32768||h>32768)error("Invalid window");
    SetTraceLogLevel(LOG_WARNING);
    SetConfigFlags(FLAG_WINDOW_RESIZABLE|FLAG_MSAA_4X_HINT);
    InitWindow(w,h,title.c_str());
    if(!IsWindowReady())error("OpenGL initialization failed");
    SetExitKey(KEY_NULL);running=true;looping=false;
    font=GetFontDefault();
    for(auto path:{"C:/Windows/Fonts/segoeui.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf","/usr/share/fonts/dejavu/DejaVuSans.ttf"}){
        if(!FileExists(path))continue;
        std::vector<int> chars;
        for(int i=32;i<=255;i++)chars.push_back(i);
        for(int i=1024;i<1280;i++)chars.push_back(i);
        font=LoadFontEx(path,40,chars.data(),chars.size());
        SetTextureFilter(font.texture,TEXTURE_FILTER_BILINEAR);break;
    }
    SetTargetFPS(60);clear(0x10121c);
}
double time(){return GetTime();}
double delta(){return std::min(.1,double(GetFrameTime()));}
i64 fps(){return GetFPS();}
double width(){return GetScreenWidth();}
double height(){return GetScreenHeight();}
double mouse_x(){return mx;}
double mouse_y(){return my;}
bool mouse_down(i64 b){return b>=0&&b<7&&IsMouseButtonDown(b);}
bool mouse_pressed(i64 b){return b>=0&&b<7&&IsMouseButtonPressed(b);}
bool mouse_released(i64 b){return b>=0&&b<7&&IsMouseButtonReleased(b);}
bool clicked(){return click;}
double scroll_x(){return GetMouseWheelMoveV().x;}
double scroll_y(){return GetMouseWheelMoveV().y;}
static int code(const str& name){
    if(name.size()==1)return std::toupper((unsigned char)name[0]);
    static const std::unordered_map<str,int> keys={{"space",32},{"left",KEY_LEFT},{"right",KEY_RIGHT},{"down",KEY_DOWN},{"up",KEY_UP},{"escape",KEY_ESCAPE},{"enter",KEY_ENTER},{"shift",KEY_LEFT_SHIFT},{"ctrl",KEY_LEFT_CONTROL},{"tab",KEY_TAB},{"backspace",KEY_BACKSPACE},{"alt",KEY_LEFT_ALT}};
    auto it=keys.find(name);return it==keys.end()?0:it->second;
}
bool key(const str& n){return IsKeyDown(code(n));}
bool pressed(const str& n){return IsKeyPressed(code(n));}
bool released(const str& n){return IsKeyReleased(code(n));}
void clear(i64 c){requireWindow();layer();ClearBackground(tint(c));}
void rect(double x,double y,double w,double h,i64 c,double r){
    layer();Rectangle a{float(x),float(y),float(w),float(h)};
    if(r>0&&w>0&&h>0)DrawRectangleRounded(a,std::min(1.,2*r/std::min(w,h)),8,tint(c));
    else DrawRectangleRec(a,tint(c));
}
void square(double x,double y,double w,i64 c,double r){rect(x,y,w,w,c,r);}
void circle(double x,double y,double r,i64 c){layer();DrawCircleV({float(x),float(y)},r,tint(c));}
void line(double x,double y,double u,double v,i64 c,double t){layer();DrawLineEx({float(x),float(y)},{float(u),float(v)},t,tint(c));}
void triangle(double x,double y,double u,double v,double a,double b,i64 c){
    layer();if((u-x)*(b-y)>(v-y)*(a-x)){std::swap(u,a);std::swap(v,b);}
    DrawTriangle({float(x),float(y)},{float(u),float(v)},{float(a),float(b)},tint(c));
}
void text(const str& s,double x,double y,double size,i64 c){layer();DrawTextEx(font,s.c_str(),{float(x),float(y)},size,1,tint(c));}
bool button(const str& s,double x,double y,double w,double h,i64 c){
    rect(x,y,w,h,c,9);
    auto size=MeasureTextEx(font,s.c_str(),18,1);
    text(s,x+(w-size.x)/2,y+(h-size.y)/2,18,0xffffff);
    return click&&over(downX,downY,x,y,w,h)&&over(upX,upY,x,y,w,h);
}
static Vector3 vec(double x,double y,double z){return {float(x),float(y),float(z)};}
void camera(double x,double y,double z,double a,double b,double c){
    layer();view.position=vec(x,y,z);view.target=vec(a,b,c);
    view.up=x==a&&z==c?vec(0,0,1):vec(0,1,0);
}
static void transform(double x,double y,double z,double a,double b,double c){
    layer(true);rlPushMatrix();rlTranslatef(x,y,z);
    rlRotatef(c*RAD2DEG,0,0,1);rlRotatef(b*RAD2DEG,0,1,0);rlRotatef(a*RAD2DEG,1,0,0);
}
void box(double x,double y,double z,double w,double h,double d,i64 color,double a,double b,double c){
    transform(x,y,z,a,b,c);DrawCube({},w,h,d,tint(color));rlPopMatrix();
}
void cube(double x,double y,double z,double size,i64 color,double a,double b,double c){box(x,y,z,size,size,size,color,a,b,c);}
void triangle3d(double x,double y,double z,double a,double b,double c,double u,double v,double w,i64 color){
    layer(true);DrawTriangle3D(vec(x,y,z),vec(a,b,c),vec(u,v,w),tint(color));
}
struct Resource {
    Texture2D texture{};
    ::Model model{};
    ::Music audio{};
    ~Resource(){
        if(IsWindowReady()){if(texture.id)UnloadTexture(texture);if(model.meshCount)UnloadModel(model);}
        if(audio.ctxData&&IsAudioDeviceReady())UnloadMusicStream(audio);
    }
};
using Asset=std::shared_ptr<Resource>;
static fs::path assetPath(const str& name){
    fs::path p(name);
    if(p.is_relative())if(auto base=getenv("CELER_ASSETS"))p=fs::path(base)/p;
    return p.lexically_normal();
}
static Handle make(const str& kind){Handle h{std::make_shared<State>()};h.ptr->kind=kind;return h;}
State& node(const Handle& h){if(!h.ptr||h.ptr->removed)error("Invalid handle");return *h.ptr;}
Handle Texture(const str& name){
    requireWindow();auto h=make("Texture");auto a=std::make_shared<Resource>();
    a->texture=LoadTexture(assetPath(name).string().c_str());
    if(!a->texture.id)error("Cannot open "+name);
    h.ptr->width=a->texture.width;h.ptr->height=a->texture.height;h.ptr->resource=a;return h;
}
static void picture(const Resource& a,double x,double y,double w,double h,double angle,double opacity,bool flip=false){
    layer();auto t=a.texture;if(!w)w=t.width;if(!h)h=t.height;
    DrawTexturePro(t,{0,0,float(flip?-t.width:t.width),float(t.height)},
        {float(x+w/2),float(y+h/2),float(w),float(h)},{float(w/2),float(h/2)},angle*RAD2DEG,Fade(WHITE,opacity));
}
void image(Handle h,double x,double y,double w,double v,double a,double o,bool f){picture(*node(h).resource,x,y,w,v,a,o,f);}
static Asset loadModel(const fs::path& file){
    requireWindow();static std::unordered_map<str,std::weak_ptr<Resource>> cache;
    auto& ref=cache[file.string()];if(auto old=ref.lock())return old;
    auto a=std::make_shared<Resource>();a->model=LoadModel(file.string().c_str());
    if(!a->model.meshCount)error("Cannot load "+file.string());ref=a;return a;
}
Handle Mesh(const str& file){auto h=make("Mesh");h.ptr->resource=loadModel(assetPath(file));return h;}
static void drawModel(const State& s){
    transform(s.x,s.y,s.z,s.rx,s.ry,s.rz);DrawModel(s.resource->model,{},s.scale,tint(0xffffff));rlPopMatrix();
}
void mesh(Handle h,double x,double y,double z,double a,double b,double c,double u,double v,double w){
    transform(x,y,z,a,b,c);rlScalef(u,v,w);DrawModel(node(h).resource->model,{},1,WHITE);rlPopMatrix();
}
static std::vector<std::weak_ptr<Resource>> streams;
static Handle sound(const str& kind,const str& file){
    if(!IsAudioDeviceReady())InitAudioDevice();
    auto h=make(kind);auto a=std::make_shared<Resource>();
    a->audio=LoadMusicStream(assetPath(file).string().c_str());if(!a->audio.ctxData)error("Cannot play "+file);
    streams.push_back(a);h.ptr->resource=a;return h;
}
Handle Sound(const str& p){return sound("Sound",p);}
Handle Music(const str& p){return sound("Music",p);}
static ::Music& audio(Handle h){return node(h).resource->audio;}
void obj_play(Handle h,bool repeat){auto& a=audio(h);a.looping=repeat;StopMusicStream(a);PlayMusicStream(a);}
void obj_pause(Handle h){PauseMusicStream(audio(h));}
void obj_resume(Handle h){ResumeMusicStream(audio(h));}
void obj_stop(Handle h){StopMusicStream(audio(h));}
bool obj_playing(Handle h){return IsMusicStreamPlaying(audio(h));}
void obj_volume(Handle h,double x){SetMusicVolume(audio(h),std::clamp(x,0.,1.));}
void obj_seek(Handle h,double x){SeekMusicStream(audio(h),x);}
double obj_duration(Handle h){return GetMusicTimeLength(audio(h));}
#include "scene.inc"
static void present(){drawScene();layer();EndDrawing();started=false;}
void close(){
    if(!running)return;
    if(started)present();
    animations.clear();scene.clear();CloseWindow();running=false;
}
bool frame(i64 limit){
    if(!running)return false;
    if(limit<0||limit>240)error("Invalid frame limit");
    SetTargetFPS(limit);
    if(started)present();
    looping=true;
    if(WindowShouldClose()){close();return false;}
    mx=GetMouseX();my=GetMouseY();click=mouse_released(0);
    if(mouse_pressed(0)){downX=mx;downY=my;}
    if(click){upX=mx;upY=my;}
    streams.erase(std::remove_if(streams.begin(),streams.end(),[](auto& weak){
        if(auto a=weak.lock()){UpdateMusicStream(a->audio);return false;}return true;
    }),streams.end());
    clear(0x10121c);updateScene();return running;
}
void finish(){
    if(!running)return;
    if(!looping){
        // Preserve one-shot immediate drawing while the retained layer animates.
        if(started){layer();rlDrawRenderBatchActive();}
        Image snapshot=LoadImageFromScreen();
        auto bg=LoadTextureFromImage(snapshot);UnloadImage(snapshot);
        while(frame(60))DrawTexture(bg,0,0,WHITE);
    }else close();
}
}
