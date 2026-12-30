import Cocoa
import WebKit

let app = NSApplication.shared
class Studio: NSObject, NSApplicationDelegate, NSWindowDelegate, WKScriptMessageHandler {
 var w:StudioWindow!
 var web:WKWebView!
 private weak var launchView: LaunchView?
 var files=[String:URL]()
 var disk=[String:Data]()
 var dirty=false
 var children=[Studio]()
 var initial:URL?
 var parent=URL(fileURLWithPath:prefs.string(forKey:"parent") ?? fm.homeDirectoryForCurrentUser.appendingPathComponent("Documents").path)
 var runner:Runner?
 lazy var documentation=Documentation(resources:Bundle.main.resourceURL!)
 var searchFiles=[String:URL]()
 let searches:OperationQueue = { let q=OperationQueue();q.maxConcurrentOperationCount=1;return q }()
 var root=Bundle.main.bundleURL.deletingLastPathComponent().appendingPathComponent("examples")
 func send(_ cmd:String,_ data:Any = "") {
    web.callAsyncJavaScript("window.receive(cmd,data)",arguments:["cmd":cmd,"data":data],in:nil,in:.page) { [weak self] result in
        if cmd=="history" { self?.launchView?.projectsReady() }
        if case .failure(let err) = result { NSLog("%@",err.localizedDescription) }
    }
 }
 @objc func action(_ sender:NSMenuItem){ let cmd=sender.representedObject as! String
    if cmd=="docs" {documentation.show();return}
    if let reader=NSApp.keyWindow?.contentView as? WKWebView, reader === documentation.view {
        switch cmd {
        case "close": documentation.window.performClose(nil)
        case "back": reader.goBack()
        case "forward": reader.goForward()
        case "find": reader.evaluateJavaScript("search()")
        case "contextHelp": documentation.show()
        default: break
        }
        return
    }
    let current=children.first{$0.w.isKeyWindow} ?? self
    if cmd=="wizard"||cmd=="home"{welcome(cmd)}else{current.send(cmd)} }
 func applicationDidFinishLaunching(_ n:Notification) {
    app.appearance=NSAppearance(named:.darkAqua)
    installMenu()
    makeWindow()
 }
 func installMenu(){
    let bar=NSMenu()
    func menu(_ name:String,_ items:[(String,String,String)]){
        let m=NSMenu(title:tr(name))
        bar.addItem(withTitle:tr(name),action:nil,keyEquivalent:"").submenu=m
        for (title,key,cmd) in items {
            let item=m.addItem(withTitle:tr(title),action:cmd.hasSuffix(":") ? NSSelectorFromString(cmd) : #selector(action(_:)),keyEquivalent:key.lowercased())
            if !cmd.hasSuffix(":"){item.target=self;item.representedObject=cmd}
            if cmd=="contextHelp" {item.keyEquivalentModifierMask=[]}
            if key != key.lowercased(){item.keyEquivalentModifierMask=[.command,.shift]}
        }
    }
    menu("Celer Studio",[("Скрыть","h","hide:"),("Завершить","q","terminate:")])
    menu("Файл",[("Проекты…","P","home"),("Новый проект…","N","wizard"),("Новый файл","n","new"),("Открыть файл…","o","open"),("Открыть папку…","O","folder"),("Сохранить","s","save"),("Сохранить как…","S","as"),("Экспорт проекта…","","export"),("Закрыть вкладку","w","close")])
    menu("Правка",[("Форматировать код","","format"),("Переименовать совпадения","","symbolRename"),("Найти использования","","usages"),("История сеанса","","history"),("Отменить","z","undo"),("Повторить","Z","redo"),("Вырезать","x","cut:"),("Скопировать","c","copy:"),("Вставить","v","paste:"),("Выделить всё","a","selectAll:"),("Найти","f","find"),("Комментарий","/","comment")])
    menu("Навигация",[("Поиск везде","","everywhere"),("Найти файл…","p","quick"),("Недавние файлы","e","recent"),("Поиск по проекту","F","global"),("Найти и заменить","r","replace"),("К объявлению","","definition"),("Назад","[","back"),("Вперёд","]","forward"),("Быстрое исправление","","fix")])
    menu("Запуск",[("Запустить файл","\r","run"),("Запустить тесты файла","T","tests"),("Запустить бенчмарк","","bench")])
    menu("Вид",[("Настройки…",",","prefs"),("Разделить редактор","E","split"),("Режим Zen","J","zen"),("Проект","b","side"),("Структура","j","outline"),("Увеличить","=","plus"),("Уменьшить","-","minus"),("Исходный размер","0","reset")])
    menu("Справка",[("Celer Docs","","docs"),("Контекстная справка","\u{F704}","contextHelp")])
    app.mainMenu=bar
 }
 func makeWindow(){
    let home=self===studio
    w=StudioWindow(contentRect:NSRect(x:0,y:0,width:home ? 910:1160,height:home ? 600:760),styleMask:[.titled,.resizable,.closable,.miniaturizable,.fullSizeContentView],backing:.buffered,defer:false)
    w.isReleasedWhenClosed=false;w.title=home ? "Celer Studio — "+tr("Проекты") : root.lastPathComponent+" — Celer Studio";w.titleVisibility = .hidden;w.titlebarAppearsTransparent=true
    w.minSize=NSSize(width:780,height:490);w.delegate=self; w.center(); if home {w.setFrameAutosaveName("CelerWelcome")}else{w.setFrameAutosaveName("CelerEditor-"+root.path);if studio.children.count>1{w.cascadeTopLeft(from: NSPoint(x:w.frame.minX+22,y:w.frame.maxY-22))}}
    let glass=NSVisualEffectView();glass.material = .hudWindow;glass.blendingMode = .behindWindow;glass.state = .active
    w.contentView=glass
    let config=WKWebViewConfiguration()
    let languageScript = "window.initialLanguage='\(StudioLanguage.current)'"
    config.userContentController.addUserScript(WKUserScript(source: languageScript, injectionTime: .atDocumentStart, forMainFrameOnly: true))
    config.userContentController.add(self,name:"studio")
    web=WKWebView(frame:glass.bounds,configuration:config);web.autoresizingMask=[.width,.height]
    web.setValue(false,forKey:"drawsBackground")
    glass.addSubview(web)
    if home {
        let overlay = LaunchView(frame: glass.bounds)
        glass.addSubview(overlay)
        launchView = overlay
    }
    let path=Bundle.main.resourceURL!.appendingPathComponent("ui")
    web.loadFileURL(path.appendingPathComponent(home ? "welcome.html":"index.html"),allowingReadAccessTo:path)
    w.makeKeyAndOrderFront(nil);app.activate(ignoringOtherApps:true)
 }
 func ask(_ text:String,_ ok:String)->Bool {
    let a=NSAlert();a.messageText=tr(text);a.addButton(withTitle:tr("Отмена"));a.addButton(withTitle:tr(ok))
    return a.runModal() == .alertSecondButtonReturn
 }
 func windowShouldClose(_ sender:NSWindow)->Bool { !dirty || ask("Закрыть без сохранения изменений?","Закрыть") }
 func applicationShouldTerminate(_ sender:NSApplication)->NSApplication.TerminateReply {
    guard children.allSatisfy({$0.windowShouldClose($0.w)}) else{return .terminateCancel}
    children.forEach{$0.runner?.stop()}
    return .terminateNow
 }
 func applicationShouldTerminateAfterLastWindowClosed(_ sender:NSApplication)->Bool {true}
 func register(_ url:URL)->String {
    if let id=files.first(where:{$0.value.path==url.path})?.key{return id}
    let id=UUID().uuidString;files[id]=url;return id
 }
 private var lastTree=[[String:String]]()
 func scan(onlyChanges:Bool=false){
    var list=[[String:String]]()
    if let e=FileManager.default.enumerator(at:root,includingPropertiesForKeys:[.isRegularFileKey,.isSymbolicLinkKey],options:[.skipsHiddenFiles,.skipsPackageDescendants]){
        for case let url as URL in e {
            if ["target","node_modules","build"].contains(url.lastPathComponent) || e.level>8 {e.skipDescendants();continue}
            guard let v=try? url.resourceValues(forKeys:[.isRegularFileKey,.isSymbolicLinkKey,.isDirectoryKey]),v.isSymbolicLink != true,(v.isDirectory==true||v.isRegularFile==true) else{continue}
            list.append(["id":register(url),"dir":v.isDirectory==true ? "1":"0","path":url.pathComponents.dropFirst(root.pathComponents.count).joined(separator:"/")])
            if list.count>=1500 {break}
        }
    }
    if onlyChanges && lastTree == list {return}
    lastTree=list
    searchFiles=[:]
    for row in list where row["dir"]=="0" {
        if let id=row["id"] { searchFiles[id]=files[id] }
    }
    send("tree",["name":root.lastPathComponent,"list":list,"root":root.path,"entry":entryPath(),"initial":initial.map{register($0)} ?? ""] as [String:Any])
    initial=nil
 }
 func read(_ url:URL) throws {
    let id=register(url)
    guard (try url.resourceValues(forKeys:[.fileSizeKey]).fileSize ?? 0)<4000000 else {send("error","Файл превышает 4 МБ");return}
    let bytes=try Data(contentsOf:url)
    guard !bytes.contains(0),let text=String(data:bytes,encoding:.utf8) else {send("error","Нужен текст в UTF-8");return}
    disk[id]=bytes
    send("file",["id":id,"name":url.lastPathComponent,"text":text,"path":url.path])
 }
 func moduleEdits(_ args:[String:String]) -> [URL:String] {
    guard let raw=args["edits"], let data=raw.data(using:.utf8),
          let values=try? JSONDecoder().decode([String:String].self,from:data) else{return [:]}
    var result=[URL:String]()
    for (id,body) in values {
        if let file=files[id],file.pathExtension=="cel"{result[file]=body}
    }
    return result
 }
 func userContentController(_ c:WKUserContentController,didReceive m:WKScriptMessage){
    guard m.frameInfo.isMainFrame,let args=m.body as? [String:String],let cmd=args["cmd"] else{return}
    let id=args["id"] ?? ""
    do {
        switch cmd {
        case "documentation": studio.documentation.show(args)
        case "language":
            guard StudioLanguage.supported.contains(id) else {return}
            prefs.set(id,forKey:"studioLanguage")
            studio.installMenu()
            studio.w.title="Celer Studio — "+tr("Проекты")
            for instance in [studio]+studio.children where instance !== self {
                instance.send("language",id)
            }
        case "dragWindow": w.dragTitleBar()
        case "maximize": w.toggleMaximized()
        case "reveal":
            let target: URL
            if self === studio {
                let recent = prefs.stringArray(forKey:"recent") ?? []
                guard recent.contains(id) || id == samples.path else { return }
                target = URL(fileURLWithPath:id)
            } else {
                guard let url = id.isEmpty ? root : files[id] else { return }
                target = url
            }
            guard fm.fileExists(atPath:target.path) else { throw Problem("Файл или папка больше не существует.") }
            NSWorkspace.shared.activateFileViewerSelecting([target])
        case "analyze":
            guard let source=args["text"] else{return}
            let origin=files[args["file"] ?? ""], edits=moduleEdits(args)
            DispatchQueue.global(qos:.utility).async {
                let (_,output)=Runner().run(source,name:"check.cel",analyze:true,origin:origin,edits:edits)
                DispatchQueue.main.async { self.send("analysis",["id":id,"output":output]) }
            }
        case "sources":
            let prefix=root.resolvingSymlinksInPath().path+"/"
            let rows=searchFiles.compactMap { key,url -> [String:String]? in
                guard url.pathExtension=="cel",url.resolvingSymlinksInPath().path.hasPrefix(prefix),
                      let size=try? url.resourceValues(forKeys:[.fileSizeKey]).fileSize,size<4000000,
                      let text=try? String(contentsOf:url,encoding:.utf8) else{return nil}
                return ["id":key,"name":url.lastPathComponent,"path":url.path,"text":text]
            }
            send("sources",rows)
        case "search":
            searches.cancelAllOperations()
            guard let query=args["query"], !query.isEmpty else{return}
            let skip=Set((args["skip"] ?? "").components(separatedBy:","))
            let candidates=searchFiles.filter{!skip.contains($0.key)}.sorted{$0.value.path<$1.value.path}
            let prefix=root.resolvingSymlinksInPath().path+"/"
            let task=BlockOperation()
            task.addExecutionBlock { [weak task] in
                var hits=[[String:String]]()
                outer: for (key,url) in candidates {
                    if task?.isCancelled != false{return}
                    guard url.resolvingSymlinksInPath().path.hasPrefix(prefix),
                          let size=try? url.resourceValues(forKeys:[.fileSizeKey]).fileSize,size<4000000,
                          let bytes=try? Data(contentsOf:url),!bytes.contains(0),
                          let text=String(data:bytes,encoding:.utf8) else{continue}
                    var line=0
                    text.enumerateLines { s,stop in
                        defer {line+=1}
                        let row=s as NSString
                        let match=row.range(of:query,options:.caseInsensitive)
                        if match.location==NSNotFound{return}
                        let from=max(0,match.location-40)
                        hits.append(["id":key,"line":String(line),"ch":String(match.location),"length":String(match.length),"snippet":row.substring(with:NSRange(location:from,length:min(140,row.length-from)))])
                        stop=hits.count>=200
                    }
                    if hits.count>=200{break outer}
                }
                DispatchQueue.main.async { self.send("hits",["id":id,"rows":hits] as [String:Any]) }
            }
            searches.addOperation(task)
        case "stdin": if let line=args["text"] { runner?.submit(line) }
        case "stop": runner?.stop()
        case "exportProject":
            guard runner==nil, self !== studio, let platform=args["platform"],
                  let entry=files[id],entry.standardizedFileURL==root.appendingPathComponent(entryPath()).standardizedFileURL
            else {throw ExportFailure("Проверьте точку входа проекта.")}
            let edits=moduleEdits(args)
            let source=try edits[entry] ?? String(contentsOf:entry,encoding:.utf8)
            let panel=NSOpenPanel()
            panel.canChooseDirectories=true
            panel.canChooseFiles=false
            panel.canCreateDirectories=true
            panel.prompt=tr("Экспортировать")
            panel.message=tr("Выберите папку для сборки проекта")
            guard panel.runModal() == .OK, let directory=panel.url else {return}
            let request=try ProjectExport(root:root,entry:entry,destination:directory,platform:platform).request()
            let job=Runner()
            runner=job
            send("exportStarted",platform)
            DispatchQueue.global(qos:.userInitiated).async {
                let (status,output)=job.run(source,name:entry.lastPathComponent,origin:entry,edits:edits,export:request)
                DispatchQueue.main.async {
                    self.runner=nil
                    let message=output.contains("Canvas requires macOS") ? tr("Для экспорта Canvas выберите macOS.") :
                        output.contains("Export SDK missing") ? tr("Модуль экспорта не установлен.") : output
                    self.send("result",["status":status,"output":message,"buildFailed":false] as [String:Any])
                    if let url=job.exported {NSWorkspace.shared.activateFileViewerSelecting([url])}
                }
            }
        case "run","tests","bench":
            guard runner==nil, let source=args["text"], let name=args["name"] else{return}
            let origin=files[id], edits=moduleEdits(args)
            let job=Runner()
            runner=job
            job.onPrompt={ [weak self] text in
                DispatchQueue.main.async { self?.send("prompt",text) }
            }
            DispatchQueue.global(qos:.userInitiated).async {
                let (status,output)=job.run(source,name:name,origin:origin,edits:edits,testLine:cmd=="tests" ? Int(args["line"] ?? "") ?? 0 : nil,benchmark:cmd=="bench")
                DispatchQueue.main.async {
                    self.runner=nil
                    if !job.buildFailed {self.scan(onlyChanges:true)}
                    self.send("result",["status":status,"output":output,"buildFailed":job.buildFailed] as [String:Any])
                }
            }
        case "dirty": dirty=id=="true"
        case "ready","refresh": if self===studio{history()}else{scan()}
        case "read": if let url=files[id]{try read(url)}
        case "open","folder":
            let p=NSOpenPanel();p.canChooseDirectories=cmd=="folder";p.canChooseFiles=cmd=="open"
            if p.runModal() == .OK, let url=p.url {
                if cmd=="folder"{try openProject(url)}else if self===studio{try openProject(url.deletingLastPathComponent(),file:url)}else{send("activate",register(url))}
            }
        case "save","as","auto":
            guard let text=args["text"] else{return}
            if cmd=="auto" && (files[id]==nil || disk[id]==nil){return}
            var dest=files[id]
            if dest==nil || cmd=="as"{
                let p=NSSavePanel();p.nameFieldStringValue=args["name"] ?? "main.cel";p.directoryURL=dest?.deletingLastPathComponent() ?? root
                guard p.runModal() == .OK else{return};dest=p.url
            }
            guard let url=dest else{return}
            let key=register(url)
            if key != id && disk[key] != nil {send("error","Файл открыт в другой вкладке");return}
            if cmd=="auto" && disk[id] != (try? Data(contentsOf:url)){throw Problem("Файл изменён на диске. Автосохранение пропущено.")}
            if key==id && disk[id] != (try? Data(contentsOf:url)) && !ask("Файл изменён на диске. Перезаписать?","Перезаписать"){return}
            let bytes=Data(text.utf8);try bytes.write(to:url,options:.atomic);disk[key]=bytes
            if key != id {disk[id]=nil};if key != id || url.lastPathComponent=="celer.toml"{scan()}
            send("saved",["old":id,"id":key,"name":url.lastPathComponent,"path":url.path,"text":text])
        case "close":disk[id]=nil
        default:try projectAction(cmd,id,args)
        }
    }catch{send("error",error.localizedDescription)}
 }
}
let studio=Studio()
app.setActivationPolicy(.regular)
app.delegate=studio
app.run()
