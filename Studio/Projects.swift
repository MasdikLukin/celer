import Cocoa
import WebKit

let fm = FileManager.default
let prefs = UserDefaults.standard
let samples = Bundle.main.bundleURL.deletingLastPathComponent().appendingPathComponent("examples")
struct Problem: LocalizedError {
    let message: String
    init(_ message:String){self.message=message}
    var errorDescription:String? { tr(message) }
}

func validName(_ name:String) throws {
    guard !name.isEmpty, !name.hasPrefix("."), !name.contains("/"), !name.contains(":"),
          name.rangeOfCharacter(from:.controlCharacters)==nil, name.utf8.count<=180 else {
        throw Problem("Укажите имя без пути и начальной точки.")
    }
}
func createProject(parent:URL,name:String,kind:String,hello:Bool) throws -> URL {
    try validName(name)
    let entries=["console":"main","empty":"main","play":"play","library":"lib","canvas":"main","scene":"main"]
    guard let module=entries[kind] else {throw Problem("Шаблон пока недоступен")}
    let dest=parent.appendingPathComponent(name)
    guard !fm.fileExists(atPath:dest.path) else {throw Problem("Такое имя уже занято. Выберите другое.")}
    let stage=parent.appendingPathComponent(".celer-"+UUID().uuidString)
    try fm.createDirectory(at:stage,withIntermediateDirectories:false)
    defer {try? fm.removeItem(at:stage)}
    for sub in ["src","tests","examples"] {
        try fm.createDirectory(at:stage.appendingPathComponent(sub),withIntermediateDirectories:false)
    }
    let entry="src/"+module+".cel"
    let escaped=name.replacingOccurrences(of:"\\",with:"\\\\").replacingOccurrences(of:"\"",with:"\\\"")
    let manifest="""
    [package]
    name = "\(escaped)"
    version = "0.1.0"
    celer = "0.1.3"
    edition = "1"

    [build]
    entry = "\(entry)"
    target = "native"

    """
    var code=hello ? "print(\"Hello, World!\")\n" : ""
    if kind=="canvas" || kind=="scene" {
        guard let template=Bundle.main.url(forResource:kind,withExtension:"cel",subdirectory:"templates") else {throw Problem("Шаблон пока недоступен")}
        code=try String(contentsOf:template,encoding:.utf8)
    }
    if kind=="play" {code+="\nvar x = 6\nprint(x * 7)\n"}
    if kind=="library" {code="/// Library constants\nconst VERSION = \"0.1.0\"\n"}
    for (file,content) in [entry:code,"celer.toml":manifest,"celer.lock":"# Celer 0.1.3\n","README.md":"# \(name)\n\nCeler 0.1.3 · \(entry)\n",".gitignore":"build/\n"] {
        try content.write(to:stage.appendingPathComponent(file),atomically:true,encoding:.utf8)
    }
    try fm.moveItem(at:stage,to:dest)
    return dest
}

