import Foundation

// Each editor window owns one cancellable build/run. Background analysis
// gets its own runner and never launches a compiled program.
final class Runner {
    struct Export {
        let platform:String
        let package:(URL,Bool) throws -> URL
    }
    private(set) var exported: URL?
    private let compiler: URL
    init(compiler: URL = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/celer")) {
        self.compiler = compiler
    }
    private let lock = NSCondition()
    private var waiting = false
    private var reply: String?
    private(set) var buildFailed = false
    var onPrompt: ((String) -> Void)?

    func submit(_ line: String) {
        lock.lock()
        defer { lock.unlock() }
        guard waiting, reply == nil, !cancelled else { return }
        reply = line
        lock.signal()
    }

    // Called only on the worker queue. Do not block the WebKit event loop.
    private func ask(_ prompt: String) -> String? {
        lock.lock()
        waiting = true
        lock.unlock()
        onPrompt?(prompt)
        lock.lock()
        defer { waiting = false; reply = nil; lock.unlock() }
        while reply == nil && !cancelled { lock.wait() }
        return cancelled ? nil : reply
    }
    private var cancelled = false
    private var active: Process?

    func stop() {
        lock.lock()
        defer { lock.unlock() }
        cancelled = true
        lock.signal()
        if let process = active, process.isRunning { process.terminate() }
    }

    private func execute(_ url: URL, _ arguments: [String], in folder: URL, interactive: Bool = false, assets: URL? = nil) throws -> (Int, String) {
        let process = Process()
        process.executableURL = url
        process.arguments = arguments
        if arguments.first == "export" {
            let zig = compiler.deletingLastPathComponent().appendingPathComponent("zig")
            if FileManager.default.isExecutableFile(atPath:zig.path) {
                var environment = ProcessInfo.processInfo.environment
                environment["CELER_ZIG"] = zig.path
                environment["ZIG_LIB_DIR"] = zig.deletingLastPathComponent().deletingLastPathComponent()
                    .appendingPathComponent("Resources/zig/lib").path
                process.environment = environment
            }
        }
        process.currentDirectoryURL = folder
        let input = Pipe()
        if interactive {
            process.standardInput = input
            process.environment = ProcessInfo.processInfo.environment.merging(["CELER_STUDIO_INPUT":"1"]) { _, new in new }
            _ = fcntl(input.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1)
        }
        if let assets {
            var environment = process.environment ?? ProcessInfo.processInfo.environment
            environment["CELER_ASSETS"] = assets.path
            process.environment = environment
        }
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = pipe
        let stopped = (130, tr("Выполнение остановлено"))
        do {
            lock.lock()
            defer { lock.unlock() }
            if cancelled { return stopped }
            try process.run()
            active = process
        }
        var data = Data()
        var sent = 0
        let limit = 2_000_000
        while true {
            let chunk = pipe.fileHandleForReading.availableData
            if chunk.isEmpty { break }
            // The runtime flushes a NUL marker, then waits for exactly one line.
            // Decode only complete prompts, even if a pipe splits a UTF-8 scalar.
            if interactive && chunk.last == 0 {
                data.append(chunk.dropLast())
                if data.count <= limit {
                    guard let line = ask(String(decoding: data[sent...], as: UTF8.self)) else { break }
                    let bytes = Data((line+"\n").utf8)
                    data.append(bytes)
                    sent = data.count
                    if sent <= limit {
                        do { try input.fileHandleForWriting.write(contentsOf: bytes) }
                        catch { if process.isRunning { process.terminate() }; break }
                    }
                }
            } else { data.append(chunk) }
            if data.count > limit {
                if process.isRunning { process.terminate() }
                break
            }
        }
        process.waitUntilExit()
        lock.lock()
        defer { lock.unlock() }
        active = nil
        let output = String(decoding: data.prefix(limit), as: UTF8.self)
        if cancelled { return (130, output + "\n" + stopped.1) }
        if data.count > limit { return (1, output + "\n" + tr("Остановлено. Вывод превысил 2 МБ.")) }
        return (Int(process.terminationStatus), output)
    }

