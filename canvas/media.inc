// Included inside Canvas. Resources survive as long as a handle or scene node uses them.
namespace fs=std::filesystem;
struct Resource {
    id<MTLTexture> texture=nil;
    AVAudioPlayer *player=nil;
    id<MTLBuffer> mesh=nil;
    std::vector<Batch> parts;
    float3 center{},extent{};
    std::vector<std::shared_ptr<Resource>> maps;
};
using Asset=std::shared_ptr<Resource>;
static fs::path assetPath(const str& name){
    fs::path p(name);
    if(p.is_relative())if(const char *base=getenv("CELER_ASSETS"))p=fs::path(base)/p;
    return p.lexically_normal();
}
static NSURL *fileURL(const fs::path& p){return [NSURL fileURLWithPath:utf(p.string())];}
static Asset loadTexture(const fs::path& p){
    requireWindow();
    static std::unordered_map<str,std::weak_ptr<Resource>> cache;
    auto& entry=cache[p.string()];
    if(auto old=entry.lock())return old;
    @autoreleasepool{
        static MTKTextureLoader *loader=[[MTKTextureLoader alloc] initWithDevice:gpu];
        NSError *failure=nil;
        auto a=std::make_shared<Resource>();
        a->texture=[loader newTextureWithContentsOfURL:fileURL(p)
            options:@{MTKTextureLoaderOptionGenerateMipmaps:@YES,MTKTextureLoaderOptionSRGB:@NO,MTKTextureLoaderOptionOrigin:MTKTextureLoaderOriginTopLeft}
            error:&failure];
        if(!a->texture)error(("Cannot load texture "+p.string()+": "+failure.localizedDescription.UTF8String).c_str());
        entry=a;return a;
    }
}
static Handle make(const str& kind){
    Handle result{std::make_shared<State>()};
    result.ptr->kind=kind;return result;
}
State& node(const Handle& h){
    if(!h.ptr||h.ptr->removed)error("Empty or removed Canvas object");
    return *h.ptr;
}
Handle Texture(const str& path){
    auto t=make("Texture");auto& s=node(t);
    s.resource=loadTexture(assetPath(path));
    s.width=s.resource->texture.width;s.height=s.resource->texture.height;
    return t;
}
static void picture(const Resource& a,double x,double y,double width,double height,double angle,double opacity,bool flip=false){
    quad(x,y,width?width:a.texture.width,height?height:a.texture.height,
        float4{1,1,1,float(std::clamp(opacity,0.,1.))},0,angle,a.texture,true,flip);
}
void image(Handle t,double x,double y,double width,double height,double angle,double opacity,bool flip){
    picture(*node(t).resource,x,y,width,height,angle,opacity,flip);
}

static Handle audio(const str& kind,const str& path){
    @autoreleasepool{
        auto h=make(kind);auto a=std::make_shared<Resource>();
        NSError *failure=nil;
        a->player=[[AVAudioPlayer alloc] initWithContentsOfURL:fileURL(assetPath(path)) error:&failure];
        if(!a->player)error(("Cannot load audio "+path+": "+failure.localizedDescription.UTF8String).c_str());
        [a->player prepareToPlay];node(h).resource=a;return h;
    }
}
Handle Sound(const str& path){return audio("Sound",path);}
Handle Music(const str& path){return audio("Music",path);}
static AVAudioPlayer *player(const Handle& h){return node(h).resource->player;}
void obj_play(Handle h,bool repeat){
    auto p=player(h);p.numberOfLoops=repeat?-1:0;p.currentTime=0;
    if(![p play])error("Audio playback unavailable");
}
void obj_pause(Handle h){[player(h) pause];}
void obj_resume(Handle h){if(![player(h) play])error("Audio playback unavailable");}
void obj_stop(Handle h){[player(h) stop];player(h).currentTime=0;}
bool obj_playing(Handle h){return player(h).playing;}
void obj_volume(Handle h,double level){player(h).volume=std::clamp(level,0.,1.);}
void obj_seek(Handle h,double seconds){player(h).currentTime=std::clamp(seconds,0.,player(h).duration);}
double obj_duration(Handle h){return player(h).duration;}

