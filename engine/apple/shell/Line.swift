// The way to Warren's server: it carries what the engine asks for and brings back what was said. It understands none of it.
import CoreGraphics
import Foundation
import Network
import Security

@MainActor final class Line: NSObject, URLSessionWebSocketDelegate {
  var w: Warren?
  /// Something came in (Engine.stir).
  var stir: () -> Void = {}
  /// How many questions are on their way. A phone waits for them before it lets the app sleep.
  private(set) var busy = 0 { didSet { if busy == 0 { settled() } } }
  var settled: () -> Void = {}
  /// Where the server is. WARREN_URL: another one, for a test.
  static let base = URL(string: asked("WARREN_URL") ?? "https://warren.watsocial.net")!
  /// A test (WARREN_HOME) that is not told apart from the app you use. One that has a name of its own keeps what an app keeps, in its own place.
  static let guest = ProcessInfo.processInfo.environment["WARREN_HOME"] != nil && Bundle.main.bundleIdentifier?.hasSuffix(".test") != true
  static var here: Bool { ["localhost", "127.0.0.1"].contains(base.host() ?? "") }
  /// The line, and the token it was opened with.
  private var open: URLSessionWebSocketTask?, with: String?, wanted = false, up = false, began = Date.distantPast
  private let air = NWPathMonitor()
  private lazy var session: URLSession = {
    // a test signs in as somebody else: nothing of it stays, and it never sees who is signed in here
    let c: URLSessionConfiguration = Line.guest ? .ephemeral : .default
    c.timeoutIntervalForRequest = 30; c.httpMaximumConnectionsPerHost = 6; c.urlCache = URLCache(memoryCapacity: 4 << 20, diskCapacity: 256 << 20)
    return URLSession(configuration: c, delegate: self, delegateQueue: .main)
  }()
  override init() {
    super.init()
    // the network came back: at once, not when the engine would have tried again
    air.pathUpdateHandler = { [weak self] p in let there = p.status == .satisfied; DispatchQueue.main.async { MainActor.assumeIsolated { if there, let self, self.wanted, !self.up { self.connect() } } } }
    air.start(queue: .global(qos: .utility))
  }
  private func request(_ path: String, _ method: String = "GET") -> URLRequest? {
    guard let u = URL(string: path, relativeTo: Line.base) else { return nil }
    var r = URLRequest(url: u); r.httpMethod = method; sign(&r); return r
  }
  /// Who is asking. The token goes to our own server and nowhere else.
  private func sign(_ r: inout URLRequest) {
    guard let u = r.url?.absoluteURL, u.host() == Line.base.host(), u.port == Line.base.port else { return }
    r.setValue("1", forHTTPHeaderField: "X-Warren"); r.setValue(speaks, forHTTPHeaderField: "Accept-Language"); if Line.known(u.path) { r.setValue(Line.app, forHTTPHeaderField: "X-Warren-App") }
    if let t = Pass.token { r.setValue("Bearer \(t)", forHTTPHeaderField: "Authorization") }
  }
  private static let doors: Set<String> = ["/api/auth/login", "/api/auth/register", "/api/auth/guest"]
  #if os(iOS)
  private static let app = "ios"
  private static func known(_ path: String) -> Bool { true }
  #else
  private static let app = "mac"
  /// Whoever says which app they are is known by a token and by nothing else. On a Mac somebody may still be signed in with the cookie
  /// from before there were any: until they sign in again, the app does not say.
  private static func known(_ path: String) -> Bool { Pass.token != nil || doors.contains(path) }
  #endif
  /// What an answer says about who we are: a token, to be kept from now on; or that the one it was asked with is over, which says
  /// nothing about a newer one. (A server from before round 45 gives a cookie instead, which the system keeps.)
  private func heed(_ r: URLRequest, _ a: HTTPURLResponse?, _ d: Data) {
    let was = r.value(forHTTPHeaderField: "Authorization").map { String($0.dropFirst(7)) }, new = a?.value(forHTTPHeaderField: "X-Warren-Session")
    if let new, !new.isEmpty { Pass.token = new; if let c = cookie { jar?.deleteCookie(c) } } else if new != nil || a?.statusCode == 401 && Line.code(d) == "unauthorized", was != nil, was == Pass.token { Pass.token = nil }
  }
  /// A 401 is not always the end of it: a wrong password is one too.
  private static func code(_ d: Data) -> String? { struct E: Decodable { struct C: Decodable { let code: String? }; let error: C? }; return (try? JSONDecoder().decode(E.self, from: d))?.error?.code }
  /// Who was signed in here before there were tokens. Once there is a token it goes: it would sign them in again after you have signed out.
  private var jar: HTTPCookieStorage? { session.configuration.httpCookieStorage }
  private var cookie: HTTPCookie? { jar?.cookies(for: Line.base)?.first { $0.name == "warren_session" } }

