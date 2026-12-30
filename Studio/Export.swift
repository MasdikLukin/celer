import Foundation

struct ExportFailure: LocalizedError {
    let message:String
    init(_ message:String){self.message=message}
    var errorDescription:String? {tr(message)}
}

// Assemble in a private sibling directory. A cancelled or failed build never
// replaces a working release. The only packaged user files are assets.
struct ProjectExport {
    let root:URL
    let entry:URL
    let destination:URL
    let platform:String
    private let fm=FileManager.default

    func request() throws -> Runner.Export {
        guard ["macos","windows","linux"].contains(platform),
              entry.pathExtension=="cel",
              entry.resolvingSymlinksInPath().path.hasPrefix(root.resolvingSymlinksInPath().path+"/") else {
            throw ExportFailure("Проверьте точку входа проекта.")
        }
        let name=root.lastPathComponent
        guard !name.isEmpty, !name.hasPrefix("."), !name.hasSuffix("."), !name.hasSuffix(" "),
              name.utf8.count<=180, name.rangeOfCharacter(from:.controlCharacters)==nil,
              !name.contains(where:{"<>:\"/\\|?*".contains($0)}),
              platform != "windows" || name.uppercased().firstMatch(of:#/^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(\.|$)/#)==nil
        else {throw ExportFailure("Переименуйте папку проекта перед экспортом.")}
        let folder=destination.appendingPathComponent(name+"-"+platform)
        guard !fm.fileExists(atPath:folder.path) else {throw ExportFailure("Сборка уже существует. Выберите другую папку.")}
        let assets=[root.appendingPathComponent("assets"),entry.deletingLastPathComponent().appendingPathComponent("assets")]
        for dir in assets {
            let path=dir.resolvingSymlinksInPath().path
            let output=destination.resolvingSymlinksInPath().path
            if output==path || output.hasPrefix(path+"/"){throw ExportFailure("Выберите папку вне assets.")}
        }
        return Runner.Export(platform:platform) { binary,app in
            let stage=destination.appendingPathComponent(".celer-"+UUID().uuidString)
            try fm.createDirectory(at:stage,withIntermediateDirectories:false,attributes:[.posixPermissions:0o700])
            defer {try? fm.removeItem(at:stage)}
            let bundle=stage.appendingPathComponent(name+".app")
            let content=bundle.appendingPathComponent("Contents")
            let resources=app ? content.appendingPathComponent("Resources") : stage
            let bin=app ? content.appendingPathComponent("MacOS") : stage
            try fm.createDirectory(at:resources.appendingPathComponent("src"),withIntermediateDirectories:true)
            try fm.createDirectory(at:bin,withIntermediateDirectories:true)
            let exe=app ? "CelerApp" : name+(platform=="windows" ? ".exe" : "")
            try fm.copyItem(at:binary,to:bin.appendingPathComponent(exe))
            if assets[0].standardizedFileURL != assets[1].standardizedFileURL {
                try copyAssets(assets[0],resources.appendingPathComponent("assets"))
            }
            try copyAssets(assets[1],resources.appendingPathComponent("src/assets"))
            if app {
                let info:[String:Any]=["CFBundleExecutable":exe,"CFBundleName":name,"CFBundlePackageType":"APPL",
                    "CFBundleIdentifier":"local.celer.project."+name.utf8.map{String(format:"%02x",$0)}.joined().prefix(160),
                    "CFBundleVersion":"1","NSHighResolutionCapable":true]
                let data=try PropertyListSerialization.data(fromPropertyList:info,format:.xml,options:0)
                try data.write(to:content.appendingPathComponent("Info.plist"))
                let sign=Process()
                sign.executableURL=URL(fileURLWithPath:"/usr/bin/codesign")
                sign.arguments=["--force","--sign","-",bundle.path]
                try sign.run()
                sign.waitUntilExit()
                if sign.terminationStatus != 0 {throw ExportFailure("Не удалось подписать приложение.")}
            }
            try fm.moveItem(at:stage,to:folder)
            return folder
        }
    }

    private func copyAssets(_ source:URL,_ output:URL) throws {
        guard fm.fileExists(atPath:source.path) else {return}
        let properties=try source.resourceValues(forKeys:[.isSymbolicLinkKey,.isDirectoryKey,.isRegularFileKey])
        guard properties.isSymbolicLink != true,source.resolvingSymlinksInPath().path.hasPrefix(root.resolvingSymlinksInPath().path+"/")
        else {throw ExportFailure("Ссылки внутри assets не поддерживаются.")}
        if properties.isDirectory==true {
            try fm.createDirectory(at:output,withIntermediateDirectories:false)
            for child in try fm.contentsOfDirectory(at:source,includingPropertiesForKeys:nil,options:[.skipsHiddenFiles]) {
                if child.pathExtension.lowercased()=="cel" {continue}
                try copyAssets(child,output.appendingPathComponent(child.lastPathComponent))
            }
        }else if properties.isRegularFile==true{
            try fm.copyItem(at:source,to:output)
        }
    }
}
