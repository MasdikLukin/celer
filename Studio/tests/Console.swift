import Foundation

@main struct ConsoleTest {
    static func main() {
        let url = URL(fileURLWithPath: "Studio/Celer Studio.app/Contents/MacOS/celer")
        let suite="test \"bad\":\n    assert false\ntest \"ok\":\n    assert true"
        let all=Runner(compiler:url).run(suite,name:"suite.cel",testLine:0)
        precondition(all.0==1 && all.1.contains("suite.cel:2:1: E0501") && all.1.contains("PASS ok"),all.1)
        let single=Runner(compiler:url).run(suite,name:"suite.cel",testLine:3)
        precondition(single.0==0 && single.1.contains("PASS ok") && !single.1.contains("FAIL"),single.1)
        let job = Runner(compiler: url)
        var prompts = [String]()
        job.onPrompt = { [weak job] text in
            prompts.append(text)
            job?.submit(prompts.count == 1 ? "Мир🚀" : "")
        }
        let source = """
        let name = input("Имя? ")
        print("Привет, {name}")
        print(len(input()))
        """
        let result = job.run(source, name: "dialog.cel")
        precondition(result.0 == 0 && result.1 == "Имя? Мир🚀\nПривет, Мир🚀\n\n0\n", result.1)
        precondition(prompts == ["Имя? ", "Привет, Мир🚀\n"])
        job.onPrompt = { [weak job] _ in job?.stop() }
        precondition(job.run("input()", name: "stop.cel").0 == 130)
        let entry = URL(fileURLWithPath:"Studio/examples/src/main.cel")
        let geometry = entry.deletingLastPathComponent().appendingPathComponent("geometry.cel")
        let code = "from .geometry import demo\nprint(demo())"
        let patch = [geometry:"func demo() -> int = 42"]
        let check = Runner(compiler:url).run(code,name:"main.cel",analyze:true,origin:entry,edits:patch)
        precondition(check.0 == 0 && check.1.contains("@import\tdemo\t.geometry"),check.1)
        let output = Runner(compiler:url).run(code,name:"main.cel",origin:entry,edits:patch)
        precondition(output.0 == 0 && output.1 == "42\n",output.1)
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try! FileManager.default.createDirectory(at:folder,withIntermediateDirectories:true)
        defer {try? FileManager.default.removeItem(at:folder)}
        let sourceURL=folder.appendingPathComponent("main.cel")
        let program="import std.fs as fs\nfs.write(\"test.txt\", \"saved\")"
        try! program.write(to:sourceURL,atomically:true,encoding:.utf8)
        let written=Runner(compiler:url).run(program,name:"main.cel",origin:sourceURL)
        precondition(written.0==0,written.1)
        let saved=try! String(contentsOf:folder.appendingPathComponent("test.txt"),encoding:.utf8)
        precondition(saved=="saved")
        for name in ["files","streams","binary","saves","tables","config"] {
            let file=URL(fileURLWithPath:"Studio/examples/\(name).cel")
            let text=try! String(contentsOf:file,encoding:.utf8)
            let run=Runner(compiler:url).run(text,name:file.lastPathComponent,origin:file)
            precondition(run.0==0 && !run.1.isEmpty,run.1)
        }
        if ProcessInfo.processInfo.environment["CELER_TEST_GUI"] != nil {
            for name in ["motion","prism","sound"] {
                let original = URL(fileURLWithPath:"Studio/examples/\(name).cel")
                let source = try! String(contentsOf:original,encoding:.utf8)
                let result = Runner(compiler:url).run(source,name:original.lastPathComponent,origin:original)
                precondition(result.0 == 0,result.1)
            }
        }
        print("Studio console and module snapshots OK")
    }
}
