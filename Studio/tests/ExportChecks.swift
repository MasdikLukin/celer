// Compile alongside Runner.swift, Localization.swift and Export.swift.
import Foundation

@main struct ExportChecks {
    static func main() throws {
        let fm=FileManager.default
        let cli=URL(fileURLWithPath:CommandLine.arguments[1])
        let destination=URL(fileURLWithPath:CommandLine.arguments[2])
        try fm.createDirectory(at:destination,withIntermediateDirectories:true)
        let root=destination.appendingPathComponent("Console Demo")
        let entry=root.appendingPathComponent("src/start.cel")
        let module=root.appendingPathComponent("src/helper.cel")
        let asset=root.appendingPathComponent("assets/test.txt")
        try fm.createDirectory(at:entry.deletingLastPathComponent(),withIntermediateDirectories:true)
        try fm.createDirectory(at:asset.deletingLastPathComponent(),withIntermediateDirectories:true)
        try "Hello".write(to:asset,atomically:true,encoding:.utf8)
        try "func answer() -> int = 0".write(to:module,atomically:true,encoding:.utf8)
        try "print(0)".write(to:entry,atomically:true,encoding:.utf8)
        let source="""
        from helper import answer
        import std.fs as fs
        import std.json as json
        import std.toml as toml
        let settings = toml.parse("n=2")
        let value=json.object()
        value.set("x",answer()+settings.get("n").as_int())
        print(fs.read("../assets/test.txt"),value.get("x").as_int())
        """
        for os in ["macos","windows","linux"] {
            let plan=ProjectExport(root:root,entry:entry,destination:destination,platform:os)
            let job=Runner(compiler:cli)
            let result=job.run(source,name:"start.cel",origin:entry,edits:[module:"func answer() -> int = 40"],export:try plan.request())
            guard result.0==0,let release=job.exported else {throw ExportFailure(result.1)}
            let binary=release.appendingPathComponent("Console Demo"+(os=="windows" ? ".exe" : ""))
            let bytes=try Data(contentsOf:binary)
            let magic:[UInt8]=os=="windows" ? [77,90] : os=="linux" ? [127,69,76,70] : [207,250,237,254]
            precondition(bytes.starts(with:magic))
            precondition(fm.fileExists(atPath:release.appendingPathComponent("assets/test.txt").path))
            precondition(!fm.fileExists(atPath:release.appendingPathComponent("src/start.cel").path))
            precondition((try? plan.request())==nil)
            if os=="macos" {
                let process=Process(),out=Pipe()
                process.executableURL=binary
                process.currentDirectoryURL=destination
                process.standardOutput=out
                try process.run()
                process.waitUntilExit()
                let text=String(decoding:out.fileHandleForReading.readDataToEndOfFile(),as:UTF8.self)
                precondition(process.terminationStatus==0 && text=="Hello 42\n",text)
            }
            print(os,"OK")
        }
        for name in ["EmberTrail2D","SkyRelay3D"] {
            let project=URL(fileURLWithPath:"example_games/"+name)
            let main=project.appendingPathComponent("src/main.cel")
            for os in ["macos","windows","linux"] {
                let plan=ProjectExport(root:project,entry:main,destination:destination,platform:os)
                let job=Runner(compiler:cli)
                let result=job.run(try String(contentsOf:main,encoding:.utf8),name:"main.cel",origin:main,export:try plan.request())
                if os=="macos" {
                    guard result.0==0 else {throw ExportFailure(result.1)}
                    print(name,"OK")
                } else {precondition(result.0 != 0 && result.1.contains("Canvas requires macOS") && job.exported==nil)}
            }
        }
    }
}
