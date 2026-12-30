// Test the same encoder against a readable offscreen texture.
#include "../macos.mm"
#include <cassert>
int main(int argc,char **argv){
    @autoreleasepool {
        using namespace Canvas;
        window("Canvas test",480,340);
        scale=1;
        clear(0x10111A);
        rect(48,40,384,260,0x212237,24);
        circle(90,82,5,0x8CE4BE);
        text("COUNTER",106,73,14,0xBDBDE5);
        text("42",84,104,68,0xFFFFFF);
        button("Add 1",84,218,174,44,0x7044ED);
        button("Reset",272,218,124,44,0x41425E);
        cube(1.15,0.45,0,1.15,0xA779FF,0.35,0.6,0);
        auto spec=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatBGRA8Unorm width:480 height:340 mipmapped:NO];
        spec.usage=MTLTextureUsageRenderTarget;spec.storageMode=MTLStorageModeShared;
        auto target=[gpu newTextureWithDescriptor:spec];
        auto cmd=encode(target);[cmd commit];[cmd waitUntilCompleted];assert(!cmd.error);
        auto image=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:480 pixelsHigh:340 bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:480*4 bitsPerPixel:32];
        auto p=image.bitmapData;
        [target getBytes:p bytesPerRow:480*4 fromRegion:MTLRegionMake2D(0,0,480,340) mipmapLevel:0];
        for(int i=0;i<480*340;i++)std::swap(p[i*4],p[i*4+2]);
        assert(p[0]==16 && p[4*(82*480+90)]==140 && p[4*(230*480+105)]==112);
        if(argc==2)[[image representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:utf(argv[1]) atomically:YES];
        downX=upX=110;downY=upY=230;click=true;
        assert(button("Add 1",84,218,174,44,0x7044ED));
        assert(!button("Add 1",84,218,174,44,0x7044ED));
        auto label=Text("initial",10,10,18,0xffffff);
        auto alias=label;
        node(alias).text="edited";
        assert(node(label).text=="edited");
        obj_animate(label,110,NAN,1,NAN,"linear");
        auto begin=animations.at(label.ptr.get()).front().begin;
        tick(begin+.5);assert(std::abs(node(label).x-60)<.001);
        obj_animate(label,90,NAN,0,NAN,"smooth");
        tick(begin+2);assert(node(label).x==90);
        obj_fadeOut(label,0);assert(node(label).opacity==0);
        obj_remove(label);
        auto first=Button("bottom",100,210,110,40,0xffffff);
        auto top=Button("top",100,210,110,40,0xffffff);
        static int calls=0;
        onClick(top,[](){++calls;});
        click=true;updateScene();
        assert(!obj_clicked(first)&&obj_clicked(top)&&!clicked()&&calls==1);
        updateScene();assert(!obj_clicked(top)&&calls==1);
        obj_remove(top);obj_remove(first);updateScene();
        std::vector<Vertex> triangles;
        std::istringstream ascii("solid mesh\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid mesh");
        loadSTL(ascii,triangles);assert(triangles.size()==3);
        str bytes(134,0);bytes[80]=1;
        float one=1;
        memcpy(bytes.data()+108,&one,4);memcpy(bytes.data()+124,&one,4);
        std::istringstream binary(bytes);loadSTL(binary,triangles);
        assert(triangles.size()==6&&triangles[5].position.y==1);
        auto gem=Model("Studio/examples/assets/prism.obj",0,0,0,1);
        auto other=Model("Studio/examples/assets/prism.obj",0,0,0,1);
        assert(node(gem).resource==node(other).resource);
        obj_remove(other);
        auto tile=Texture("Studio/examples/assets/aurora.png");
        assert(node(tile).width==128);
        auto sprite=Sprite(tile,12,10,60,60);
        node(gem).ry=.48;
        clear(0);drawScene();
        assert(vertices.size()==6&&batches.size()==3);
        cmd=encode(target);[cmd commit];[cmd waitUntilCompleted];assert(!cmd.error);
        [target getBytes:p bytesPerRow:480*4 fromRegion:MTLRegionMake2D(0,0,480,340) mipmapLevel:0];
        assert(p[4*(40*480+40)]>90&&p[4*(140*480+240)]>50&&p[4*(200*480+240)]>50);
        if(argc==3){
            for(int i=0;i<480*340;i++)std::swap(p[i*4],p[i*4+2]);
            [[image representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:utf(argv[2]) atomically:YES];
        }
        auto sound=Music("Studio/examples/assets/tap.wav");
        obj_volume(sound,0);assert(obj_duration(sound)>.09);
        obj_play(sound,true);assert(obj_playing(sound));
        obj_pause(sound);obj_seek(sound,.01);obj_resume(sound);obj_stop(sound);
        assert(!obj_playing(sound));
        auto press=[](bool down){
            auto keyEvent=[NSEvent keyEventWithType:down?NSEventTypeKeyDown:NSEventTypeKeyUp
                location:NSZeroPoint modifierFlags:0 timestamp:clockNow() windowNumber:win.windowNumber
                context:nil characters:@" " charactersIgnoringModifiers:@" " isARepeat:NO keyCode:49];
            resetInputEdges();trackInput(keyEvent);
            auto mouseEvent=[NSEvent mouseEventWithType:down?NSEventTypeRightMouseDown:NSEventTypeRightMouseUp
                location:NSMakePoint(22,22) modifierFlags:0 timestamp:clockNow() windowNumber:win.windowNumber
                context:nil eventNumber:1 clickCount:1 pressure:1];
            trackInput(mouseEvent);
        };
        press(true);assert(key("space")&&pressed("space")&&mouse_pressed(1)&&mouse_down(1));
        resetInputEdges();assert(key("space")&&!pressed("space")&&mouse_down(1)&&!mouse_pressed(1));
        press(false);assert(!key("space")&&released("space")&&!mouse_down(1)&&mouse_released(1));
        auto model=Mesh("Studio/examples/assets/prism.obj");
        assert(node(model).resource==node(gem).resource);
        clear(0);
        mesh(model,0,0,0,0,0,0,2,1,1);
        mesh(model,1,0,0,0,0,0,1,1,1);
        mesh(model,10000,0,0,0,0,0,-2,1,1);
        assert(batches.size()==4&&batches[0].mesh==batches[2].mesh);
        assert(batches[0].transform.matrix.columns[0].x==2*batches[2].transform.matrix.columns[0].x);
        clear(0);
        rect(-500,0,10,10,0xffffff,0);
        assert(vertices.empty());
        auto stone=Mesh("example_games/SkyRelay3D/assets/sunstone.obj");
        for(int i=0;i<49;++i)
            mesh(stone,i==48?0:i%2?1:-1,0,0,0,0,0,.3,.3,.3);
        assert(batches.size()==49);
        cmd=encode(target);[cmd commit];[cmd waitUntilCompleted];assert(!cmd.error);
        [target getBytes:p bytesPerRow:480*4 fromRegion:MTLRegionMake2D(0,0,480,340) mipmapLevel:0];
        // The second instance and the first one past the inline buffer must both draw.
        bool visible[3]={};
        for(int y=0;y<340;y++)for(int x=0;x<480;x++){
            auto pixel=p+4*(480*y+x);
            if(pixel[0]||pixel[1]||pixel[2])visible[x<210?0:x>270?2:1]=true;
        }
        assert(visible[0]&&visible[1]&&visible[2]);
        assert(frame(0)&&!layer.displaySyncEnabled);
        assert(frame(60)&&layer.displaySyncEnabled);
        Canvas::close();
        puts("Canvas Metal, pixels and button OK");
    }
}