  /// `file`: where a photo with this name is on the disk.
  /// Whoever was signed in is gone, and with them every picture the server sent.
  func forget() { session.configuration.urlCache?.removeAllCachedResponses() }
  func take(_ a: Ask, _ file: (String) -> URL) {
    switch a.do {
    case "call":
      guard let id = a.id, var r = request(a.path ?? "", a.method ?? "GET") else { return }
      if let b = a.body { r.httpBody = Data(b.utf8); r.setValue("application/json", forHTTPHeaderField: "Content-Type") }
      // signed out is signed out, whether the server hears of it or not. Not when it answers: by then somebody else may be signed in
      if a.path == "/api/auth/logout" { Pass.token = nil; let was = cookie; send(r, id) { [weak self] in if let was, self?.cookie?.value == was.value { self?.jar?.deleteCookie(was) } }; return }
      send(r, id)
    case "upload":
      guard let id = a.id, let key = a.key else { return }
      let u = file(key), kind = a.kind ?? "attachment"; busy += 1
      let name = a.name, cut = a.cut
      Task { if let c = await Task.detached(operation: { (try? Data(contentsOf: u)).flatMap { if let name { return Clean(file: $0, name) }; return u.pathExtension == "mp4" ? Clean(film: $0) : u.pathExtension == "m4a" ? Clean(song: $0) : cut.flatMap { [d = $0] c in Clean(piece: d, c) } ?? Clean($0, for: kind) } }).value { send(photo: c, kind, id) } else { answer(id, 0, "") }; busy -= 1 }
    case "socket": wanted = a.on == true; wanted ? connect() : hang()
    case "tell": if let t = a.text { open?.send(.string(t)) { _ in } }
    default: break
    }
  }
  /// The only way a file leaves the app: it has to be `Clean` (Clean.swift).
  func send(photo c: Clean, _ kind: String, _ id: UInt32) {
    guard var r = request("/api/uploads", "POST") else { return }
    let edge = "warren-" + UUID().uuidString
    r.httpBody = c.form(kind, edge); r.timeoutInterval = 120; r.setValue("multipart/form-data; boundary=\(edge)", forHTTPHeaderField: "Content-Type")
    send(r, id, Climb { [weak self] part in if let self, let w { warren_climbs(w, id, part); stir() } })
  }
  /// The picture for links to your page, bare, and which page it was painted from.
  func send(card i: CGImage?, to path: String, _ rev: Int64, _ good: Double, _ id: UInt32) {
    guard let i, var r = request(path, "PUT") else { return answer(id, 0, "") }
    busy += 1; Task { if let c = await Task.detached(operation: { Clean(i, good) }).value { r.httpBody = c.data; r.setValue(c.type, forHTTPHeaderField: "Content-Type"); r.setValue(String(rev), forHTTPHeaderField: "X-Warren-Page"); send(r, id) } else { answer(id, 0, "") }; busy -= 1 }
  }
  private func answer(_ id: UInt32, _ status: Int, _ body: String) { if let w { warren_answer(w, id, UInt32(status), body); stir() } }
  /// Tells how much of a file is on its way already.
  private final class Climb: NSObject, URLSessionTaskDelegate {
    let told: @MainActor (Float) -> Void; init(_ t: @escaping @MainActor (Float) -> Void) { told = t }
    func urlSession(_ s: URLSession, task: URLSessionTask, didSendBodyData n: Int64, totalBytesSent: Int64, totalBytesExpectedToSend all: Int64) { guard all > 0 else { return }; let part = Float(totalBytesSent) / Float(all); Task { @MainActor [told] in told(part) } }
  }
  private func send(_ r: URLRequest, _ id: UInt32, _ climb: Climb? = nil, _ then: @escaping () -> Void = {}) {
    busy += 1
    Task {
      do { let (d, a) = try await session.data(for: r, delegate: climb); let h = a as? HTTPURLResponse; heed(r, h, d); answer(id, h?.statusCode ?? 0, String(decoding: d, as: UTF8.self)) } catch { answer(id, 0, "") }
      then()
      busy -= 1
    }
  }
  /// For the page that carries sound (Live.swift): a question of its own, about calls and about nothing else. 0: no answer came.
  func carry(_ path: String, _ method: String, _ body: Data?) async -> (Int, Data) {
    guard var r = request(path, method), r.url?.absoluteURL.standardized.path.hasPrefix("/api/calls/") == true else { return (404, Data()) }
    if let body, !body.isEmpty { r.httpBody = body; r.setValue("application/json", forHTTPHeaderField: "Content-Type") }
    busy += 1; defer { busy -= 1 }; guard let (d, a) = try? await session.data(for: r), let h = a as? HTTPURLResponse else { return (0, Data()) }; heed(r, h, d); return (h.statusCode, d)
  }
  /// The app ends while somebody is in a call: the others hear of it now, and not when the server has missed them for a while.
  func farewell(_ path: String, _ body: String? = nil) { guard var r = request(path, "POST") else { return }; if let body { r.setValue("application/json", forHTTPHeaderField: "Content-Type"); r.httpBody = Data(body.utf8) }; let done = DispatchSemaphore(value: 0); URLSession(configuration: .ephemeral).dataTask(with: r) { _, _, _ in done.signal() }.resume(); _ = done.wait(timeout: .now() + 0.8) }
  /// A picture. Its key may end in "#" and how it is shaped, which is not part of where it is.
  func get(_ key: String) async -> Data? {
    guard var r = request(String(key.split(separator: "#")[0])) else { return nil }; r.cachePolicy = .returnCacheDataElseLoad
    guard let (d, a) = try? await session.data(for: r), (a as? HTTPURLResponse)?.statusCode == 200 else { return nil }; return d
  }

