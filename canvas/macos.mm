// Celer Canvas. All AppKit calls are on the Celer main thread.
#include <simd/simd.h>
#import <Cocoa/Cocoa.h>
#import <Metal/Metal.h>
#import <QuartzCore/CAMetalLayer.h>
#include "canvas.hpp"
#import <MetalKit/MetalKit.h>
#import <AVFoundation/AVFoundation.h>
#include <filesystem>
#include <fstream>
#include <sstream>
#include <algorithm>
#include <cmath>
#include <unordered_map>
#include <unordered_set>
#include <vector>

@interface CanvasView : NSView
@end
@implementation CanvasView
- (BOOL)acceptsFirstResponder { return YES; }
- (BOOL)isFlipped { return YES; }
- (void)keyDown:(NSEvent *)event {}
- (void)keyUp:(NSEvent *)event {}
@end

namespace Canvas {
using namespace simd;
using i64=int64_t;
using str=std::string;
static NSWindow *win;
static CanvasView *view;
static CAMetalLayer *layer;
static id<MTLDevice> gpu;
static id<MTLCommandQueue> queue;
static id<MTLRenderPipelineState> pipeline,antialiased;
static id<MTLDepthStencilState> depthOn,depthOff;
static id<MTLTexture> depth,white,msaa;
static double w,h,scale,start,last,dt,now,mx,my,downX,downY,upX,upY;
static bool running,looping,down,click,armed;
static std::unordered_set<str> held,taps,lifts;
static bool mouseHeld[3],mouseTap[3],mouseLift[3];
static double wheelX,wheelY;
static float opacityFactor=1;
static void drawScene(),updateScene();
static bool hasScene();
static MTLClearColor background;
static unsigned frames,frameLimit;
static unsigned sampleFrames;
static double sampleTime;
static i64 measuredFPS;
static id<MTLBuffer> buffers[3];
static id<MTLCommandBuffer> fences[3];
static float3 eye,right,up,forward;
static bool over(double px,double py,double x,double y,double a,double b){
    return px>=x && px<x+a && py>=y && py<y+b;
}
[[noreturn]] static void error(const char *s){
    fprintf(stderr,"Canvas: %s\n",s);exit(1);
}
static void requireWindow(){if(!win)error("Call window() before drawing");}
static NSString *utf(const str& s){return [NSString stringWithUTF8String:s.c_str()] ?: @"";}
static double clockNow(){return CACurrentMediaTime();}
static void resize(){
    w=view.bounds.size.width;h=view.bounds.size.height;scale=win.backingScaleFactor;
    CGSize size=CGSizeMake(std::max(1.,round(w*scale)),std::max(1.,round(h*scale)));
    if(!CGSizeEqualToSize(size,layer.drawableSize)){
        layer.contentsScale=scale;layer.drawableSize=size;
    }
}
struct Vertex{float4 position,color,shape;float2 uv;};
struct Transform{float4x4 matrix;float4 tint;};
struct Batch{size_t first,count;id<MTLTexture> tex;bool spatial;id<MTLBuffer> mesh=nil;Transform transform{};};
static std::vector<Vertex> vertices;
static std::vector<Batch> batches;
static void batch(size_t n,bool spatial=false,id<MTLTexture> texture=nil){
    requireWindow();
    if(!texture)texture=white;
    if(batches.empty()||batches.back().mesh||batches.back().tex!=texture||batches.back().spatial!=spatial)
        batches.push_back({vertices.size(),0,texture,spatial});
    batches.back().count+=n;
}
static const char *shader=R"MSL(
#include <metal_stdlib>
using namespace metal;
struct V{float4 position,color,shape;float2 uv;};
struct Out{float4 pos [[position]];float4 color,shape;float2 uv;};
struct Transform{float4x4 matrix;float4 tint;};
vertex Out canvasVertex(constant Transform* models [[buffer(1)]],uint instance [[instance_id]],const device V *v [[buffer(0)]],uint i [[vertex_id]]){
    const constant Transform& m=models[instance];
    if(v[i].shape.w<=-3)
        return {m.matrix*v[i].position,v[i].color*m.tint,float4(0,0,0,v[i].shape.w<-3?-3.:0.),v[i].uv};
    return {v[i].position,v[i].color,v[i].shape,v[i].uv};
}
fragment float4 canvasFragment(Out f [[stage_in]],texture2d<float> atlas [[texture(0)]]){
    float4 color=f.color;
    if(f.shape.w>0){
        float2 d=abs(f.uv)-f.shape.xy+f.shape.z;
        float edge=length(max(d,0.0))+min(max(d.x,d.y),0.0)-f.shape.z;
        color.a*=saturate(0.5-edge/max(fwidth(edge),0.00001));
    }else if(f.shape.w<0){
        constexpr sampler s(filter::linear,address::clamp_to_edge);
        if(f.shape.w<-1.5){
            constexpr sampler tiled(filter::linear,mip_filter::linear,address::repeat);
            constexpr sampler sprite(filter::linear,mip_filter::linear,address::clamp_to_edge);
            color*=f.shape.w<-2.5?atlas.sample(tiled,f.uv):atlas.sample(sprite,f.uv);
        }else color.a*=atlas.sample(s,f.uv).a;
    }
    return color;
}
)MSL";
static void initMetal(){
    gpu=MTLCreateSystemDefaultDevice();
    if(!gpu)error("A Metal device is required");
    queue=[gpu newCommandQueue];
    layer=[CAMetalLayer layer];layer.device=gpu;layer.pixelFormat=MTLPixelFormatBGRA8Unorm;
    layer.framebufferOnly=YES;
    view.wantsLayer=YES;view.layer=layer;
    NSError *failure=nil;
    auto lib=[gpu newLibraryWithSource:[NSString stringWithUTF8String:shader] options:nil error:&failure];
    if(!lib)error(failure.localizedDescription.UTF8String);
    auto desc=[MTLRenderPipelineDescriptor new];
    desc.vertexFunction=[lib newFunctionWithName:@"canvasVertex"];
    desc.fragmentFunction=[lib newFunctionWithName:@"canvasFragment"];
    auto target=desc.colorAttachments[0];target.pixelFormat=layer.pixelFormat;
    target.blendingEnabled=YES;
    target.sourceRGBBlendFactor=MTLBlendFactorSourceAlpha;
    target.destinationRGBBlendFactor=MTLBlendFactorOneMinusSourceAlpha;
    target.sourceAlphaBlendFactor=MTLBlendFactorOne;
    target.destinationAlphaBlendFactor=MTLBlendFactorOneMinusSourceAlpha;
    desc.depthAttachmentPixelFormat=MTLPixelFormatDepth32Float;
    pipeline=[gpu newRenderPipelineStateWithDescriptor:desc error:&failure];
    if(!pipeline)error(failure.localizedDescription.UTF8String);
    if([gpu supportsTextureSampleCount:4]){
        desc.rasterSampleCount=4;
        antialiased=[gpu newRenderPipelineStateWithDescriptor:desc error:&failure];
    }
    auto z=[MTLDepthStencilDescriptor new];depthOff=[gpu newDepthStencilStateWithDescriptor:z];
    z.depthCompareFunction=MTLCompareFunctionLess;z.depthWriteEnabled=YES;
    depthOn=[gpu newDepthStencilStateWithDescriptor:z];
    auto t=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:layer.pixelFormat width:1 height:1 mipmapped:NO];
    white=[gpu newTextureWithDescriptor:t];
}
// A slot is only reused when its previous command buffer has finished.
static id<MTLCommandBuffer> encode(id<MTLTexture> target){
    auto slot=frames%3;
    [fences[slot] waitUntilCompleted];
    // Smooth polygon edges on 3D scenes. Large Retina windows use native
    // resolution to avoid excessive multisample attachment memory.
    bool smooth=antialiased && target.width*target.height<=4000000 &&
        std::any_of(batches.begin(),batches.end(),[](const Batch& b){return b.spatial;});
    if(!depth||depth.width!=target.width||depth.height!=target.height||smooth!=(msaa!=nil)){
        auto t=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatDepth32Float width:target.width height:target.height mipmapped:NO];
        t.usage=MTLTextureUsageRenderTarget;t.storageMode=MTLStorageModePrivate;
        // Only the resolved color survives this render pass.
        if(@available(macOS 11.0,*)){
            if([gpu supportsFamily:MTLGPUFamilyApple1])t.storageMode=MTLStorageModeMemoryless;
        }
        msaa=nil;
        if(smooth){t.textureType=MTLTextureType2DMultisample;t.sampleCount=4;}
        depth=[gpu newTextureWithDescriptor:t];
        if(smooth){t.pixelFormat=layer.pixelFormat;msaa=[gpu newTextureWithDescriptor:t];}
        if(!depth||(smooth&&!msaa))error("Render target allocation failed");
    }
    auto pass=[MTLRenderPassDescriptor renderPassDescriptor];
    auto a=pass.colorAttachments[0];a.texture=target;
    a.loadAction=MTLLoadActionClear;a.clearColor=background;a.storeAction=MTLStoreActionStore;
    if(smooth){
        a.texture=msaa;a.resolveTexture=target;a.storeAction=MTLStoreActionMultisampleResolve;
    }
    pass.depthAttachment.texture=depth;pass.depthAttachment.loadAction=MTLLoadActionClear;
    pass.depthAttachment.clearDepth=1;pass.depthAttachment.storeAction=MTLStoreActionDontCare;
    auto cmd=[queue commandBuffer];
    auto enc=[cmd renderCommandEncoderWithDescriptor:pass];
    [enc setRenderPipelineState:(smooth?antialiased:pipeline)];
    if(!vertices.empty()){
        size_t bytes=vertices.size()*sizeof(Vertex);
        if(buffers[slot].length<bytes)
            buffers[slot]=[gpu newBufferWithLength:std::max<size_t>(65536,bytes) options:MTLResourceStorageModeShared];
        auto buf=buffers[slot];
        if(!buf)error("Vertex buffer allocation failed");
        memcpy(buf.contents,vertices.data(),bytes);
    }
    Transform identity{matrix_identity_float4x4,{1,1,1,1}};
    [enc setVertexBytes:&identity length:sizeof(identity) atIndex:1];
    id<MTLBuffer> bound=nil;
    id<MTLTexture> texture=nil;
    id<MTLDepthStencilState> depthState=nil;
    // Stay below Metal's 4 KiB inline buffer limit. Never reorder transparent draws.
    Transform instances[48];
    static_assert(sizeof(instances)<4096);
    for(size_t i=0;i<batches.size();){
        const auto& b=batches[i++];
        auto source=b.mesh?:buffers[slot];
        if(bound!=source){[enc setVertexBuffer:source offset:0 atIndex:0];bound=source;}
        size_t count=1;
        if(b.mesh){
            // Single draws can use the original transform directly.
            while(i<batches.size() && count<48){
                const auto& next=batches[i];
                if(next.mesh!=b.mesh || next.first!=b.first || next.count!=b.count ||
                   next.tex!=b.tex || next.spatial!=b.spatial)break;
                if(count==1)instances[0]=b.transform;
                instances[count++]=next.transform;
                ++i;
            }
            [enc setVertexBytes:(count==1?&b.transform:instances) length:count*sizeof(Transform) atIndex:1];
        }
        auto state=b.spatial?depthOn:depthOff;
        if(depthState!=state){[enc setDepthStencilState:state];depthState=state;}
        if(texture!=b.tex){[enc setFragmentTexture:b.tex atIndex:0];texture=b.tex;}
        [enc drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:b.first vertexCount:b.count instanceCount:count];
    }
    [enc endEncoding];
    fences[slot]=cmd;
    ++frames;
    return cmd;
}
static void present(){
    @autoreleasepool{
        if(!running||win.miniaturized)return;
        auto drawable=[layer nextDrawable];if(!drawable)return;
        auto nv=vertices.size(),nb=batches.size(),count=nb?batches.back().count:0;
        drawScene();
        auto cmd=encode(drawable.texture);
        vertices.resize(nv);batches.resize(nb);
        if(nb)batches.back().count=count;
        [cmd presentDrawable:drawable];
        [cmd commit];
        if(frameLimit && frames>=frameLimit){
            [cmd waitUntilCompleted];
            if(cmd.error)error(cmd.error.localizedDescription.UTF8String);
            close();
        }
    }
}
i64 rgb(i64 r,i64 g,i64 b,i64 a){
    auto channel=[](i64 v){return std::clamp<i64>(v,0,255);};
    return (1LL<<32)|(channel(a)<<24)|(channel(r)<<16)|(channel(g)<<8)|channel(b);
}
static float4 color(i64 c){
    return float4{float((c>>16)&255),float((c>>8)&255),float(c&255),opacityFactor*float(c>>24?(c>>24)&255:255)}/255.f;
}
void clear(i64 c){
    requireWindow();vertices.clear();batches.clear();
    auto v=color(c);background=MTLClearColorMake(v.x,v.y,v.z,1);
}
static float4 screen(double x,double y){return {float(2*x/w-1),float(1-2*y/h),0,1};}
static void quad(double x,double y,double a,double b,float4 tint,double radius,double angle=0,id<MTLTexture> tex=nil,bool photo=false,bool flip=false){
    if(!(a>0&&b>0))return;
    double pad=tex?0:1;
    if(angle==0 && (x>w+pad || y>h+pad || x+a< -pad || y+b< -pad)){
        requireWindow();
        return;
    }
    batch(6,false,tex);
    float4 shape={float(a/2),float(b/2),float(std::clamp(radius,0.,std::min(a,b)/2)),photo?-2.f:tex?-1.f:1.f};
    Vertex v[4];
    if(angle==0){
        // Two opposite corners determine every screen coordinate for an axis-aligned quad.
        auto lo=screen(x-pad,y-pad),hi=screen(x+a+pad,y+b+pad);
        float2 uv0=tex?float2{float(flip),0}:float2{-float(a/2+pad),-float(b/2+pad)};
        float2 uv1=tex?float2{float(!flip),1}:-uv0;
        v[0]={lo,tint,shape,uv0};
        v[1]={{hi.x,lo.y,0,1},tint,shape,{uv1.x,uv0.y}};
        v[2]={{lo.x,hi.y,0,1},tint,shape,{uv0.x,uv1.y}};
        v[3]={hi,tint,shape,uv1};
    }else{
        double co=cos(angle),si=sin(angle);
        for(int i=0;i<4;i++){
            double u=(i&1?1:-1)*(a/2+pad),t=(i&2?1:-1)*(b/2+pad);
            auto p=screen(x+a/2+u*co-t*si,y+b/2+u*si+t*co);
            v[i]={p,tint,shape,tex?float2{float((i&1)^flip),float(i>>1)}:float2{float(u),float(t)}};
        }
    }
    for(int i:{0,1,2,2,1,3})vertices.push_back(v[i]);
}
void rect(double x,double y,double a,double b,i64 c,double r){quad(x,y,a,b,color(c),r);}
void square(double x,double y,double side,i64 c,double r){rect(x,y,side,side,c,r);}
void circle(double x,double y,double r,i64 c){rect(x-r,y-r,2*r,2*r,c,r);}
void line(double x,double y,double u,double v,i64 c,double size){
    double length=hypot(u-x,v-y)+size;
    quad((x+u-length)/2,(y+v-size)/2,length,size,color(c),size/2,atan2(v-y,u-x));
}
void triangle(double x,double y,double u,double v,double a,double b,i64 c){
    batch(3);
    for(auto p:{screen(x,y),screen(u,v),screen(a,b)})vertices.push_back({p,color(c),{},{}});
}
struct Label{double width,height;id<MTLTexture> tex;};
static std::unordered_map<str,Label> labels;
static size_t cacheBytes;
static Label glyphs(const str& s,double size){
    requireWindow();
    if(!std::isfinite(size)||size<1||size>512)error("Text size must be between 1 and 512");
    size=std::round(size*scale);
    auto key=std::to_string(int(size))+":"+s;
    auto it=labels.find(key);if(it!=labels.end())return it->second;
    @autoreleasepool{
        auto attrs=@{NSFontAttributeName:[NSFont systemFontOfSize:size weight:NSFontWeightMedium],
                     NSForegroundColorAttributeName:NSColor.whiteColor};
        NSString *string=utf(s);
        auto dim=[string sizeWithAttributes:attrs];
        if(dim.width>8190||dim.height>4094)error("Text exceeds texture size");
        NSUInteger a=ceil(dim.width)+2,b=ceil(dim.height)+2;
        auto bitmap=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:a pixelsHigh:b bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:a*4 bitsPerPixel:32];
        [NSGraphicsContext saveGraphicsState];
        NSGraphicsContext.currentContext=[NSGraphicsContext graphicsContextWithBitmapImageRep:bitmap];
        [string drawAtPoint:NSMakePoint(1,1) withAttributes:attrs];
        [NSGraphicsContext restoreGraphicsState];
        auto desc=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm width:a height:b mipmapped:NO];
        desc.storageMode=MTLStorageModeShared;
        auto tex=[gpu newTextureWithDescriptor:desc];
        [tex replaceRegion:MTLRegionMake2D(0,0,a,b) mipmapLevel:0 withBytes:bitmap.bitmapData bytesPerRow:bitmap.bytesPerRow];
        if(cacheBytes+a*b*4>16777216||labels.size()>=512){labels.clear();cacheBytes=0;}
        cacheBytes+=a*b*4;
        Label result={double(a),double(b),tex};labels.emplace(key,result);return result;
    }
}
void text(const str& s,double x,double y,double size,i64 c){
    if(s.empty())return;
    auto label=glyphs(s,size);
    quad(x,y,label.width/scale,label.height/scale,color(c),0,0,label.tex);
}
bool button(const str& s,double x,double y,double a,double b,i64 c){
    bool hover=over(mx,my,x,y,a,b),inside=over(downX,downY,x,y,a,b);
    float4 tint=color(c);
    if(hover)tint.xyz*=down&&inside?0.82f:1.15f;
    quad(x,y,a,b,tint,11);
    auto label=glyphs(s,16);
    double tw=label.width/scale,th=label.height/scale;
    quad(x+(a-tw)/2,y+(b-th)/2,tw,th,color(0xffffff),0,0,label.tex);
    if(click&&inside&&over(upX,upY,x,y,a,b)){click=false;return true;}
    return false;
}

