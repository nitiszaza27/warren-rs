// The page that carries sound and moving pictures between people (engine/live), for the Mac and the iPhone. The engine says how it should be, the page
// says how it is, and both go through here as they are. It is there while somebody is in a call, and a little before and after: the engine says when. It holds no login: what it asks the
// server goes over our own line, and only what is about calls.
import AVFoundation
import QuartzCore
import WebKit

@MainActor final class Live: NSObject, WKURLSchemeHandler, WKScriptMessageHandler, WKUIDelegate, WKNavigationDelegate {
  /// It lies over the engine's picture, and nothing on it can be pressed.
  private final class Glass: WKWebView {
    #if os(macOS)
    override func hitTest(_ p: NSPoint) -> NSView? { nil }
    override var acceptsFirstResponder: Bool { false }
    #else
    override var canBecomeFirstResponder: Bool { false }
    override func becomeFirstResponder() -> Bool { false }
    #endif
  }
  #if os(macOS)
  typealias Ground = NSView
  #else
  typealias Ground = UIView
  #endif
  static let files = Engine.files.appendingPathComponent("live", isDirectory: true)
  static let there = FileManager.default.isReadableFile(atPath: files.appendingPathComponent("app.js").path)
  /// A test speaks with a tone, and nobody's microphone is asked for, nor is anything heard. WARREN_TONE: how high it is. In a simulator, and in an app that lives in a folder of its own
  /// (WARREN_HOME), that is how it is unless WARREN_TALKS=1 says otherwise: the microphone there is the one of whoever sits at this Mac.
  #if targetEnvironment(simulator)
  static let trial = true
  #else
  static let trial = asked("WARREN_HOME") != nil
  #endif
  static let quiet = asked("WARREN_MUTE") == "1" || trial && asked("WARREN_TALKS") != "1"; private static let tone = asked("WARREN_TONE") ?? (quiet ? "440" : nil)
  /// WARREN_PAGE=1: what the page says is printed, for a test.
  static let told = asked("WARREN_PAGE") == "1"
  private let w: Warren, line: Line
  /// Where it is laid.
  weak var ground: Ground?
  /// Somebody is in a call now, or not any more: a phone makes room for it among the other sounds, and stays awake for it.
  var changed: (Bool) -> Void = { _ in }
  /// The call one is in, by the server's name for it.
  private(set) var call: String? { didSet { if (call == nil) != (oldValue == nil) { changed(call != nil) }; if call != nil, call != oldValue { times = Times(page: made); mark("pressed") } else if call == nil { times = nil }
    // (the page's own clock is slowed down while nobody sees it: ours says that we are still there)
    if call == nil { clock?.invalidate(); clock = nil } else if clock == nil { clock = Timer.scheduledTimer(withTimeInterval: 5, repeats: true) { [weak self] _ in MainActor.assumeIsolated { guard let self, self.ready else { return }; self.page?.evaluateJavaScript("warren.still()") } } } } }
  private var clock: Timer?
  private var page: Glass?, wanted = false, ready = false, want = "", open = Set<ObjectIdentifier>()
  init(_ w: Warren, _ line: Line) { self.w = w; self.line = line }

