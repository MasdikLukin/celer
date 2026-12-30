import AppKit
let dir=CommandLine.arguments[1]
for s in [16,32,128,256,512] {
 for factor in [1,2] {
    let n=s*factor
    let b=NSBitmapImageRep(bitmapDataPlanes:nil,pixelsWide:n,pixelsHigh:n,bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,bytesPerRow:0,bitsPerPixel:0)!
    let g=NSGraphicsContext(bitmapImageRep:b)!.cgContext
    g.scaleBy(x:CGFloat(n)/44,y:CGFloat(n)/44)
    g.addPath(CGPath(roundedRect:CGRect(x:2,y:2,width:40,height:40),cornerWidth:9,cornerHeight:9,transform:nil))
    g.setFillColor(CGColor(red:0.105,green:0.10,blue:0.19,alpha:1));g.fillPath()
    func face(_ rgb:[CGFloat],_ points:[CGFloat]){
        for i in stride(from:0,to:points.count,by:2){
            let p=CGPoint(x:points[i]+6,y:38-points[i+1])
            if i==0 {g.move(to:p)}else{g.addLine(to:p)}
        }
        g.closePath();g.setFillColor(CGColor(red:rgb[0],green:rgb[1],blue:rgb[2],alpha:1));g.fillPath()
    }
    face([0.74,0.56,1],[1,8,16,0,30,7,24,11,16,7,7,12,7,20,16,25,30,17,30,24,16,32,1,24])
    face([0.53,0.28,0.99],[1,8,7,12,7,20,16,25,16,32,1,24])
    face([0.59,0.36,1],[30,7,30,14,13,23,13,16])
    let name="icon_\(s)x\(s)"+(factor==2 ? "@2x":"")+".png"
    try b.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:dir+"/"+name))
 }
}
