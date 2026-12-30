// End-to-end CPU submission + GPU completion, without display pacing.
#include "../../canvas/macos.mm"
int main(){
    @autoreleasepool {
        using namespace Canvas;
        window("Celer Canvas benchmark",640,360);
        auto desc=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatBGRA8Unorm width:1280 height:720 mipmapped:NO];
        desc.usage=MTLTextureUsageRenderTarget;
        desc.storageMode=MTLStorageModePrivate;
        auto target=[gpu newTextureWithDescriptor:desc];
        for(int scene=0;scene<6;++scene){
            std::vector<Canvas::Handle> objects;
            if(scene==2)for(int j=0;j<2000;j++)
                objects.push_back(Circle((j%64)*10+5,(j/64)*11+5,4,0x79DDFF));
            if(scene==3)for(int j=0;j<100;j++)
                objects.push_back(Model("Studio/examples/assets/prism.obj",(j%10-4.5)*.52,(j/10-4.5)*.52,0,.16));
            if(scene>=4)for(int j=0;j<1000;j++)
                objects.push_back(Model("example_games/SkyRelay3D/assets/sunstone.obj",(j%40-19.5)*.12+(scene==5?100:0),(j/40-12)*.12,0,.05));
            std::vector<double> times;
            for(int i=-10;i<120;++i){
                @autoreleasepool {
                    double startTime=clockNow();
                    clear(0x10111a);
                    if(scene==0){
                        for(int j=0;j<2000;j++)
                            circle((j%64)*10+5, (j/64)*11+5+sin(i*.1+j),4,0x79DDFF);
                    }else if(scene==1){
                        for(int j=0;j<100;j++)
                            cube((j%10-4.5)*.52,(j/10-4.5)*.52,0,.32,0x9966FF,.34,i*.02,0);
                    }
                    if(scene>=2){
                        updateScene();
                        for(size_t j=0;j<objects.size();j++){
                            if(scene==2)node(objects[j]).y=(j/64)*11+5+sin(i*.1+j);
                            else node(objects[j]).ry=i*.02;
                        }
                        drawScene();
                    }
                    auto cmd=encode(target);
                    [cmd commit];[cmd waitUntilCompleted];
                    if(cmd.error)error(cmd.error.localizedDescription.UTF8String);
                    if(i>=0)times.push_back((clockNow()-startTime)*1000);
                }
            }
            std::sort(times.begin(),times.end());
            for(auto& o:objects)obj_remove(o);
            updateScene();
            const char *labels[]={"2000 circles","100 cubes","2000 retained circles","100 textured models","1000 same meshes","1000 outside"};
            printf("%s %s median %.3f ms p95 %.3f ms\n",gpu.name.UTF8String,labels[scene],(times[59]+times[60])/2,times[113]);
        }
        Canvas::close();
    }
}
