import Cocoa
import WebKit

// A reusable reader with no access to the editor's script message handlers.
final class Documentation: NSObject, WKNavigationDelegate {
    private let folder: URL
    let window: NSWindow
    let view = WKWebView()
    private var pending: [String:String]?
    private var ready = false

    init(resources: URL) {
        folder = resources.appendingPathComponent("docs")
        window = NSWindow(contentRect: NSRect(x:0,y:0,width:1180,height:780),
                          styleMask:[.titled,.resizable,.closable,.miniaturizable],
                          backing:.buffered,defer:false)
        super.init()
        window.isReleasedWhenClosed = false
        window.title = "Celer Docs"
        window.minSize = NSSize(width:530,height:430)
        window.center()
        window.setFrameAutosaveName("CelerDocumentation")
        view.allowsBackForwardNavigationGestures = true
        view.navigationDelegate = self
        window.contentView = view
    }

    func show(_ context: [String:String] = [:]) {
        pending = context
        window.makeKeyAndOrderFront(nil)
        if ready { deliver() }
        else if !view.isLoading {
            view.loadFileURL(folder.appendingPathComponent("index.html"), allowingReadAccessTo:folder)
        }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        ready = true
        deliver()
    }

    private func deliver() {
        guard let context = pending else {return}
        pending = nil
        view.callAsyncJavaScript("openStudioDocs(context,locale)",arguments:[
            "context":context,"locale":StudioLanguage.current
        ],in:nil,in:.page) { result in
            if case .failure(let error) = result {NSLog("Celer Docs: %@",error.localizedDescription)}
        }
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        ready = false
        if window.isVisible {show()}
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy)->Void) {
        guard let url = action.request.url, url.isFileURL else {decisionHandler(.cancel);return}
        let path = url.standardizedFileURL.path
        if path == folder.appendingPathComponent("index.html").path {
            decisionHandler(.allow)
            return
        }
        decisionHandler(.cancel)
        // WKWebView does not save file:// downloads automatically.
        guard action.navigationType == .linkActivated, url.pathExtension == "zip",
              path == folder.appendingPathComponent("site").appendingPathComponent(url.lastPathComponent).path else {return}
        let panel = NSSavePanel()
        panel.nameFieldStringValue = url.lastPathComponent
        panel.beginSheetModal(for:window){ result in
            guard result == .OK, let destination = panel.url else {return}
            do {try Data(contentsOf:url).write(to:destination,options:.atomic)}
            catch {NSApp.presentError(error)}
        }
    }
}