// Wavefront loader. Material runs reference one immutable Metal vertex buffer.
struct Material{float4 tint={1,1,1,1};Asset map;};
using Materials=std::unordered_map<str,Material>;
static str remainderOfLine(std::istream& input){
    str s;std::getline(input>>std::ws,s);s.erase(s.find_last_not_of(" \r\t")+1);return s;
}
static void library(const fs::path& p,Materials& materials){
    std::ifstream input(p);
    if(!input)error(("Cannot open MTL "+p.string()).c_str());
    Material *m=nullptr;str row,op;
    while(std::getline(input,row)){
        std::istringstream line(row.substr(0,row.find('#')));
        if(!(line>>op))continue;
        if(op=="newmtl")m=&materials[remainderOfLine(line)];
        else if(m&&op=="Kd"){
            float r,g,b;if(!(line>>r>>g>>b))error("Invalid MTL Kd");
            m->tint={r,g,b,1};
        }else if(m&&op=="map_Kd")m->map=loadTexture(p.parent_path()/remainderOfLine(line));
    }
}
static size_t indexOf(const str& field,size_t count){
    char *end=nullptr;auto i=strtol(field.c_str(),&end,10);
    if(*end||!i||i>long(count)||i < -long(count))error("Invalid OBJ vertex or UV index");
    return i<0?count+i:i-1;
}
// STL stores unindexed triangles. Binary files have an 80-byte header and
// a little-endian count followed by 50 bytes per triangle.
static void loadSTL(std::istream& file,std::vector<Vertex>& data){
    auto triangle=[&](float3 a,float3 b,float3 c){
        float3 n=simd_cross(b-a,c-a);
        float length=simd_length(n);
        if(!std::isfinite(length))error("Invalid STL coordinates");
        if(length==0)return;
        float light=.5f+.5f*std::abs(simd_dot(n/length,float3{-.42f,.79f,.44f}));
        for(auto v:{a,b,c})data.push_back({{v.x,v.y,v.z,1},{light,light,light,1},{0,0,0,-3},{}});
    };
    file.seekg(0,std::ios::end);
    auto bytes=file.tellg();
    uint32_t count=0;
    file.seekg(80);
    if(file.read(reinterpret_cast<char*>(&count),4)&&bytes==std::streamoff(84+50ULL*count)){
        if(count>gpu.maxBufferLength/(3*sizeof(Vertex)))error("STL exceeds GPU buffer limit");
        data.reserve(size_t(count)*3);
        for(uint32_t i=0;i<count;i++){
            float values[12];
            if(!file.read(reinterpret_cast<char*>(values),48))error("Truncated STL");
            file.ignore(2);
            auto at=[&](int j){return float3{values[j],values[j+1],values[j+2]};};
            triangle(at(3),at(6),at(9));
        }
    }else{
        file.clear();file.seekg(0);
        str op;float3 v[3];int i=0;
        while(file>>op){
            if(op!="vertex")continue;
            float x,y,z;
            if(!(file>>x>>y>>z))error("Invalid STL vertex");
            v[i++]=float3{x,y,z};
            if(i==3){triangle(v[0],v[1],v[2]);i=0;}
        }
        if(i)error("Incomplete STL triangle");
    }
}
static void loadOBJ(std::ifstream& file,const fs::path& p,Resource& result,std::vector<Vertex>& data){
    Materials materials;str row,op,name,token;
    std::vector<float3> points;std::vector<float2> uv;
    std::vector<Vertex> polygon;
    while(std::getline(file,row)){
        std::istringstream line(row.substr(0,row.find('#')));
        if(!(line>>op))continue;
        float x,y,z;
        if(op=="v"){
            if(!(line>>x>>y>>z))error("Invalid OBJ position");
            points.push_back(float3{x,y,z});
        }else if(op=="vt"){
            if(!(line>>x>>y))error("Invalid OBJ texture coordinate");
            uv.push_back(float2{x,1-y});
        }else if(op=="mtllib")library(p.parent_path()/remainderOfLine(line),materials);
        else if(op=="usemtl")name=remainderOfLine(line);
        else if(op=="f"){
            auto& m=materials[name];polygon.clear();
            while(line>>token){
                auto slash=token.find('/');
                auto v=points[indexOf(token.substr(0,slash),points.size())];
                float2 t{};
                if(slash!=str::npos){
                    auto field=token.substr(slash+1,token.find('/',slash+1)-slash-1);
                    if(!field.empty())t=uv[indexOf(field,uv.size())];
                }
                polygon.push_back({{v.x,v.y,v.z,1},m.tint,{0,0,0,m.map?-4.f:-3.f},t});
            }
            if(polygon.size()<3)error("Incomplete OBJ face");
            auto tex=m.map?m.map->texture:white;
            auto& parts=result.parts;
            if(parts.empty()||parts.back().tex!=tex)parts.push_back({data.size(),0,tex,true});
            for(size_t i=2;i<polygon.size();++i){
                auto a=polygon[0],b=polygon[i-1],c=polygon[i];
                float3 n=simd_cross(b.position.xyz-a.position.xyz,c.position.xyz-a.position.xyz);
                if(simd_length_squared(n)<1e-20f)continue;
                float light=.5f+.5f*std::abs(simd_dot(simd_normalize(n),float3{-.42f,.79f,.44f}));
                for(auto v:{a,b,c}){v.color.xyz*=light;data.push_back(v);}
                parts.back().count+=3;
            }
        }
    }
    for(auto& pair:materials)if(pair.second.map)result.maps.push_back(pair.second.map);
}

