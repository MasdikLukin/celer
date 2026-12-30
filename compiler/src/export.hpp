// Resource paths follow the executable, even when launched from another cwd.
#include <filesystem>
#ifdef _WIN32
#define NOMINMAX
#include <windows.h>
#elif defined(__APPLE__)
#include <mach-o/dyld.h>
#else
#include <unistd.h>
#endif
static void export_init(){
    namespace fs=std::filesystem;
#ifdef _WIN32
    SetConsoleOutputCP(CP_UTF8);
    SetConsoleCP(CP_UTF8);
    wchar_t path[32768];
    DWORD n=GetModuleFileNameW(nullptr,path,32768);
    if(!n||n>=32768)fail("Cannot locate application");
    auto base=fs::path(path).parent_path();
    auto assets=(base/"src").string();
    if(_putenv_s("CELER_ASSETS",assets.c_str()))fail("Cannot locate assets");
#else
#ifdef __APPLE__
    char path[4096];
    uint32_t n=sizeof(path);
    if(_NSGetExecutablePath(path,&n))fail("Cannot locate application");
    auto base=fs::canonical(path).parent_path();
#ifdef CELER_APP
    base=base.parent_path()/"Resources";
#endif
#else
    auto base=fs::read_symlink("/proc/self/exe").parent_path();
#endif
    if(setenv("CELER_ASSETS",(base/"src").c_str(),1))fail("Cannot locate assets");
#endif
}