  /// A file somebody wants to have: put aside on the disk, whatever its size. Only from us or from GIPHY, whatever an address says.
  func load(_ path: String) async -> URL? {
    guard let r = request(path), let u = r.url?.absoluteURL, u.host() == Line.base.host() || u.scheme == "https" && (u.host()?.hasSuffix(".giphy.com") ?? false), let (f, a) = try? await session.download(for: r), (a as? HTTPURLResponse)?.statusCode == 200 else { return nil }
    let to = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString); do { try FileManager.default.moveItem(at: f, to: to) } catch { return nil }; return to
  }

  // ---- the open line
  private func hang() { let t = open; open = nil; up = false; t?.cancel(with: .goingAway, reason: nil) }
  private func connect() {
    // one that has only just begun is left to it
    if open != nil, !up, Date().timeIntervalSince(began) < 8 { return }
    hang(); guard var c = URLComponents(url: Line.base, resolvingAgainstBaseURL: true) else { return }; c.scheme = c.scheme == "http" ? "ws" : "wss"; c.path = "/gateway"; guard let u = c.url else { return }
    var r = URLRequest(url: u); sign(&r); let t = session.webSocketTask(with: r); t.maximumMessageSize = 8 << 20; open = t; with = Pass.token; began = Date(); t.resume(); listen(t)
  }
  private func listen(_ t: URLSessionWebSocketTask) {
    Task {
      while open === t {
        do { let m = try await t.receive(); guard open === t, let w else { return }; if case .string(let s) = m { warren_heard(w, s); stir() } }
        catch {
          guard open === t else { return }; open = nil; up = false
          // an older login of ours is over, because this app signed in again (4009) or for any other reason: the one we have now opens its own
          if t.closeCode.rawValue == 4009 || t.closeCode.rawValue == 4001 && Pass.token != nil && Pass.token != with { return connect() }
          // 4001: the server ended the session. There is nothing to come back to
          if t.closeCode.rawValue == 4001 { wanted = false; Pass.token = nil; if let w { warren_ended(w); stir() } } else if let w { warren_socket(w, false); stir() }; return
        }
      }
    }
  }
  nonisolated func urlSession(_ s: URLSession, webSocketTask t: URLSessionWebSocketTask, didOpenWithProtocol p: String?) { MainActor.assumeIsolated { if open === t, let w { up = true; warren_socket(w, true); stir() } } }
  /// The app goes to sleep: the line is closed properly, so the server knows nobody is looking and sends notifications instead.
  func rest() { guard open != nil else { return }; hang(); if let w { warren_socket(w, false) } }
  /// And is open again as soon as somebody looks.
  func wake() { if wanted, open == nil { connect() } }
}