static Asset loadModel(const fs::path& p){
    static std::unordered_map<str,std::weak_ptr<Resource>> cache;
    auto& entry=cache[p.string()];
    if(auto old=entry.lock())return old;
    std::ifstream file(p);
    if(!file)error(("Cannot open model "+p.string()).c_str());
    auto result=std::make_shared<Resource>();
    std::vector<Vertex> data;
    auto ext=p.extension().string();
    std::transform(ext.begin(),ext.end(),ext.begin(),[](unsigned char c){return std::tolower(c);});
    if(ext==".stl"){
        loadSTL(file,data);
        result->parts.push_back({0,data.size(),white,true});
    }else if(ext==".obj")loadOBJ(file,p,*result,data);
    else error("Expected a .obj or .stl model");
    if(data.empty())error("Expected a model with non-degenerate faces");
    float3 lo=data.front().position.xyz,hi=lo;
    for(const auto& vertex:data){
        lo=simd_min(lo,vertex.position.xyz);
        hi=simd_max(hi,vertex.position.xyz);
    }
    result->center=(lo+hi)*.5f;
    result->extent=(hi-lo)*.5f;
    result->mesh=[gpu newBufferWithBytes:data.data() length:data.size()*sizeof(Vertex) options:MTLResourceStorageModeShared];
    if(!result->mesh)error("Model buffer allocation failed");
    entry=result;return result;
}
static float4 project(float3 v,float weight){
    float d=simd_dot(v,forward);
    return {float(1.7320508*h/w)*simd_dot(v,right),1.7320508f*simd_dot(v,up),
            (d-.05f*weight)*(1000.f/999.95f),d};
}
Handle Mesh(const str& path){
    requireWindow();
    auto h=make("Mesh");node(h).resource=loadModel(assetPath(path));return h;
}
static void drawModel(const State& s,float3 scale){
    auto q=simd_quaternion(float(s.rz),float3{0,0,1})*simd_quaternion(float(s.ry),float3{0,1,0})*simd_quaternion(float(s.rx),float3{1,0,0});
    float4x4 mat;
    for(int i=0;i<3;i++){float3 axis{};axis[i]=scale[i];mat.columns[i]=project(simd_act(q,axis),0);}
    mat.columns[3]=project(float3{float(s.x),float(s.y),float(s.z)}-eye,1);
    // Bound the transformed box in homogeneous coordinates. Reject only if
    // the entire box lies outside a clip plane, including for mirrored models.
    const auto& asset=*s.resource;
    float4 center=simd_mul(mat,float4{asset.center.x,asset.center.y,asset.center.z,1});
    float4 radius=simd_abs(mat.columns[0])*asset.extent.x+
                  simd_abs(mat.columns[1])*asset.extent.y+
                  simd_abs(mat.columns[2])*asset.extent.z;
    float limit=center.w+radius.w+1e-4f;
    if(fabsf(center.x)>limit+radius.x || fabsf(center.y)>limit+radius.y ||
       center.z+radius.z< -1e-4f || center.z-radius.z>limit)return;
    for(const auto& part:s.resource->parts){
        auto b=part;
        b.mesh=s.resource->mesh;b.transform={mat,{1,1,1,opacityFactor}};
        batches.push_back(b);
    }
}

static void drawModel(const State& s){
    float k=s.scale;drawModel(s,float3{k,k,k});
}
// Mesh handles retain the GPU resource. Submit one transform per instance.
void mesh(Handle asset,double x,double y,double z,double rx,double ry,double rz,double sx,double sy,double sz){
    auto& s=node(asset);
    s.x=x;s.y=y;s.z=z;s.rx=rx;s.ry=ry;s.rz=rz;
    drawModel(s,float3{float(sx),float(sy),float(sz)});
}
