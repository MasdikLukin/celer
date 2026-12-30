import Foundation

enum StudioLanguage {
    static let supported = ["en","uk","ru"]
    static var current: String {
        let saved = UserDefaults.standard.string(forKey:"studioLanguage") ?? "en"
        return supported.contains(saved) ? saved : "en"
    }
    static let catalog: [String:[String]] = {
        guard let url = Bundle.main.url(forResource:"translations",withExtension:"txt",subdirectory:"ui"),
              let raw = try? String(contentsOf:url,encoding:.utf8) else { return [:] }
        var labels=[String:[String]]()
        for line in raw.split(separator:"\n") {
            let values=line.components(separatedBy:"|")
            if values.count==3 { labels[values[0]]=[values[1],values[2],values[0]] }
        }
        return labels
    }()
}

func tr(_ key:String)->String {
    StudioLanguage.catalog[key]?[StudioLanguage.supported.firstIndex(of:StudioLanguage.current) ?? 0] ?? key
}
