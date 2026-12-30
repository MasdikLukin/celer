// Compile with Documentation.swift and Localization.swift. Pass the built .app path.
import Cocoa
import WebKit

@main final class HelpChecks: NSObject, WKScriptMessageHandler {
    static let cases: [(String,Int,String,String)] = [
        ("repeat 2 as i:\n    print(i)",0,"repeat","shortcuts"),
        ("test \"sum\":\n    assert true",1,"assert","testing"),
        ("let a = int.parse(\"5\")",0,"parse","nullable"),
        ("let a: Result[int, str] = Ok(1)",0,"Result","results"),
        ("raise ValueError(\"x\")",0,"raise","recovery"),
        ("let v = vec2(1, 2)",0,"vec2","native-math"),
        ("unit hp",0,"unit","units"),
        ("print(42)",0,"print","builtins"),
        ("print(len([1]))",0,"len","builtins"),
        ("from std.math import sqrt as root\nprint(root(4.0))",1,"root","math"),
        ("import canvas as c\nc.circle(2,3,4)",1,"circle","api"),
        ("from canvas import *\nlet t=Text(\"x\",0,0)\nt.fadeIn()",2,"fadeIn","api"),
        ("import std.fs as fs\nlet stream = fs.open(\"x\")\nstream.close()",2,"close","fs"),
        ("import std.json as j\nlet doc=j.object()\ndoc.set(\"n\",3)",2,"set","json"),
        ("import std.toml as t\nlet doc=t.object()\ndoc.set(\"n\",3)",2,"set","toml"),
        ("var xs = [1,2]\nxs.append(3)",1,"append","builtins"),
        ("/// Double the value\nfunc twice(n: int) = n * 2\nprint(twice(2))",2,"twice","local"),
        ("from .helper import readValue as readIt\nprint(readIt(2))",1,"readIt","local"),
        ("import canvas as c\nc.clear()",1,"clear","api"),
        ("let name = \"print\"",0,"print","home"),
        ("// print(42)",0,"print","home"),
        ("missingSymbol()",0,"missingSymbol","search")
    ]
    static let bundle=URL(fileURLWithPath:CommandLine.arguments[1]).appendingPathComponent("Contents")
    var i=0
    var editor:WKWebView!
    let reader=Documentation(resources:bundle.appendingPathComponent("Resources"))
    static func main(){
        let app=NSApplication.shared
        let test=HelpChecks()
        let config=WKWebViewConfiguration()
        config.websiteDataStore = .nonPersistent()
        config.userContentController.add(test,name:"studio")
        test.editor=WKWebView(frame:NSRect(x:0,y:0,width:1080,height:700),configuration:config)
        let path=bundle.appendingPathComponent("Resources/ui")
        test.editor.loadFileURL(path.appendingPathComponent("index.html"),allowingReadAccessTo:path)
        DispatchQueue.main.asyncAfter(deadline:.now()+45){print("Help timeout",test.i);exit(1)}
        app.run()
    }
    func runCase(){
        if i==Self.cases.count {print("Studio F1 checks OK",i); exit(0)}
        let (source,line,symbol,_)=Self.cases[i]
        let dir=FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try! FileManager.default.createDirectory(at:dir,withIntermediateDirectories:false)
        let temp=dir.appendingPathComponent("main.cel")
        let helper="/// Wrong overload\nfunc readValue(x: str) = x\n/// Imported value\nfunc readValue(x: int) = x"
        try! helper.write(to:dir.appendingPathComponent("helper.cel"),atomically:true,encoding:.utf8)
        let proc=Process(),pipe=Pipe()
        proc.executableURL=Self.bundle.appendingPathComponent("MacOS/celer")
        proc.arguments=["analyze",temp.path];proc.standardOutput=pipe;proc.standardError=pipe
        try! source.write(to:temp,atomically:true,encoding:.utf8)
        defer {try? FileManager.default.removeItem(at:dir)}
        try! proc.run()
        let analysis=String(decoding:pipe.fileHandleForReading.readDataToEndOfFile(),as:UTF8.self)
        proc.waitUntilExit()
        editor.callAsyncJavaScript(#"""
        cm.setValue(source)
        applyAnalysis({id:cm.ticket,output:analysis})
        cm.setCursor(line,cm.getLine(line).indexOf(symbol))
        document.dispatchEvent(new KeyboardEvent("keydown",{key:"F1",cancelable:true}))
        """#,arguments:["source":source,"analysis":analysis,"line":line,"symbol":symbol],in:nil,in:.page){
            if case .failure(let error)=$0 {print(error);exit(1)}
        }
    }
    func userContentController(_ c:WKUserContentController,didReceive m:WKScriptMessage){
        guard let data=m.body as? [String:String] else{return}
        if data["cmd"]=="ready" {
            editor.evaluateJavaScript("receive('file',{name:'main.cel',id:'test',text:'print(1)',path:'/tmp/main.cel'})"){_,_ in self.runCase()}
        }else if data["cmd"]=="documentation" {
            reader.show(data)
            verify(data,attempts:25)
        }
    }
    func verify(_ data:[String:String], attempts:Int){
        DispatchQueue.main.asyncAfter(deadline:.now()+0.12){
            self.reader.view.evaluateJavaScript(#"""
            [document.querySelector('#search').open?'search':id,document.querySelector('.target')?.textContent||'',document.querySelector('article')?.textContent||'']
            """#){v,e in
                let row=v as? [String] ?? ["","",""]
                let expected=Self.cases[self.i].3
                let name=data["name"] ?? ""
                let matches=expected=="local" ? row[2].contains(name=="readIt" ? "Imported value" : "Double the value") :
                    ["home","search"].contains(expected) || (["shortcuts","testing","nullable","results","recovery"].contains(expected) ? row[2].contains(name) : row[1].contains(name))
                if row[0]==expected && matches {
                    self.i+=1
                    self.runCase()
                }else if attempts>0 {self.verify(data,attempts:attempts-1)}
                else{print("Failed",self.i,expected,data,row[0],row[1],e as Any);exit(1)}
            }
        }
    }
}
