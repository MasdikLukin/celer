// Run from the repository root with swift Studio/tests/Lessons.swift.
import Cocoa
import WebKit

let app=NSApplication.shared
let bundle=URL(fileURLWithPath:FileManager.default.currentDirectoryPath).appendingPathComponent("Studio/Celer Studio.app/Contents")
let ui=bundle.appendingPathComponent("Resources/ui")
final class Lessons: NSObject, WKScriptMessageHandler {
    var view:WKWebView!
    var welcome=true
    var selected=""
    var helpRequests=0
    var testRuns=[String]()
    var revealed=[String]()
    var maximized=0, drags=0
    func userContentController(_ controller:WKUserContentController,didReceive m:WKScriptMessage) {
        guard let d=m.body as? [String:String] else {return}
        if d["cmd"]=="tests"{testRuns.append(d["line"]!);return}
        if d["cmd"]=="documentation"{helpRequests+=1;return}
        if d["cmd"]=="reveal" {revealed.append(d["id"]!);return}
        if d["cmd"]=="dragWindow" {drags+=1;return}
        if d["cmd"]=="maximize" {maximized+=1;return}
        if d["cmd"]=="sample" {selected=d["id"] ?? "";return}
        if d["cmd"]=="failure" {print(d);exit(1)}
        guard d["cmd"]=="ready" else{return}
        let check=welcome ? #"""
        const picker=document.getElementById('language')
        if(picker.value!=='en'||$('done').textContent!=='Done')throw Error('English default')
        picker.value='uk';picker.dispatchEvent(new Event('change'))
        if($('done').textContent!=='Готово'||$('new').textContent!=='＋ Новий проєкт')throw Error('Ukrainian')
        if($('docs').textContent.trim()!=='Документація')throw Error('Help language')
        $('docs').click()
        setLanguage('ru')
        if($('new').textContent!=='＋ Новый проект')throw Error('Russian')
        setLanguage('en')
        receive('history',{recent:['/tmp/Celer'],pins:[],parent:'/tmp'})
        document.querySelector('.item').dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true}))
        document.querySelector('#context .reveal').click()
        document.body.dispatchEvent(new MouseEvent('dblclick',{bubbles:true,clientY:12}))
        document.getElementById('kind').value='canvas'
        document.getElementById('kind').onchange()
        if(!document.getElementById('hello').disabled||!document.getElementById('details').textContent.includes('Metal'))throw Error('Canvas template')
        document.querySelector('[data-page="examples"]').click()
        const rows=document.querySelectorAll('#examples button')
        if(rows.length!==64||!rows[0].offsetHeight)throw Error('Missing lessons')
        Array.from(rows).find(r=>r.textContent.includes('overloads.cel')).click()
        """# : #"""
        project({root:'/tmp/Celer',name:'Celer',entry:'src/main.cel',list:[{dir:'1',path:'src',id:'dir'},{dir:'0',path:'src/main.cel',id:'file'}]})
        receive('file',{name:'overloads.cel',id:'tmp',text:source,path:'/tmp/Celer/overloads.cel'})
        for(const selector of ['#tree [data-id=dir]','#tree [data-id=file]','#tabs .active','#project']){
          document.querySelector(selector).dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true}))
          document.querySelector('#context .reveal').click()
        }
        document.querySelector('header .space').dispatchEvent(new MouseEvent('dblclick',{bubbles:true}))
        $('play').dispatchEvent(new MouseEvent('dblclick',{bubbles:true}))
        for(const target of [document.querySelector('header .space'),$('play')]){
          target.dispatchEvent(new MouseEvent('mousedown',{bubbles:true,buttons:1}))
          target.dispatchEvent(new MouseEvent('mousemove',{bubbles:true,buttons:1,clientX:9}))
          target.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}))
        }
        applyAnalysis({id:cm.ticket,output:analysis})
        function assert(ok,label){if(!ok)throw Error(label)}
        assert(!cm.issue,'compiler')
        cm.setValue('x, y := 1, 2\ntest "sum":\n    assert x + y == 3')
        applyAnalysis({id:cm.ticket,output:'1\tx\ti64\n1\ty\ti64\n@test\t2\tsum\n'})
        assert(declarations(cm).some(d=>d.name==='y'&&d.type==='int'),'short declaration')
        cm.lineInfo(1).gutterMarkers.testGutter.click()
        assert(busy,'run one test')
        receive('result',{status:1,buildFailed:false,output:'overloads.cel:3:1: E0501 · Assertion failed'})
        assert($('output').querySelector('.errorLink')&&active.testErrors.length===1,'assert link and highlight')
        document.querySelector('[data-c=tests]').click()
        receive('result',{status:0,output:'PASS sum'})
        cm.setValue(source)
        applyAnalysis({id:cm.ticket,output:analysis})
        document.querySelector('[data-c=docs]').click()
        document.querySelector('[data-c=export]').click()
        assert($('exportBox').open && $('exportEntry').textContent.includes('src/main.cel'),'project export')
        assert($('exportForm').querySelectorAll('input[name=platform]').length===3,'export platforms')
        $('exportCancel').click()
        receive('exportStarted','windows')
        assert(busy && $('runfile').textContent.includes('Windows'),'export started')
        receive('result',{status:0,output:'exported'})
        assert(!busy && $('output').textContent==='exported','export result')
        assert(visibleDeclarations(cm,5).some(d=>d.kind==='param'&&d.name==='name'),'parameter')
        assert(!visibleDeclarations(cm,7).some(d=>d.kind==='param'),'scope')
        for(const [line,target] of [[5,2],[9,1]]){
           cm.setCursor(line,cm.getLine(line).indexOf('add')+1)
           receive('definition')
           assert(cm.getCursor().line===target,'overload '+target)
        }
        cm.setValue('func square(x: int) = x*x')
        applyAnalysis({id:cm.ticket,output:'1\tsquare\ti64\n'})
        assert(declarations(cm)[0].signature.endsWith('-> int'),'inferred type')
        cm.setValue('let total = 42 // комментарий')
        applyAnalysis({id:cm.ticket,output:'1\ttotal\ti64\n'})
        const badge=cm.getWrapperElement().querySelector('[data-inferred]')
        assert(badge?.dataset.inferred==='int'&&document.body.classList.contains('typeHints'),'badge')
        cm.setSelection({line:0,ch:15},{line:0,ch:17})
        assert(cm.getSelection()==='//'&&cm.getWrapperElement().classList.contains('selecting'),'selection')
        $('typeHints').click()
        assert(!document.body.classList.contains('typeHints'),'settings')
        cm.setValue('var xs = [10, 20]\nxs.')
        cm.setCursor(1,3)
        applyAnalysis({id:cm.ticket,output:'1\txs\tlist[int]\n2:4: E0001 · Ожидается имя\n'})
        assert(cm.issue?.line===1&&$('issue').textContent.includes('Expected a name'),'collection diagnostics')
        assert(diagnostic('У Player нет поля x')==='Player has no field x','field error')
        assert(buildLog('1:4: E0001 · Неполный match. Пропущены Color.Red')==='1:4: E0001 · Incomplete match. Missing Color.Red','missing variant')
        const menu=completions(cm)
        assert(menu.list.some(e=>e.displayText==='append(value: int)'),'typed append')
        menu.list[0].hint(cm,menu)
        assert(cm.getLine(1)==='xs.append()'&&cm.getCursor().ch===10,'insert method')
        cm.setValue('var ages: dict[str, int] = {}\nages.')
        cm.setCursor(1,5)
        const methods=completions(cm).list
        assert(methods[0].displayText==='remove(key: str)'&&!methods.some(e=>e.text==='append'),'dict methods')
        assert(collectionMethods('set[str]')[0].text==='add','set methods')
        assert(!collectionMethods('array[int, 3]').length,'fixed arrays')
        cm.setValue('let a, b = ("Ada", [1, 2])\nb.')
        cm.setCursor(1,2)
        applyAnalysis({id:cm.ticket,output:'1\ta\tstr\n1\tb\tlist[int]\n'})
        assert(completions(cm).list[0].text==='append','unpacked list')
        cm.setValue('struct Pos:\n    var x: int\nvar pt: Pos = Pos(5)\npt.')
        cm.setCursor(3,3)
        assert(completions(cm).list[0].text==='x','field')
        cm.setValue('enum Day:\n    Monday\nDay.')
        cm.setCursor(2,4)
        assert(completions(cm).list[0].text==='Monday','variant')
        cm.setValue('import std.math as m\nm.sq')
        cm.setCursor(1,4)
        applyAnalysis({id:cm.ticket,output:'@import\tm.sqrt\tstd.math\n'})
        assert(completions(cm).list[0].displayText==='sqrt    std.math','import origin')
        cm.setValue('let count=42\nprint(coutn)')
        applyAnalysis({id:cm.ticket,output:'2:12: E0101 · Неизвестное имя coutn\n@detail\t6\t11\tcount\tВозможно, вы имели в виду count?\n'})
        assert($('issue').title.includes('Did you mean count?'),'diagnostic translation')
        document.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',altKey:true,bubbles:true}))
        assert(cm.getLine(1)==='print(coutn)','fix needs confirmation')
        document.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))
        assert(cm.getLine(1)==='print(count)','rename')
        cm.undo()
        assert(cm.getLine(1)==='print(coutn)','undo fix')
        showBuildError('overloads.cel:2:7: E0101 · Неизвестное имя coutn',active)
        $('output').querySelector('.errorLink').click()
        assert(cm.getCursor().line===1&&cm.getCursor().ch===6,'error link')
        cm.setValue('if true\n    pass')
        applyAnalysis({id:cm.ticket,output:'1:8: E0302 · Ожидается :\n@detail\t7\t7\t:\t\n'})
        quickFix()
        document.querySelector('.choices button').click()
        assert(cm.getLine(0)==='if true:','insert colon')
        cm.setValue('let value=1  \nprint(value,2)')
        receive('format')
        assert(cm.getLine(0)==='let value = 1'&&cm.getLine(1)==='print(value, 2)','format')
        assert(symbolRows({text:'let a = 1 // a\nprint("a", a)'},'a').length===2,'symbol lookup')
        cm.setValue('var x: str? = null\nprint(x.upper())')
        applyAnalysis({id:cm.ticket,output:'2:9: E0205 · Check for null or use ?.\n@detail\t7\t8\t?.\t\n'})
        quickFix()
        document.querySelector('.choices button').click()
        assert(cm.getLine(1)==='print(x?.upper())','optional fix')
        cm.setValue('var x: str? = null\nx?.up')
        cm.setCursor(1,5)
        assert(completions(cm).list.some(m=>m.text==='upper'),'optional members')
        cm.setValue('import canvas as c\nc.cir')
        cm.setCursor(1,5)
        applyAnalysis({id:cm.ticket,output:'@import\tc.circle\tcanvas\n@signature\tc.circle\tcircle(x: float, y: float, radius: float) void\n'})
        assert(completions(cm).list[0].displayText.includes('radius: float'),'canvas signature')
        cm.setValue('var label = c.Text("Hello", 0, 0)\nlabel.fa')
        cm.setCursor(1,8)
        applyAnalysis({id:cm.ticket,output:'@object\tText x y text:str\n@method\tText.fadeIn(duration:float=0.3) void\n1\tlabel\tText\n'})
        assert(completions(cm).list.some(m=>m.text==='fadeIn'),'canvas object methods')
        assert(document.querySelector('#tree'),'file browser')
        cm.setValue('let stream = fs.open("events.log")\nstream.re')
        cm.setCursor(1,9)
        applyAnalysis({id:cm.ticket,output:'@object\tFile\n@method\tFile.read_line() str\n1\tstream\tFile\n'})
        assert(completions(cm).list.some(m=>m.text==='read_line'),'file stream methods')
        const original=cm.getValue()
        receive('language','uk')
        assert($('runlabel').textContent==='Запустити'&&cm.getValue()===original,'editor language')
        receive('language','en')
        $('mode').value='file'
        startRun()
        receive('prompt','Имя? ')
        assert(!$('stdin').hidden,'prompt')
        $('answer').value='Мир'
        $('stdin').requestSubmit()
        assert($('stdin').hidden&&$('output').textContent.trim()==='Имя? Мир','echo')
        finishRun({status:0,output:'OK'})
        $('typeHints').click()
        """#
        var args=[String:Any]()
        if !welcome {
            let path="Studio/examples/overloads.cel"
            let cli=Process(),pipe=Pipe()
            cli.executableURL=bundle.appendingPathComponent("MacOS/celer")
            cli.arguments=["analyze",path]
            cli.standardOutput=pipe
            do{
                try cli.run()
                let bytes=pipe.fileHandleForReading.readDataToEndOfFile()
                cli.waitUntilExit()
                guard cli.terminationStatus==0 else{exit(1)}
                args["analysis"]=String(decoding:bytes,as:UTF8.self)
                args["source"]=try String(contentsOfFile:path,encoding:.utf8)
            }catch{print(error);exit(1)}
        }
        view.callAsyncJavaScript(check,arguments:args,in:nil,in:.page){ result in
            if case .failure(let error)=result{print(error);exit(1)}
            if self.welcome {
                guard self.selected=="overloads" else{print("Wrong lesson");exit(1)}
                self.welcome=false
                self.view.loadFileURL(ui.appendingPathComponent("index.html"),allowingReadAccessTo:ui)
            }else{
                guard self.testRuns==["2","0"], self.helpRequests==2,self.revealed==["/tmp/Celer","dir","file","tmp",""], self.maximized==2, self.drags==1 else{
                    print("Window commands failed",self.revealed,self.maximized);exit(1)
                }
                print("Studio lessons and window commands OK");exit(0)
            }
        }
    }
}
let test=Lessons()
let config=WKWebViewConfiguration()
config.websiteDataStore = .nonPersistent()
config.userContentController.add(test,name:"studio")
config.userContentController.addUserScript(WKUserScript(source:"window.onerror=msg=>window.webkit.messageHandlers.studio.postMessage({cmd:'failure',msg:String(msg)})",injectionTime:.atDocumentStart,forMainFrameOnly:true))
test.view=WKWebView(frame:NSRect(x:0,y:0,width:920,height:660),configuration:config)
test.view.loadFileURL(ui.appendingPathComponent("welcome.html"),allowingReadAccessTo:ui)
DispatchQueue.main.asyncAfter(deadline:.now()+15){print("timeout");exit(1)}
app.run()
