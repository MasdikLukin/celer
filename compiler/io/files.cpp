#include "prelude.hpp"
#include <filesystem>
#include <sys/stat.h>
#include <unistd.h>
#include <fcntl.h>
#ifdef _WIN32
#include <io.h>
#include <random>
#define lseek _lseeki64
#endif

namespace IO {
namespace fs=std::filesystem;
[[noreturn]] static void error(const str& message){fail(("IO: "+message).c_str());}
[[noreturn]] static void systemError(const str& path){
    int e=errno;if(e==ENOENT)throw cel_failure("FileNotFoundError","IO: "+path+": "+std::strerror(e));error(path+": "+std::strerror(e));
}
static const str& rootPath(){
    static const str root=[]{
        auto p=std::getenv("CELER_ASSETS");
        return p&&*p?fs::absolute(p).string():fs::current_path().string();
    }();
    return root;
}
str path_cwd(){return rootPath();}
str path_join(const str& a,const str& b){return (fs::path(a)/b).string();}
str path_join(const str& a,const str& b,const str& c){return (fs::path(a)/b/c).string();}
str path_name(const str& p){return fs::path(p).filename().string();}
str path_parent(const str& p){return fs::path(p).parent_path().string();}
str path_stem(const str& p){return fs::path(p).stem().string();}
str path_extension(const str& p){return fs::path(p).extension().string();}
str path_with_extension(const str& p,const str& ext){return fs::path(p).replace_extension(ext).string();}
str path_normalize(const str& p){return fs::path(p).lexically_normal().string();}
bool path_is_absolute(const str& p){return fs::path(p).is_absolute();}
static str resolve(const str& p){
    if(p.empty())error("Empty path");
#ifdef _WIN32
    return path_join(rootPath(),p);
#else
    if(p[0]=='/')return p;
    static const str prefix=rootPath().back()=='/'?rootPath():rootPath()+"/";
    return prefix+p;
#endif
}
str path_absolute(const str& p){return path_normalize(resolve(p));}
str path_relative(const str& p,const str& base){return fs::path(path_absolute(p)).lexically_relative(path_absolute(base)).string();}
bool fs_exists(const str& p){return fs::exists(resolve(p));}
bool fs_is_file(const str& p){return fs::is_regular_file(resolve(p));}
bool fs_is_dir(const str& p){return fs::is_directory(resolve(p));}
void fs_mkdir(const str& p){fs::create_directories(resolve(p));}
void fs_rmdir(const str& p){if(::rmdir(resolve(p).c_str()))systemError(p);}
void fs_remove(const str& p){if(::unlink(resolve(p).c_str()))systemError(p);}
void fs_copy(const str& a,const str& b){fs::copy_file(resolve(a),resolve(b));}
void fs_move(const str& a,const str& b){
    auto src=resolve(a),dst=resolve(b);
#ifdef __APPLE__
    if(!renamex_np(src.c_str(),dst.c_str(),RENAME_EXCL))return;
    if(errno!=EXDEV)systemError(a+" -> "+b);
#else
    if(fs::exists(fs::symlink_status(dst)))error("Destination exists: "+b);
    if(!::rename(src.c_str(),dst.c_str()))return;
    if(errno!=EXDEV)systemError(a+" -> "+b);
#endif
    if(!fs::is_regular_file(fs::symlink_status(src)))error("Cross-volume moves require a regular file");
    fs_copy(a,b);fs_remove(a);
}
void fs_rename(const str& a,const str& b){fs_move(a,b);}
i64 fs_size(const str& p){return fs::file_size(resolve(p));}
i64 fs_modified(const str& p){
    struct stat info{};
    if(stat(resolve(p).c_str(),&info))systemError(p);
    return info.st_mtime;
}
Strings fs_list_dir(const str& p){
    Strings names;
    for(const auto& file:fs::directory_iterator(resolve(p))){
        str name=file.path().filename().string();validate_utf8(name);
        names.append(std::move(name));
    }
    std::sort(names.data().begin(),names.data().end());
    return names;
}
str fs_temp_dir(){
#ifdef _WIN32
    std::random_device random;
    for(int i=0;i<32;i++){
        auto dir=fs::temp_directory_path()/("celer-"+std::to_string(random())+"-"+std::to_string(random()));
        if(fs::create_directory(dir))return dir.string();
    }
    error("Cannot allocate temporary directory");
#else
    str pattern=(fs::temp_directory_path()/"celer-XXXXXX").string();
    if(!mkdtemp(pattern.data()))systemError(pattern);
    return pattern;
#endif
}

// One bounded buffer per handle. pos/end describe unread bytes on input,
// or end bytes pending on output. Bypass it for large contiguous transfers.
struct Stream {
    str path;
    int fd=-1;
    bool reading=false,appending=false;
    std::vector<char> buffer;
    size_t pos=0,end=0;
    ~Stream(){
        if(fd>=0){
            if(!reading&&end&&!drain(buffer.data(),end))
                std::fprintf(stderr,"IO: flush failed: %s\n",path.c_str());
            if(::close(fd))std::fprintf(stderr,"IO: close failed: %s\n",path.c_str());
        }
    }
    void checked()const{
        if(fd<0)error("Closed file: "+path);
    }
    void input()const{
        checked();if(!reading)error("Not open for reading: "+path);
    }
    size_t pull(void* target,size_t count){
        ssize_t n;
        do{n=::read(fd,target,std::min(count,size_t(1)<<30));}while(n<0&&errno==EINTR);
        if(n<0)systemError(path);
        return n;
    }
    bool available(){
        if(pos==end){pos=0;end=pull(buffer.data(),buffer.size());}
        return pos<end;
    }
    size_t read(void* target,size_t count){
        size_t done=0;
        while(done<count){
            auto out=static_cast<char*>(target)+done;
            if(pos==end&&count-done>=buffer.size()){
                auto n=pull(out,count-done);
                if(!n)break;
                done+=n;
            }else{
                if(!available())break;
                size_t n=std::min(count-done,end-pos);
                memcpy(out,buffer.data()+pos,n);pos+=n;done+=n;
            }
        }
        return done;
    }
    bool drain(const char* src,size_t count){
        while(count){
            ssize_t n=::write(fd,src,std::min(count,size_t(1)<<30));
            if(n<0&&errno==EINTR)continue;
            if(n<=0)return false;
            src+=n;count-=n;
        }
        return true;
    }
    void flush(){
        checked();
        if(!reading&&end&&!drain(buffer.data(),std::exchange(end,0)))systemError(path);
    }
    void write(const void* data,size_t n){
        checked();
        if(reading)error("Not open for writing: "+path);
        if(!n)return;
        if(n>buffer.size()-end)flush();
        if(n>=buffer.size()){
            if(!drain(static_cast<const char*>(data),n))systemError(path);
        }else{
            memcpy(buffer.data()+end,data,n);end+=n;
        }
    }
};
template<> str File::show()const{return value().path;}
File fs_open(const str& path,const str& mode,i64 size){
    if(mode!="r"&&mode!="w"&&mode!="a"&&mode!="rb"&&mode!="wb"&&mode!="ab")error("Expected r, w, a, rb, wb or ab");
    if(size<1||size>64*1024*1024)error("Buffer size must be 1..67108864 bytes");
    auto s=std::make_shared<Stream>();
    s->path=resolve(path);s->reading=mode[0]=='r';s->appending=mode[0]=='a';
    s->buffer.resize(size);
    int flags=s->reading?O_RDONLY:O_WRONLY|O_CREAT|(mode[0]=='a'?O_APPEND:O_TRUNC);
#ifdef _WIN32
    s->fd=::_open(s->path.c_str(),flags|_O_BINARY|_O_NOINHERIT,0666);
#else
    s->fd=::open(s->path.c_str(),flags|O_CLOEXEC,0666);
#endif
    if(s->fd<0)systemError(s->path);
    if(mode[0]=='a')::lseek(s->fd,0,SEEK_END);
    return {s};
}
bool fs_File_closed(const File& h){return h.value().fd<0;}
void fs_File_close(const File& h){
    auto& s=h.value();
    if(s.fd>=0){
        s.flush();
        if(::close(std::exchange(s.fd,-1)))systemError(s.path);
        std::vector<char>().swap(s.buffer);
    }
}
void fs_File_flush(const File& h){h.value().flush();}
i64 fs_File_tell(const File& h){
    auto& s=h.value();s.checked();
    if(s.appending)s.flush();
    auto offset=::lseek(s.fd,0,SEEK_CUR);
    if(offset<0)systemError(s.path);
    return s.reading?offset-i64(s.end-s.pos):offset+i64(s.end);
}
void fs_File_seek(const File& h,i64 offset){
    auto& s=h.value();
    if(offset<0)error("Negative file offset");
    s.flush();
    if(::lseek(s.fd,offset,SEEK_SET)<0)systemError(s.path);
    s.pos=s.end=0;
}
bool fs_File_has_next(const File& h){
    auto& s=h.value();s.input();return s.available();
}
str fs_File_read_line(const File& h){
    auto& s=h.value();s.input();
    str line;
    while(s.available()){
        const char* begin=s.buffer.data()+s.pos;
        auto nl=static_cast<const char*>(memchr(begin,'\n',s.end-s.pos));
        size_t n=nl?size_t(nl-begin):s.end-s.pos;
        if(line.size()+n>text_limit+1)error("Line exceeds Celer text limit");
        if(nl && line.empty() && n<=text_limit){
            s.pos+=n+1;
            str result(begin,n-(n && begin[n-1]=='\r'));
            validate_utf8(result);return result;
        }
        line.append(begin,n);s.pos+=n;
        if(nl){
            ++s.pos;
            if(!line.empty()&&line.back()=='\r')line.pop_back();
            break;
        }
    }
    if(line.size()>text_limit)error("Line exceeds Celer text limit");
    validate_utf8(line);return line;
}
// Read into final storage. Use the file size as a hint only: files can grow,
// shrink or report no size (e.g. pipes).
template<class Container> static void readAll(Stream& s,Container& out,size_t limit){
    s.input();
    struct stat info{};
    size_t next=65536;
    if(!fstat(s.fd,&info)&&S_ISREG(info.st_mode)){
        auto pos=::lseek(s.fd,0,SEEK_CUR)-i64(s.end-s.pos);
        if(pos>=0&&info.st_size>pos)next=info.st_size-pos;
        if(next>limit)error("File too large for text, use open() and read_line() or read_bytes()");
    }
    for(;;){
        size_t old=out.size();
        size_t count=std::min(next,limit-old);
        out.resize(old+count);
        size_t n=s.read(out.data()+old,count);
        out.resize(old+n);
        if(n<count||!s.available())break;
        if(out.size()==limit)error("File exceeds Celer text limit");
        next=65536;
    }
}
str fs_File_read(const File& h){
    str out;readAll(h.value(),out,text_limit);validate_utf8(out);return out;
}
Bytes fs_File_read_bytes(const File& h,i64 count){
    if(count<0||count>67108864)error("Chunk size must be 0..67108864 bytes");
    auto& s=h.value();s.input();
    Bytes out;out.data().resize(count);
    if(count)out.data().resize(s.read(out.data().data(),count));
    return out;
}
void fs_File_write(const File& h,const str& text){h.value().write(text.data(),text.size());}
void fs_File_write_line(const File& h,const str& text){fs_File_write(h,text);h.value().write("\n",1);}
void fs_File_write_bytes(const File& h,const Bytes& data){h.value().write(data.data().data(),data.data().size());}
static Bytes checkedBytes(const cel_list<i64>& data){
    Bytes bytes;bytes.reserve(data.size());
    for(auto v:data.data()){
        if(v<0||v>255)error("Byte outside 0..255");
        bytes.append(u8(v));
    }
    return bytes;
}
void fs_File_write_bytes(const File& h,const cel_list<i64>& data){fs_File_write_bytes(h,checkedBytes(data));}
str fs_read(const str& path){auto h=fs_open(path,"r",8192);return fs_File_read(h);}
str fs_read_text(const str& path){return fs_read(path);}
Bytes fs_read_bytes(const str& path){
    auto h=fs_open(path,"rb",8192);Bytes out;
    readAll(h.value(),out.data(),out.data().max_size());return out;
}
Strings fs_read_lines(const str& path){
    auto h=fs_open(path,"r",65536);Strings lines;
    while(fs_File_has_next(h))lines.append(fs_File_read_line(h));
    return lines;
}
void fs_write_lines(const str& path,const Strings& lines){
    auto h=fs_open(path,"w",65536);
    for(const auto& line:lines.data())fs_File_write_line(h,line);
    fs_File_close(h);
}
static void store(const str& path,const str& mode,const void* data,size_t size){
    auto h=fs_open(path,mode,8192);h.value().write(data,size);fs_File_close(h);
}
void fs_write(const str& p,const str& text){store(p,"w",text.data(),text.size());}
void fs_write_text(const str& p,const str& text){fs_write(p,text);}
void fs_append(const str& p,const str& text){store(p,"a",text.data(),text.size());}
void fs_write_bytes(const str& p,const Bytes& data){store(p,"wb",data.data().data(),data.data().size());}
void fs_write_bytes(const str& p,const cel_list<i64>& data){fs_write_bytes(p,checkedBytes(data));}
void fs_append_bytes(const str& p,const Bytes& data){store(p,"ab",data.data().data(),data.data().size());}
void fs_append_bytes(const str& p,const cel_list<i64>& data){fs_append_bytes(p,checkedBytes(data));}
#include "csv.inc"
}