extension Studio {
    func welcome(_ page:String="home"){
        studio.w.makeKeyAndOrderFront(nil)
        studio.send(page)
        studio.history()
    }
    func history(){
        var recent=prefs.stringArray(forKey:"recent") ?? []
        if fm.fileExists(atPath:samples.path) && !recent.contains(samples.path) && !prefs.bool(forKey:"hideSamples"){recent.append(samples.path)}
        send("history",["recent":recent,"pins":prefs.stringArray(forKey:"pins") ?? [],"parent":parent.path] as [String:Any])
    }
    func openProject(_ url:URL, file:URL?=nil) throws {
        let dir=url.standardizedFileURL.resolvingSymlinksInPath()
        guard (try? dir.resourceValues(forKeys:[.isDirectoryKey]).isDirectory)==true else {throw Problem("Папка проекта недоступна.")}
        var paths=prefs.stringArray(forKey:"recent") ?? []
        paths.removeAll{$0==dir.path}
        prefs.set([dir.path]+paths,forKey:"recent")
        if let current=studio.children.first(where:{$0.root.path==dir.path}){
            current.w.makeKeyAndOrderFront(nil)
            if let file {current.send(dir.path==samples.path ? "sample":"activate",current.register(file))}
        }else{
            let editor=Studio()
            editor.root=dir
            editor.initial=file
            studio.children.append(editor)
            editor.makeWindow()
        }
        studio.w.orderOut(nil)
    }
    func projectAction(_ cmd:String,_ id:String,_ args:[String:String]) throws {
        switch cmd {
        case "home","wizard":welcome(cmd)
        case "sample":
            let allowed=["native_vectors","matrices","palette","units","health","simulation","particles","solar_system","bouncing_balls","cube3d","pipeline","words","toolkit","measure","nullable","results","recovery","pairs","rounds","testing","hello","arithmetic","control","functions","recursion","mutual","overloads","scopes","strings","format","input","calculator","lists","arrays","dictionary","sets","tuples","comprehensions","structures","methods","vectors","colors","shapes","math","imports","wildcard","src/main","src/geometry","diagnostics","dense","characters","counter","poster","orbit","stage3d","motion","prism","sound","files","binary","streams","saves","tables","config"]
            guard self===studio,allowed.contains(id) else{return}
            let url=samples.appendingPathComponent(id+".cel")
            guard let info=try? url.resourceValues(forKeys:[.isRegularFileKey,.isSymbolicLinkKey]),
                  info.isRegularFile==true,info.isSymbolicLink != true else{throw Problem("Пример недоступен")}
            try openProject(samples,file:url)
        case "browse":
            let p=NSOpenPanel();p.canChooseDirectories=true;p.canChooseFiles=false;p.canCreateDirectories=true;p.directoryURL=parent
            if p.runModal() == .OK,let url=p.url {parent=url;send("location",url.path)}
        case "create":
            let dir=try createProject(parent:parent,name:id,kind:args["kind"] ?? "",hello:args["hello"]=="true")
            prefs.set(parent.path,forKey:"parent")
            try openProject(dir)
        case "pin","forget","recent":
            var paths=prefs.stringArray(forKey:"recent") ?? []
            guard paths.contains(id)||id==samples.path else{return}
            if cmd=="recent"{try openProject(URL(fileURLWithPath:id));return}
            var pins=prefs.stringArray(forKey:"pins") ?? []
            if cmd=="forget"{
                paths.removeAll{$0==id};pins.removeAll{$0==id}
                if id==samples.path{prefs.set(true,forKey:"hideSamples")}
                prefs.set(paths,forKey:"recent")
            }else if pins.contains(id){pins.removeAll{$0==id}}else{pins.append(id)}
            prefs.set(pins,forKey:"pins");history()
        case "mkdir","mkfile","rename","trash":
            guard self !== studio,let url=(id.isEmpty ? root : files[id]) else{return}
            let base=url.resolvingSymlinksInPath().standardizedFileURL.path
            guard base==root.path||base.hasPrefix(root.path+"/") else{throw Problem("Путь вне проекта")}
            let name=args["name"] ?? ""
            if cmd != "trash"{try validName(name)}
            if cmd=="mkdir" || cmd=="mkfile"{
                let child=url.appendingPathComponent(name)
                if cmd=="mkdir"{try fm.createDirectory(at:child,withIntermediateDirectories:false)}
                else{try Data().write(to:child,options:.withoutOverwriting)}
                scan()
                if cmd=="mkfile"{send("activate",register(child))}
                return
            }
            guard base != root.path else{return}
            let affected=files.filter{$0.value.path==url.path||$0.value.path.hasPrefix(url.path+"/")}
            let dest=url.deletingLastPathComponent().appendingPathComponent(name)
            if cmd=="trash"{
                guard ask(tr("Переместить «%@» в Корзину вместе с содержимым?").replacingOccurrences(of:"%@",with:url.lastPathComponent),"В Корзину") else{return}
                try fm.trashItem(at:url,resultingItemURL:nil)
            }else{try fm.moveItem(at:url,to:dest)}
            var changes=[String:String]()
            for (key,original) in affected{
                if cmd=="trash"{changes[key]="";files[key]=nil;disk[key]=nil}
                else{
                    let updated=URL(fileURLWithPath:dest.path+original.path.dropFirst(url.path.count))
                    files[key]=updated;changes[key]=updated.path
                }
            }
            send("paths",changes);scan()
        default:break
        }
    }
    func entryPath()->String {
        let manifest=root.appendingPathComponent("celer.toml")
        if let text=try? String(contentsOf:manifest,encoding:.utf8){
            var build=false
            for raw in text.components(separatedBy:.newlines){
                let line=raw.trimmingCharacters(in:.whitespaces)
                if line.hasPrefix("["){build=line.hasPrefix("[build]")}
                if build,let match=line.firstMatch(of: #/^entry\s*=\s*["']([^"']+)["']/#){return String(match.1)}
            }
        }
        return "src/main.cel"
    }
    func windowWillClose(_ notification:Notification){
        if self===studio{return}
        runner?.stop()
        web.configuration.userContentController.removeScriptMessageHandler(forName:"studio")
        studio.children.removeAll{$0===self}
        if studio.children.isEmpty {welcome()}
    }
}
