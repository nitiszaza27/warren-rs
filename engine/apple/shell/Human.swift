// The check that somebody signing up is a person. The server's own page does it, in a web view, and ends at an address of the app's
// (docs/api.md §2): warren://human?token=…
import WebKit

@MainActor final class Human: NSObject, WKNavigationDelegate, WKScriptMessageHandler {
  let view: WKWebView
  private var done: ((String) -> Void)?
  /// The page has something to be seen, or it takes very long: until then most people never know it was there.
  var seen: (() -> Void)?

  init(_ done: @escaping (String) -> Void) {
    let c = WKWebViewConfiguration(); c.websiteDataStore = .nonPersistent(); view = WKWebView(frame: .zero, configuration: c); self.done = done; super.init()
    c.userContentController.add(Weak(self), name: "human"); DispatchQueue.main.asyncAfter(deadline: .now() + 10) { [weak self] in self?.show() }
    view.navigationDelegate = self
    if let u = URL(string: "/human?app=1", relativeTo: Line.base) { var r = URLRequest(url: u); r.setValue(speaks, forHTTPHeaderField: "Accept-Language"); view.load(r) }
  }
  /// The token, or nothing when it did not work out. Said once.
  func end(_ token: String) { let d = done; done = nil; seen = nil; view.stopLoading(); d?(token) }
  private func show() { let s = seen; seen = nil; s?() }
  func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage) { if m.frameInfo.isMainFrame { show() } }
  /// WebKit holds on to whoever listens: this one lets go.
  private final class Weak: NSObject, WKScriptMessageHandler {
    weak var to: Human?; init(_ h: Human) { to = h }
    func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage) { to?.userContentController(c, didReceive: m) }
  }
  /// There is no such page. A server on this machine from before there was one checks nothing; any other will not let anybody in.
  private func none() { end(Line.here ? "local" : "") }
  func webView(_ v: WKWebView, decidePolicyFor a: WKNavigationAction) async -> WKNavigationActionPolicy {
    guard let u = a.request.url, u.scheme == "warren" else { return .allow }
    end(u.host() == "human" ? URLComponents(url: u, resolvingAgainstBaseURL: false)?.queryItems?.first { $0.name == "token" }?.value ?? "" : ""); return .cancel
  }
  func webView(_ v: WKWebView, decidePolicyFor r: WKNavigationResponse) async -> WKNavigationResponsePolicy {
    if r.isForMainFrame, let h = r.response as? HTTPURLResponse, h.statusCode >= 400 { none(); return .cancel }; return .allow
  }
  // 102: it stopped because we said so. A redirect to an address of ours that WebKit did not ask about first says where it wanted to go
  func webView(_ v: WKWebView, didFailProvisionalNavigation n: WKNavigation!, withError e: Error) {
    let e = e as NSError; if let u = e.userInfo[NSURLErrorFailingURLErrorKey] as? URL, u.scheme == "warren", u.host() == "human" { return end(URLComponents(url: u, resolvingAgainstBaseURL: false)?.queryItems?.first { $0.name == "token" }?.value ?? "") }
    if e.code != 102 { end("") }
  }
}