// Right-handed world, positive Y up. Clip space depth is 0..w on Metal.
void camera(double x,double y,double z,double tx,double ty,double tz){
    eye={float(x),float(y),float(z)};
    auto dir=float3{float(tx),float(ty),float(tz)}-eye;
    if(simd_length(dir)<1e-6f)error("Camera and target must be distinct");
    forward=simd_normalize(dir);
    right=simd_normalize(simd_cross(forward,fabs(forward.y)>.9999?float3{0,0,1}:float3{0,1,0}));
    up=simd_cross(right,forward);
}
static void face(float3 a,float3 b,float3 c,float4 tint){
    batch(3,true);
    for(auto p:{a-eye,b-eye,c-eye}){
        float d=simd_dot(p,forward);
        vertices.push_back({{float(1.7320508*h/w)*simd_dot(p,right),1.7320508f*simd_dot(p,up),
                            (d-0.05f)*(1000.f/999.95f),d},tint,{},{}});
    }
}
void triangle3d(double ax,double ay,double az,double bx,double by,double bz,double cx,double cy,double cz,i64 col){
    face(float3{float(ax),float(ay),float(az)},float3{float(bx),float(by),float(bz)},float3{float(cx),float(cy),float(cz)},color(col));
}
void box(double x,double y,double z,double a,double b,double c,i64 col,double rx,double ry,double rz){
    auto q=simd_quaternion(float(rz),float3{0,0,1})*simd_quaternion(float(ry),float3{0,1,0})*simd_quaternion(float(rx),float3{1,0,0});
    float3 p[8];
    for(int i=0;i<8;i++){
        float3 local={float(i&1?a:-a),float(i&2?b:-b),float(i&4?c:-c)};
        p[i]=float3{float(x),float(y),float(z)}+simd_act(q,local*.5f);
    }
    const int sides[][4]={{0,2,3,1},{4,5,7,6},{0,4,6,2},{1,3,7,5},{0,1,5,4},{2,6,7,3}};
    for(auto& indices:sides){
        auto u=p[indices[0]],v=p[indices[1]],r=p[indices[2]],s=p[indices[3]];
        auto normal=simd_normalize(simd_cross(v-u,r-u));
        auto tint=color(col);
        tint.xyz*=.48f+.62f*std::max(0.f,simd_dot(normal,float3{-.42f,.79f,.44f}));
        face(u,v,r,tint);face(u,r,s,tint);
    }
}
void cube(double x,double y,double z,double size,i64 c,double rx,double ry,double rz){
    box(x,y,z,size,size,size,c,rx,ry,rz);
}

