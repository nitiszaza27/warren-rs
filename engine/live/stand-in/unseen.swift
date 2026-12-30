// A web page in a window that is never shown: what live/stand-in/sfu.mjs runs its page in. Only for trying things out on a developer's machine.
import AppKit
import WebKit
final class Tell: NSObject, WKScriptMessageHandler { func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage) { print(m.body); fflush(stdout) } }
// (nobody sees it, and still it may not be put to rest: people are talking in it)
let awake = ProcessInfo.processInfo.beginActivity(options: [.userInitiated, .latencyCritical], reason: "a call is tried out")
let app = NSApplication.shared; app.setActivationPolicy(.accessory)
let c = WKWebViewConfiguration(); c.mediaTypesRequiringUserActionForPlayback = []; c.websiteDataStore = .nonPersistent(); c.preferences.inactiveSchedulingPolicy = .none
c.userContentController.add(Tell(), name: "tell")
// (its addresses as they are, and not hidden behind names only this house can look up)
if c.preferences.responds(to: NSSelectorFromString("_setICECandidateFilteringEnabled:")) { c.preferences.setValue(false, forKey: "ICECandidateFilteringEnabled") }
/// The system takes a page away that it thinks nobody needs: then it begins anew (and whoever was talking in it has to come in again)
final class Mind: NSObject, WKNavigationDelegate { func webViewWebContentProcessDidTerminate(_ v: WKWebView) { print("the page was taken away, and begins anew"); fflush(stdout); v.reload() } }
let mind = Mind()
let v = WKWebView(frame: CGRect(x: 0, y: 0, width: 320, height: 240), configuration: c)
let w = NSWindow(contentRect: v.frame, styleMask: [.borderless], backing: .buffered, defer: false); w.contentView = v; v.navigationDelegate = mind
// (a window that stands nowhere is work for later to the system, and on a machine that builds something later never comes: so it stands far beside every screen, where nobody sees it)
w.ignoresMouseEvents = true; w.isExcludedFromWindowsMenu = true; w.setFrameOrigin(NSPoint(x: -9000, y: -9000)); w.orderBack(nil)
v.load(URLRequest(url: URL(string: CommandLine.arguments[1])!)); app.run()