/// What the server knows whoever is signed in here by: in the Keychain, one for each server, never on another device.
@MainActor enum Pass {
  private static var known: String??
  static var token: String? {
    get { if let k = known { return k }; let t = read(); known = .some(t); return t }
    set { guard newValue != token else { return }; known = .some(newValue); write(newValue) }
  }
  // (in a home of its own, WARREN_HOME, it is kept there and never in the owner's Keychain)
  private static let account = "\(Line.base.host() ?? "")-\(Line.base.port ?? 443)"
  private static var item: [CFString: Any] { [kSecClass: kSecClassGenericPassword, kSecAttrService: "Warren", kSecAttrAccount: account, kSecUseDataProtectionKeychain: true] }
  private static func read() -> String? {
    var q = item, out: CFTypeRef?; q[kSecReturnData] = true
    if !Line.guest, SecItemCopyMatching(q as CFDictionary, &out) == errSecSuccess, let d = out as? Data { return String(decoding: d, as: UTF8.self) }
    if let t = file.flatMap({ try? String(contentsOf: $0, encoding: .utf8) }) { return t }
    // a build for trying things out may come signed in already (ios/phone.sh). Once: whoever signs out there is out
    #if os(iOS)
    if let t = asked("WARREN_TOKEN"), UserDefaults.standard.string(forKey: "came-in-with") != t { UserDefaults.standard.set(t, forKey: "came-in-with"); write(t); return t }
    #endif
    return nil
  }
  private static func write(_ t: String?) {
    if !Line.guest { SecItemDelete(item as CFDictionary) }; if let file { unlink(file.path) }; guard let t else { return }
    var q = item; q[kSecValueData] = Data(t.utf8); q[kSecAttrAccessible] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly; let s = Line.guest ? errSecNotAvailable : SecItemAdd(q as CFDictionary, nil); if s == errSecSuccess { return }
    guard let file, case let f = open(file.path, O_WRONLY | O_CREAT | O_EXCL, 0o600), f >= 0 else { NSLog("warren: nowhere to keep who is signed in (%d)", s); return }
    let d = FileHandle(fileDescriptor: f, closeOnDealloc: true); try? d.write(contentsOf: Data(t.utf8))
  }
  /// An app nobody has signed has no Keychain of its own: then a file only its owner can read, as the system keeps an app's cookies.
  /// Found again by the first signed one. A real iPhone's app is always signed.
  #if os(macOS) || targetEnvironment(simulator)
  private static let file: URL? = Engine.home.appendingPathComponent("session-\(account)")
  #else
  private static let file: URL? = nil
  #endif
}