static str keyName(NSEvent *e){
    switch(e.keyCode){
        case 123:return "left";case 124:return "right";
        case 125:return "down";case 126:return "up";
        case 49:return "space";case 36:return "enter";case 53:return "escape";
        default:return e.charactersIgnoringModifiers.lowercaseString.UTF8String?:"";
    }
}
static void resetInputEdges(){
    click=false;taps.clear();lifts.clear();wheelX=wheelY=0;
    for(int i=0;i<3;i++)mouseTap[i]=mouseLift[i]=false;
}
static void trackInput(NSEvent *event){
    auto p=[view convertPoint:event.locationInWindow fromView:nil];
    auto t=event.type;
    if(t==NSEventTypeScrollWheel){
        wheelX+=event.scrollingDeltaX;wheelY+=event.scrollingDeltaY;
    }
    bool push=t==NSEventTypeLeftMouseDown||t==NSEventTypeRightMouseDown||t==NSEventTypeOtherMouseDown;
    bool lift=t==NSEventTypeLeftMouseUp||t==NSEventTypeRightMouseUp||t==NSEventTypeOtherMouseUp;
    if(push||lift){
        NSUInteger i=(t==NSEventTypeLeftMouseDown||t==NSEventTypeLeftMouseUp)?0:
                     (t==NSEventTypeRightMouseDown||t==NSEventTypeRightMouseUp)?1:event.buttonNumber;
        if(i>=3)return;
        mouseHeld[i]=push;
        if(push)mouseTap[i]=true;else mouseLift[i]=true;
    }
    if(t==NSEventTypeFlagsChanged){
        auto modifier=[&](const str& name,NSEventModifierFlags flag){
            if(event.modifierFlags&flag){
                if(held.insert(name).second)taps.insert(name);
            }else if(held.erase(name))lifts.insert(name);
        };
        modifier("shift",NSEventModifierFlagShift);
        modifier("ctrl",NSEventModifierFlagControl);
        modifier("alt",NSEventModifierFlagOption);
        modifier("cmd",NSEventModifierFlagCommand);
    }
    if(event.type==NSEventTypeLeftMouseDown){
        downX=p.x;downY=p.y;down=armed=YES;
    }else if(event.type==NSEventTypeLeftMouseUp){
        upX=p.x;upY=p.y;click=armed;down=armed=false;
    }else if(event.type==NSEventTypeKeyDown){
        auto name=keyName(event);
        if((event.modifierFlags&NSEventModifierFlagCommand)&&(name=="q"||name=="w")){close();return;}
        if(!event.isARepeat)taps.insert(name);
        held.insert(name);
    }else if(event.type==NSEventTypeKeyUp){auto name=keyName(event);held.erase(name);lifts.insert(name);}
}
static void events(double deadline){
    resetInputEdges();
    do{
        @autoreleasepool{
            double wait=win.miniaturized?.1:std::max(0.,deadline-clockNow());
            NSEvent *event=[NSApp nextEventMatchingMask:NSEventMaskAny untilDate:[NSDate dateWithTimeIntervalSinceNow:wait] inMode:NSDefaultRunLoopMode dequeue:YES];
            if(!event && !win.miniaturized)break;
            if(event){
                trackInput(event);
                if(!running)return;
                [NSApp sendEvent:event];
            }
            if(!win.visible&&!win.miniaturized){running=false;return;}
        }
    }while(running);
    if(!win.keyWindow){held.clear();for(auto& b:mouseHeld)b=false;down=armed=click=false;}
    auto p=[view convertPoint:win.mouseLocationOutsideOfEventStream fromView:nil];
    mx=p.x;my=p.y;
    resize();
    [NSApp updateWindows];
}
void window(const str& title,i64 width,i64 height){
    if(win)error("Only one window is supported");
    if(width<1||height<1||width>16384||height>16384)error("Invalid window dimensions");
    @autoreleasepool{
        if(const char *limit=getenv("CELER_CANVAS_FRAMES"))frameLimit=unsigned(strtoul(limit,nullptr,10));
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp finishLaunching];
        NSRect bounds=NSMakeRect(0,0,width,height);
        win=[[NSWindow alloc] initWithContentRect:bounds styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskResizable|NSWindowStyleMaskMiniaturizable backing:NSBackingStoreBuffered defer:NO];
        win.releasedWhenClosed=NO;win.title=utf(title);
        view=[[CanvasView alloc] initWithFrame:bounds];
        win.contentView=view;[win makeFirstResponder:view];
        initMetal();[win center];[win makeKeyAndOrderFront:nil];
        [NSApp activateIgnoringOtherApps:YES];
        resize();running=true;start=last=clockNow();
        clear(0x10121C);camera(0,0,5,0,0,0);
    }
}
void close(){running=false;[win close];}
// Count submitted frames using wall time, independently of the clamped simulation step.
i64 fps(){return measuredFPS;}
static void sampleRate(double stamp){
    if(!sampleTime){sampleTime=stamp;sampleFrames=frames;}
    double span=stamp-sampleTime;
    if(span>=.5){
        measuredFPS=std::llround((frames-sampleFrames)/span);
        sampleFrames=frames;sampleTime=stamp;
    }
}
bool frame(i64 fps){
    requireWindow();
    if(!running)return false;
    if(fps<0||fps>240)error("Expected 0 (uncapped) or 1 to 240 frames per second");
    // Disable both pacing mechanisms only on explicit request.
    if(layer.displaySyncEnabled!=(fps!=0))layer.displaySyncEnabled=fps!=0;
    @autoreleasepool{
        if(looping)present();
        if(!running)return false;
        events(looping&&fps?last+1./fps:0);
        if(!running)return false;
        double stamp=clockNow();dt=looping?std::min(.25,stamp-last):0.;
        sampleRate(stamp);
        last=stamp;now=stamp-start;looping=true;
        vertices.clear();batches.clear();
        updateScene();return running;
    }
}
void finish(){
    if(!win||!running)return;
    present();
    if(!looping){
        while(running){
            @autoreleasepool{
                auto old=layer.drawableSize;
                events(clockNow()+(hasScene()?1./60:.25));
                if(running)updateScene();
                if(running && (frameLimit||hasScene()||!CGSizeEqualToSize(old,layer.drawableSize)))present();
            }
        }
    }
}
double width(){requireWindow();return w;}
double height(){requireWindow();return h;}
double time(){return now;}
double delta(){return dt;}
double mouse_x(){return mx;}
double mouse_y(){return my;}
bool mouse_down(i64 i){return i>=0&&i<3&&mouseHeld[i];}
bool mouse_pressed(i64 i){return i>=0&&i<3&&mouseTap[i];}
bool mouse_released(i64 i){return i>=0&&i<3&&mouseLift[i];}
double scroll_x(){return wheelX;}
double scroll_y(){return wheelY;}
bool released(const str& name){return lifts.count(name);}
bool clicked(){return click;}
bool key(const str& name){return held.count(name);}
bool pressed(const str& name){return taps.count(name);}
#include "media.inc"
#include "scene.inc"
}