    func run(_ source: String, name: String, analyze: Bool = false, origin: URL? = nil, edits: [URL:String] = [:], export: Export? = nil, testLine:Int? = nil, benchmark:Bool=false) -> (Int, String) {
        let manager = FileManager.default
        let folder = manager.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        do {
            try manager.createDirectory(at: folder, withIntermediateDirectories: false,
                                        attributes: [.posixPermissions: 0o700])
            defer { try? manager.removeItem(at: folder) }
            guard name.hasSuffix(".cel") else { return (1, tr("Откройте файл .cel")) }
            let file = folder.appendingPathComponent("snapshot.cel")
            try source.write(to: file, atomically: true, encoding: .utf8)
            var arguments = [analyze ? "analyze" : benchmark ? "bench" : "build", file.path]
            if let testLine {
                arguments[0]="build-tests"
                if testLine>0 {arguments += ["--line",String(testLine)]}
            }
            if let export { arguments = ["export", file.path, export.platform] }
            if let original = origin?.resolvingSymlinksInPath(), manager.fileExists(atPath: original.path) {
                let overlay = folder.appendingPathComponent("edits")
                arguments += ["--snapshot", original.path, overlay.path]
                let dir = original.deletingLastPathComponent()
                var root = dir
                while root.path != "/" && root.lastPathComponent != "src" {
                    root = root.deletingLastPathComponent()
                }
                if root.path == "/" { root = dir }
                for (url,text) in edits {
                    let path = url.standardizedFileURL.resolvingSymlinksInPath().path
                    guard path.hasPrefix(root.path + "/") else { continue }
                    let target = overlay.appendingPathComponent(String(path.dropFirst(root.path.count + 1)))
                    try manager.createDirectory(at:target.deletingLastPathComponent(),withIntermediateDirectories:true)
                    try text.write(to:target,atomically:true,encoding:.utf8)
                }
            }
            let build = try execute(compiler, arguments, in: folder)
            buildFailed = build.0 != 0
            if analyze || benchmark || buildFailed {
                return (build.0, build.1.replacingOccurrences(of: "snapshot.cel:", with: name + ":"))
            }
            if testLine != nil {
                // Start each case directly so Stop also terminates a spinning test.
                var report="", passed=0, failed=0
                for row in build.1.split(separator:"\n") {
                    let fields=row.split(separator:"\t",maxSplits:2)
                    guard fields.count==3, fields[0]=="@test", Int(fields[1]) != nil else {report+="\(row)\n";continue}
                    let result=try execute(folder.appendingPathComponent("build/snapshot"),[String(fields[1])],in:folder,assets:origin?.deletingLastPathComponent())
                    if result.0==130 {return result}
                    for row in result.1.split(separator:"\n",omittingEmptySubsequences:false).dropLast(result.1.hasSuffix("\n") ? 1:0) where !result.1.isEmpty {
                        if row.hasPrefix("Celer: "),row.contains(":1: E0501"){
                            let diagnostic=row.dropFirst(7)
                            report+=(diagnostic.first?.isNumber == true ? name+":" : "")+diagnostic+"\n"
                        }else{report+="\(row)\n"}
                    }
                    if result.0==0 {passed+=1;report+="PASS \(fields[2])\n"}
                    else {failed+=1;report+="FAIL \(fields[2])\n"}
                    if report.utf8.count>2_000_000 {return (1,tr("Остановлено. Вывод превысил 2 МБ."))}
                }
                return (failed==0 && passed>0 ? 0:1,report+"✓ \(passed)   ✗ \(failed)\n")
            }
            if let export {
                lock.lock()
                let stopped=cancelled
                lock.unlock()
                if stopped {return (130,tr("Выполнение остановлено"))}
                let suffix=export.platform=="windows" ? ".exe" : ""
                let binary=folder.appendingPathComponent("build/\(export.platform)/snapshot"+suffix)
                let app=export.platform=="macos" && build.1.split(separator:"\n").contains("@canvas")
                let result=try export.package(binary,app)
                exported=result
                return (0,result.path)
            }
            return try execute(folder.appendingPathComponent("build/snapshot"), [], in: folder, interactive: onPrompt != nil, assets: origin?.deletingLastPathComponent())
        } catch { return (1, error.localizedDescription) }
    }
}