  private struct Wish: Decodable { struct Call: Decodable { let id: String }; let page: Bool; let call: Call? }
  func take(_ json: String) {
    guard let x = try? JSONDecoder().decode(Wish.self, from: Data(json.utf8)) else { return }; want = json; call = x.call?.id; wanted = x.page; stay(x.page, in: x.call != nil)
    if wanted, page == nil { begin() } else if !wanted { return end() }; tell()
  }
  #if os(macOS)
  /// While something goes on with others the Mac does not put this app to sleep, however deep its window lies under a game: nothing would be said to the server any more, and it takes whoever says nothing out of the call.
  /// In a call the Mac itself stays awake too.
  private var held: (NSObjectProtocol, Bool)?
  private func stay(_ on: Bool, in call: Bool) {
    if on, held?.1 == call { return }; let was = held; held = on ? (ProcessInfo.processInfo.beginActivity(options: call ? .userInitiated : .userInitiatedAllowingIdleSystemSleep, reason: "together with others"), call) : nil; if let was { ProcessInfo.processInfo.endActivity(was.0) }
  }
  #else
  private func stay(_ on: Bool, in call: Bool) {}
  #endif
  private func tell() { if ready { page?.evaluateJavaScript("warren.want(\(want))") } }
  /// What somebody did to the browser they are in with others, in order.
  func hand(_ json: String) { if ready { page?.evaluateJavaScript("warren.hand(\(json))") } }
  private func begin() {
    let t0 = CACurrentMediaTime(); defer { made = (t0, CACurrentMediaTime() - t0, 0); if times != nil { times?.page = made } }
    let c = WKWebViewConfiguration(); c.setURLSchemeHandler(self, forURLScheme: "warren-live"); c.userContentController.add(self, name: "live"); c.mediaTypesRequiringUserActionForPlayback = []; c.websiteDataStore = .nonPersistent(); c.preferences.inactiveSchedulingPolicy = .none
    #if os(iOS)
    c.allowsInlineMediaPlayback = true
    #endif
    let p = Glass(frame: ground?.bounds ?? .zero, configuration: c); p.uiDelegate = self; p.navigationDelegate = self; page = p; ready = false
    #if os(macOS)
    p.setValue(false, forKey: "drawsBackground"); p.autoresizingMask = [.width, .height]; p.setAccessibilityElement(false); p.setAccessibilityHidden(true)
    #else
    p.isOpaque = false; p.backgroundColor = .clear; p.scrollView.backgroundColor = .clear; p.scrollView.contentInsetAdjustmentBehavior = .never; p.isUserInteractionEnabled = false; p.accessibilityElementsHidden = true; p.autoresizingMask = [.flexibleWidth, .flexibleHeight]
    #endif
    ground?.addSubview(p); var u = URLComponents(string: "warren-live://app/")!; u.queryItems = [("tone", Live.tone), ("mute", Live.quiet ? "1" : nil)].compactMap { k, v in v.map { URLQueryItem(name: k, value: $0) } }; p.load(URLRequest(url: u.url!))
  }
  private func end() { guard let p = page else { return }; page = nil; ready = false; open = []; p.configuration.userContentController.removeAllScriptMessageHandlers(); p.stopLoading(); p.removeFromSuperview() }
  #if os(macOS)
  /// What it shows right now, for a picture of the window. nil: it is not there.
  func seen(_ done: @escaping (CGImage?) -> Void) { guard let p = page, ready else { return done(nil) }; let how = WKSnapshotConfiguration(); how.afterScreenUpdates = false; p.takeSnapshot(with: how) { i, e in if let e, Live.told { print("no picture of the page:", e); fflush(stdout) }; done(i?.cgImage(forProposedRect: nil, context: nil, hints: nil)) } }
  #endif
  /// The app is about to stop.
  func bye() { if let c = call { line.farewell("/api/calls/\(c)/leave") } }

  // ---- how long it takes from pressing to hearing: the last fifty of them are in calls.txt beside the saved room, to be read when somebody says that it was slow. Only times are in it
  private struct Times { var page: (at: Double, took: Double, up: Double), seen: [(String, Double)] = [] }
  private var made = (at: 0.0, took: 0.0, up: 0.0), times: Times?
  private func mark(_ w: String) { times?.seen.append((w, CACurrentMediaTime())) }
  private func timed(_ t: String) {
    guard let x = times, x.seen.count < 9 else { return }; func has(_ w: String) -> Bool { t.contains(w) } ; let was = Set(x.seen.map(\.0))
    if has("\"status\":\"joining\"") { if !was.contains("asked to come in") { mark("asked to come in") } } else if has("\"status\":\"on\"") { if !was.contains("hears") { mark("hears"); /* (whoever comes in with the microphone off never asks for it) */ Task { try? await Task.sleep(for: .seconds(8)); self.keep() } } }
    else if has("\"t\":\"mine\""), !has("\"mic\":\"asking\""), !was.contains(where: { $0.hasPrefix("microphone") }) { mark("microphone " + (has("\"mic\":\"on\"") ? "on" : "not on")) } else if has("\"status\":\"off\"") { mark("off"); keep() }
    if let s = times?.seen.map(\.0), s.contains("hears"), s.contains(where: { $0.hasPrefix("microphone") }) { keep() }
  }
  private func keep() {
    guard let x = times, let t0 = x.seen.first?.1 else { return }; times = nil; let ms = { (v: Double) in String(Int((v * 1000).rounded())) }; let before = t0 - x.page.at
    let line = "\(Date().ISO8601Format()) page made in \(ms(x.page.took)) ms, up after \(ms(x.page.up)) ms, \(before >= 0 ? "\(ms(before)) ms before" : "\(ms(-before)) ms after") it was pressed; " + x.seen.dropFirst().map { "\($0.0) \(ms($0.1 - t0))" }.joined(separator: ", ")
    if Live.told { print(line); fflush(stdout) }; let u = Engine.home.appendingPathComponent("calls.txt"), old = ((try? String(contentsOf: u, encoding: .utf8)) ?? "").split(separator: "\n").suffix(49); try? (old.map(String.init) + [line]).joined(separator: "\n").appending("\n").write(to: u, atomically: true, encoding: .utf8)
  }

  // ---- what the page says
  func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage) { guard m.webView === page, let t = m.body as? String else { return }; if Live.told { print("page:", t.prefix(200)); fflush(stdout) }
    // "up": it is there and listens. The engine says everything once more, and that is the first it hears
    if t.contains("\"t\":\"up\"") { ready = true; made.up = CACurrentMediaTime() - made.at; times?.page = made }; timed(t); warren_live_said(w, t); line.stir() }
  /// The system took its memory: it begins again, and into the call it was in.
  func webViewWebContentProcessDidTerminate(_ v: WKWebView) { guard v === page else { return }; end(); if wanted { begin() } }
  func webView(_ v: WKWebView, decidePolicyFor a: WKNavigationAction) async -> WKNavigationActionPolicy { a.request.url?.scheme == "warren-live" ? .allow : .cancel }
  /// Our own page: whether the app may is asked by the system, once, and nobody is asked twice.
  func webView(_ v: WKWebView, decideMediaCapturePermissionsFor o: WKSecurityOrigin, initiatedBy f: WKFrameInfo, type: WKMediaCaptureType) async -> WKPermissionDecision { v === page ? .grant : .deny }

  // ---- what the page asks for
  func webView(_ v: WKWebView, start t: any WKURLSchemeTask) {
    guard let u = t.request.url else { return }; let me = ObjectIdentifier(t); open.insert(me)
    guard u.path.hasPrefix("/api/") else {
      let name = u.path == "/" ? "index.html" : String(u.path.dropFirst()), kinds = ["html": "text/html; charset=utf-8", "js": "text/javascript; charset=utf-8"]
      let d = name.contains("/") ? nil : try? Data(contentsOf: Live.files.appendingPathComponent(name)); return answer(t, me, d == nil ? 404 : 200, kinds[(name as NSString).pathExtension] ?? "application/octet-stream", d ?? Data())
    }
    let path = u.path(percentEncoded: true) + (u.query(percentEncoded: true).map { "?" + $0 } ?? ""), method = t.request.httpMethod ?? "GET", body = t.request.httpBody
    Task { let (n, d) = await line.carry(path, method, body); if Live.told { print("asked:", Date().ISO8601Format(), method, path.split(separator: "/").last ?? "", n); fflush(stdout) }; if n == 0 { if open.remove(me) != nil { t.didFailWithError(URLError(.notConnectedToInternet)) } } else { answer(t, me, n, "application/json", d) } }
  }
  private func answer(_ t: any WKURLSchemeTask, _ me: ObjectIdentifier, _ n: Int, _ kind: String, _ d: Data) {
    guard open.remove(me) != nil, let u = t.request.url, let r = HTTPURLResponse(url: u, statusCode: n, httpVersion: "HTTP/1.1", headerFields: ["Content-Type": kind, "Content-Length": "\(d.count)", "Cache-Control": "no-store"]) else { return }; t.didReceive(r); t.didReceive(d); t.didFinish()
  }
  func webView(_ v: WKWebView, stop t: any WKURLSchemeTask) { open.remove(ObjectIdentifier(t)) }
}

/// The page that plays what is on together (engine/live/src/show.ts): YouTube's own player and the others', each at the moment everybody else is at. It is a page by itself with the website's
/// address, for these players play on no page that has none; nothing is read from that address. The player can be pressed, for what stands on it is theirs; everything round it is the engine's.
/// Other people's code runs in it, so it has nothing to give: another view than the one that carries calls, a store of its own that is never kept, no login, no way to ask our server anything. It is only there while
/// somebody watches or listens, and until then nothing of theirs is loaded.
@MainActor final class Show: NSObject, WKScriptMessageHandler, WKUIDelegate, WKNavigationDelegate {
  private final class Glass: WKWebView {
    var pane: CGRect?
    /// A player has nothing to roll: the wheel over it moves what it stands in. (A post of somebody's on Instagram and a list of songs have.)
    var rolls = false
    /// Somebody pressed on the player. Only then is a stop of it a stop for everybody.
    private func touched() { evaluateJavaScript("warren.touched()") }
    #if os(macOS)
    override func hitTest(_ p: NSPoint) -> NSView? { pane?.contains(convert(p, from: superview)) == true ? super.hitTest(p) : nil }
    override func mouseDown(with e: NSEvent) { touched(); super.mouseDown(with: e) }
    override func scrollWheel(with e: NSEvent) { if rolls { super.scrollWheel(with: e) } else { superview?.scrollWheel(with: e) } }
    override var acceptsFirstResponder: Bool { false }
    #else
    override func point(inside p: CGPoint, with e: UIEvent?) -> Bool { guard pane?.contains(p) == true else { return false }; if e?.type == .touches { touched() }; return true }
    /// Nobody types on this page: the keys, also those of a keyboard that is plugged in, stay with the field. (What is inside a web view asks the view itself whether it may have them.)
    override var canBecomeFirstResponder: Bool { false }
    override func becomeFirstResponder() -> Bool { false }
    #endif
  }
  private static let home = URL(string: "https://warren.watsocial.net/")!, file = Live.files.appendingPathComponent("show.html")
  private let said: (String) -> Void
  weak var ground: Live.Ground?
  /// Something is on, or not any more: a phone makes room for it among the other sounds.
  var changed: (Bool) -> Void = { _ in }
  private(set) var on = false { didSet { if on != oldValue { changed(on) } } }
  /// A song that goes on with the phone in a pocket. (What YouTube and the others allow ends when nobody looks.)
  private(set) var sings = false
  private var page: Glass?, ready = false, begun = false, want = "", talk: String?
  init(_ said: @escaping (String) -> Void) { self.said = said }
  private struct Wish: Decodable { struct On: Decodable { let key: String, src: String, id: String }; let talk: String?; let page: Bool; let on: On?; let cut: [CGFloat]? }
  func take(_ json: String) {
    guard let x = try? JSONDecoder().decode(Wish.self, from: Data(json.utf8)) else { return }; want = json; on = x.on != nil; sings = x.on?.src == "ug"; talk = x.talk; if !x.page { return end() }
    if page == nil { begin() }; page?.rolls = ["www.instagram.com", "www.threads.", "embed.music.apple.com"].contains { x.on?.id.contains($0) == true }; page?.pane = x.cut.flatMap { $0.count == 4 ? CGRect(x: $0[0], y: $0[1], width: $0[2], height: $0[3]) : nil }; tell()
  }
  private func tell() { if ready { page?.evaluateJavaScript("warren.show(\(want))") } }
  private func begin() {
    guard var html = try? String(contentsOf: Show.file, encoding: .utf8) else { return }; html = html.replacingOccurrences(of: "<html>", with: "<html data-home=\"\(Line.base.absoluteString)\"\(Live.quiet ? " data-mute=\"1\"" : "")>")
    let c = WKWebViewConfiguration(); c.userContentController.add(self, name: "live"); c.mediaTypesRequiringUserActionForPlayback = []; c.preferences.inactiveSchedulingPolicy = .none; c.websiteDataStore = .nonPersistent(); c.preferences.javaScriptCanOpenWindowsAutomatically = false
    #if os(iOS)
    c.allowsInlineMediaPlayback = true
    #endif
    let p = Glass(frame: ground?.bounds ?? .zero, configuration: c); p.uiDelegate = self; p.navigationDelegate = self; page = p; ready = false; begun = false
    #if os(macOS)
    p.setValue(false, forKey: "drawsBackground"); p.autoresizingMask = [.width, .height]
    #else
    p.isOpaque = false; p.backgroundColor = .clear; p.scrollView.backgroundColor = .clear; p.scrollView.contentInsetAdjustmentBehavior = .never; p.scrollView.isScrollEnabled = false; p.autoresizingMask = [.flexibleWidth, .flexibleHeight]
    #endif
    ground?.addSubview(p); p.loadHTMLString(html, baseURL: Show.home)
  }
  /// The app is closed: the others see at once that you are not there any more.
  func bye(_ line: Line) { if let t = talk { talk = nil; line.farewell("/api/channels/\(t)/watch", "{\"op\":\"leave\"}") }; end() }
  func end() { sings = false; guard let p = page else { return }; page = nil; ready = false; p.configuration.userContentController.removeAllScriptMessageHandlers(); p.stopLoading(); p.removeFromSuperview() }
  #if os(macOS)
  func seen(_ done: @escaping (CGImage?) -> Void) { guard let p = page, ready else { return done(nil) }; let how = WKSnapshotConfiguration(); how.afterScreenUpdates = false; p.takeSnapshot(with: how) { i, _ in done(i?.cgImage(forProposedRect: nil, context: nil, hints: nil)) } }
  #endif
  func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage) {
    // (only our own page is heard: the players in it are pages of others)
    guard m.webView === page, m.frameInfo.isMainFrame, let t = m.body as? String else { return }; if Live.told { print("show:", t.prefix(200)); fflush(stdout) }
    if t.contains("\"up\":true") { ready = true; tell(); if Live.told { howFar() } }; said(t)
  }
  /// For a trial: once a second, how far this player is from where everybody should be.
  private func howFar() { Task { [weak self] in while let self, let p = self.page { if let t = try? await p.evaluateJavaScript("warren.how()") as? String { print("show: \(t)"); fflush(stdout) }; try? await Task.sleep(for: .seconds(1)) } } }
  func webViewWebContentProcessDidTerminate(_ v: WKWebView) { guard v === page else { return }; end(); take(want) }
  /// Our page is put here once and leads nowhere. What is in it may load; what leads away opens in their browser, and only when somebody pressed it: no script in there gets anywhere by itself.
  func webView(_ v: WKWebView, decidePolicyFor a: WKNavigationAction) async -> WKNavigationActionPolicy {
    guard let f = a.targetFrame else { away(a.request.url); return .cancel }; if !f.isMainFrame { return .allow }; if begun { if a.navigationType == .linkActivated { away(a.request.url) }; return .cancel }; begun = true; return .allow
  }
  private func away(_ u: URL?) {
    guard let u, u.scheme == "https" else { return }
    #if os(macOS)
    NSWorkspace.shared.open(u)
    #else
    UIApplication.shared.open(u)
    #endif
  }
}
